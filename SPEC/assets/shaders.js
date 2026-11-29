/* Shader grounds (ticket 0110): one WebGL2 renderer for the prototype and the app, served at
   /static/shaders.js. A canvas names its shader by key - <canvas data-shader="sand"> - and the
   keys, labels and files live in /static/shaders/manifest.json, so adding a shader is one GLSL
   file plus one manifest row.

   The GLSL keeps Shadertoy's convention: an `void mainImage(out vec4, in vec2)` and the uniforms
   iResolution, iTime and iFrame. This file supplies main(). It draws nothing it was not asked to:
   no WebGL2 leaves the band on the page's own background, and reduced motion draws one still. */
(() => {
  "use strict";

  const MANIFEST = "/static/shaders/manifest.json";
  const DIRECTORY = "/static/shaders/";
  const STILL_TIME = 9; // the frame reduced motion shows; deterministic for app/prototype checks
  const TIME_SCALE = 0.3; // 0116/0117: the camera drifts at 30% of real time; the GLSL keeps its own clock
  const MAX_FPS = 24; // a ground, not a benchmark
  const MAX_DPR = 1.5;
  const QUALITY = 0.5; // internal render scale; the 2px blur carries the softness
  const MOBILE_QUALITY = 0.45;

  const manifest = fetch(MANIFEST)
    .then((response) =>
      response.ok ? response.json() : Promise.reject(new Error(String(response.status))),
    )
    .catch((error) => {
      console.warn(`[shaders] manifest: ${error.message}`);
      return [];
    });

  const sources = new Map();
  function source(key) {
    if (!sources.has(key)) {
      sources.set(
        key,
        manifest.then((list) => {
          const entry = list.find((shader) => shader.key === key);
          if (!entry) throw new Error(`unknown shader: ${key}`);
          return fetch(DIRECTORY + entry.file).then((response) => {
            if (!response.ok) throw new Error(`${entry.file}: ${response.status}`);
            return response.text();
          });
        }),
      );
    }
    return sources.get(key);
  }

  const VERTEX = `#version 300 es
in vec2 aPosition;
void main() { gl_Position = vec4(aPosition, 0.0, 1.0); }`;

  function fragment(body) {
    return `#version 300 es
precision highp float;
uniform vec3 iResolution;
uniform float iTime;
uniform int iFrame;
out vec4 outColor;
${body}
void main() {
  vec4 color = vec4(0.0);
  mainImage(color, gl_FragCoord.xy);
  outColor = color;
}`;
  }

  function compile(gl, type, text, key) {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, text);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
      console.warn(`[shaders] ${key}: ${gl.getShaderInfoLog(shader)}`);
      gl.deleteShader(shader);
      return null;
    }
    return shader;
  }

  /// SwiftShader, llvmpipe and friends run a raymarcher far too slowly on the main thread; those
  /// visitors get the still frame, never a frozen tab.
  function software(gl) {
    const info = gl.getExtension("WEBGL_debug_renderer_info");
    const name = info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : "";
    return /swiftshader|llvmpipe|software|basic render/i.test(name);
  }

  function link(gl, body, key) {
    const vertex = compile(gl, gl.VERTEX_SHADER, VERTEX, key);
    const fragmentShader = vertex && compile(gl, gl.FRAGMENT_SHADER, fragment(body), key);
    if (!vertex || !fragmentShader) return null;
    const program = gl.createProgram();
    gl.attachShader(program, vertex);
    gl.attachShader(program, fragmentShader);
    gl.linkProgram(program);
    gl.deleteShader(vertex);
    gl.deleteShader(fragmentShader);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      console.warn(`[shaders] ${key}: ${gl.getProgramInfoLog(program)}`);
      gl.deleteProgram(program);
      return null;
    }
    return program;
  }

  function mount(canvas) {
    const key = canvas.dataset.shader;
    if (!key) return;

    // WebGL2 only: the Shadertoy source uses GLSL ES 3.00 (`texture`), and every browser the site
    // supports has it. Without it, the canvas is removed and the band keeps brut-canvas.
    const gl = canvas.getContext("webgl2", {
      alpha: false,
      antialias: false,
      depth: false,
      stencil: false,
      powerPreference: "low-power",
    });
    if (!gl) {
      canvas.dataset.shaderError = "no-webgl";
      canvas.hidden = true;
      return;
    }

    const hero = canvas.closest("#home-hero");
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
    const stillOnly = software(gl);
    let stillDrawn = false;
    const state = {
      program: null,
      resolution: null,
      time: null,
      frame: null,
      start: 0,
      frames: 0,
      raf: 0,
      last: 0,
      lost: false,
    };

    function size() {
      const quality = canvas.clientWidth < 700 ? MOBILE_QUALITY : QUALITY;
      const ratio = Math.min(window.devicePixelRatio || 1, MAX_DPR) * quality;
      const width = Math.max(1, Math.round(canvas.clientWidth * ratio));
      const height = Math.max(1, Math.round(canvas.clientHeight * ratio));
      if (canvas.width !== width || canvas.height !== height) {
        canvas.width = width;
        canvas.height = height;
      }
    }

    function draw(seconds) {
      if (!state.program || state.lost) return;
      gl.viewport(0, 0, canvas.width, canvas.height);
      gl.useProgram(state.program);
      gl.uniform3f(state.resolution, canvas.width, canvas.height, 1);
      gl.uniform1f(state.time, seconds);
      gl.uniform1i(state.frame, state.frames);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      state.frames += 1;
      if (state.frames === 1) canvas.dataset.shaderReady = "1";
    }

    // The card's open frame covers the hero, and a hidden tab is not looked at: stop drawing.
    function visible() {
      return !document.hidden && !(hero && hero.dataset.state && hero.dataset.state !== "rest");
    }

    function still() {
      // A resize can arrive before the program is ready; only a drawn frame counts.
      if (stillDrawn || !state.program) return;
      stillDrawn = true;
      state.frames = 0;
      draw(STILL_TIME);
    }

    function stop() {
      if (state.raf) cancelAnimationFrame(state.raf);
      state.raf = 0;
    }

    function tick(now) {
      state.raf = requestAnimationFrame(tick);
      if (!visible()) return;
      if (state.last && now - state.last < 1000 / MAX_FPS - 1) return;
      state.last = now;
      if (state.start === 0) state.start = now;
      size();
      draw(((now - state.start) / 1000) * TIME_SCALE);
    }

    function play() {
      stop();
      if (stillOnly || reduced.matches) {
        still();
        return;
      }
      stillDrawn = false;
      state.last = 0;
      state.start = 0;
      state.raf = requestAnimationFrame(tick);
    }

    function init(body) {
      const program = link(gl, body, key);
      if (!program) {
        canvas.dataset.shaderError = "compile";
        canvas.hidden = true;
        return false;
      }
      state.program = program;
      state.resolution = gl.getUniformLocation(program, "iResolution");
      state.time = gl.getUniformLocation(program, "iTime");
      state.frame = gl.getUniformLocation(program, "iFrame");

      const buffer = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
      const position = gl.getAttribLocation(program, "aPosition");
      gl.enableVertexAttribArray(position);
      gl.vertexAttribPointer(position, 2, gl.FLOAT, false, 0, 0);

      size();
      return true;
    }

    canvas.addEventListener("webglcontextlost", (event) => {
      event.preventDefault();
      state.lost = true;
      stop();
      canvas.dataset.shaderError = "context-lost";
    });
    canvas.addEventListener("webglcontextrestored", () => {
      state.lost = false;
      delete canvas.dataset.shaderError;
      if (state.body && init(state.body)) play();
    });

    document.addEventListener("visibilitychange", play);
    if (hero) {
      new MutationObserver(play).observe(hero, {
        attributes: true,
        attributeFilter: ["data-state"],
      });
    }
    reduced.addEventListener("change", play);
    new ResizeObserver(() => {
      size();
      if (stillOnly || reduced.matches) {
        stillDrawn = false;
        still();
      }
    }).observe(canvas);

    source(key)
      .then((body) => {
        state.body = body;
        if (init(body)) play();
      })
      .catch((error) => {
        console.warn(`[shaders] ${key}: ${error.message}`);
        canvas.dataset.shaderError = "load";
        canvas.hidden = true;
      });
  }

  function boot() {
    document.querySelectorAll("canvas[data-shader]").forEach((canvas) => {
      if (canvas.dataset.shaderMounted) return;
      canvas.dataset.shaderMounted = "1";
      mount(canvas);
    });
  }

  // The app hydrates and navigates client-side, so a canvas can arrive after the first boot.
  const observer = new MutationObserver(boot);
  function start() {
    boot();
    observer.observe(document.documentElement, { childList: true, subtree: true });
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", start);
  } else {
    start();
  }
})();
