// Shared helpers: server discovery, page metrics, screenshot paths.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

export const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
// The prototype under SPEC/html is the source of truth; this script never edits it.
export const OUT = join(ROOT, "e2e", "screenshots");
export const APP_URL = process.env.APP_URL ?? "http://127.0.0.1:3001";
export const WIDTHS = [375, 768, 1280];

// Measured selectors live in e2e/checks.json next to the prototype they describe. It is committed
// and required: a missing file must fail the run, never fall back to weaker default selectors.
function loadChecks() {
  const path = checksPath();
  if (!existsSync(path)) {
    throw new Error(`missing e2e/checks.json at ${path}; restore it from version control (it is required by the browser checks)`);
  }
  try {
    return JSON.parse(readFileSync(path, "utf8"));
  } catch (error) {
    throw new Error(`cannot parse e2e/checks.json: ${error.message}`);
  }
}
export const CHECKS = loadChecks();
export const HOME = CHECKS.home;
export const TEXT_METRIC_KEYS = ["h1", "h2", "h3", "h4", "h5", "h6"];
export const PROTO_PATH = `/__preview/prototype/${HOME.prototype}`;
// `||`, not `??`: an empty PROTO_URL must not resolve to the origin root.
export const PROTO_URL = process.env.PROTO_URL || `${APP_URL}${PROTO_PATH}`;
// The native read-only library server the preview app proxies for `/library` and `/api/*`.
export const LIBRARY_URL = process.env.LIBRARY_URL || process.env.MACHINISTA_SERVE_URL || "http://127.0.0.1:8081";
export const LIBRARY_ROOT = process.env.LIBRARY_ROOT || join(ROOT, "fixtures", "library");
// The preview app (host or container) serves whichever folder dev-stack picked; the prototype leg
// must hit it, not whichever folder this machine happens to have on disk.
export const PROTOTYPE_DIR = process.env.SPEC_HTML_DIR ?? defaultPrototypeDir();
export const EXPECTED_CHECKS = 4 * WIDTHS.length; // styled, overflow, elements present, prototype match
export const EXPECTED_PROTOTYPE = 35; // +2 (0081 controls/pick) +3 (0078 chips, app hidden, no states) +1 (0090 pick cursor) +1 (0023 status+ticket)

// Review-shell geometry, measured the same way in the browser checks as the server builds it.
// `shell` selects which frame of the shell: "prototype" (the raw SPEC/html file) or "app".
export const SHELL_STATE_JS = () => {
  const frame = document.getElementById("preview-frame");
  const bar = document.getElementById("preview-bar");
  const barBox = bar?.getBoundingClientRect();
  const frameBox = frame?.getBoundingClientRect();
  return {
    display: frame?.dataset.display ?? null,
    screen: frame?.dataset.screen ?? null,
    src: frame?.getAttribute("src") ?? null,
    // Where the frame's top edge sits: must equal the bar's bottom edge in every display.
    panelTop: Math.round(frameBox?.top ?? 0),
    barBottom: Math.round(barBox?.bottom ?? 0),
    screenW: Math.round(frameBox?.width ?? 0),
    pressed: document.querySelector('[data-preview-action="prototype"]')?.getAttribute("aria-pressed"),
    // The sidebar's own state, as the bar button reflects it.
    side: document.documentElement.dataset.side ?? null,
    inspectPressed: document.querySelector('[data-preview-action="inspect"]')?.getAttribute("aria-pressed"),
    screenPressed: document.querySelector(`[data-preview-action="screen-${frame?.dataset.screen}"]`)?.getAttribute("aria-pressed"),
  };
};

export function shot(name) {
  mkdirSync(OUT, { recursive: true });
  return join(OUT, `${name}.png`);
}

async function reachable(url) {
  try {
    const res = await fetch(url, { signal: AbortSignal.timeout(1500) });
    return res.ok || res.status === 404;
  } catch {
    return false;
  }
}

function previewBuildId() {
  const file = join(ROOT, "target", "preview-build.id");
  if (!existsSync(file)) throw new Error("target/preview-build.id is missing; call buildPreview() before ensureServer()");
  const id = readFileSync(file, "utf8").trim();
  if (!id) throw new Error("target/preview-build.id is empty; rebuild with scripts/build-preview.sh");
  return id;
}

async function health() {
  try {
    const res = await fetch(`${APP_URL}/__health`, { signal: AbortSignal.timeout(1500) });
    if (!res.ok) return null;
    return await res.json();
  } catch {
    return null;
  }
}

async function waitUnreachable(timeoutMs = 8000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    if (!(await reachable(APP_URL))) return true;
    await new Promise((resolve) => setTimeout(resolve, 150));
  }
  return false;
}

// Returns a stop() for a server this script started, or null when the fresh server already answers.
// The build id from /__health must equal the one buildPreview() just produced: a prod build or a
// stale preview process on the port is rejected, never silently reused. A stale host preview that
// owns target/preview-web.pid is restarted in place; anything else fails with instructions.
export async function ensureServer() {
  const expected = previewBuildId();
  if (await reachable(APP_URL)) {
    const info = await health();
    if (!info) {
      throw new Error(`server at ${APP_URL} did not answer /__health; refusing to reuse an unknown server`);
    }
    if (info.preview !== true) {
      throw new Error(`server at ${APP_URL} is a prod build (no preview tooling); restart preview with ./scripts/dev-stack.sh`);
    }
    if (info.build === expected) return { stop: null, started: false };

    const pidFile = join(ROOT, "target", "preview-web.pid");
    const ownedPid = existsSync(pidFile) ? Number(readFileSync(pidFile, "utf8").trim()) : null;
    if (!ownedPid || ownedPid !== info.pid) {
      throw new Error(
        `stale preview server at ${APP_URL}: build ${info.build ?? "unknown"} (pid ${info.pid ?? "unknown"}), expected ${expected}. ` +
          `Restart with ./scripts/dev-stack.sh, or stop it so the checks can spawn a fresh build.`,
      );
    }
    console.log(`stopping stale host preview pid ${info.pid} (build ${info.build}, expected ${expected})`);
    try {
      process.kill(info.pid, "SIGTERM");
    } catch (error) {
      if (error.code !== "ESRCH") throw error;
    }
    if (!(await waitUnreachable())) {
      throw new Error(`stale preview pid ${info.pid} did not stop within 8s; stop it and retry`);
    }
  }
  if (process.env.SKIP_SPAWN) throw new Error(`nothing answers at ${APP_URL} and SKIP_SPAWN is set`);

  const binary = join(ROOT, "target", "debug", "web");
  if (!existsSync(binary)) throw new Error("target/debug/web is missing; run ./scripts/build-preview.sh");

  const url = new URL(APP_URL);
  const child = spawn(binary, [], {
    cwd: ROOT,
    env: {
      ...process.env,
      PORT: url.port || "3000",
      APP_MODE: "preview",
      // Prototypes live in SPEC/html.
      SPEC_HTML_DIR: PROTOTYPE_DIR,
      POCKETBASE_URL: process.env.POCKETBASE_URL ?? "http://127.0.0.1:8090",
      MACHINISTA_SERVE_URL: process.env.MACHINISTA_SERVE_URL ?? LIBRARY_URL,
      // Where `dx build --web` put the wasm bundle and its index.html.
      DIOXUS_PUBLIC_PATH: join(ROOT, "target/dx/web/debug/web/public"),
    },
    // Tracing writes to stdout; discard it so an unread pipe can never block the server.
    stdio: ["ignore", "ignore", "pipe"],
  });
  child.on("error", (err) => {
    throw new Error(`cannot start target/debug/web (${err.message}); run ./scripts/dev-stack.sh`);
  });
  child.stderr.on("data", (chunk) => process.stderr.write(chunk));

  for (let i = 0; i < 60; i += 1) {
    if (await reachable(APP_URL)) {
      const info = await health();
      if (info?.preview !== true || info?.build !== expected) {
        child.kill("SIGTERM");
        throw new Error(`spawned preview server reported build ${info?.build ?? "unknown"} (preview=${info?.preview}), expected ${expected}`);
      }
      return { stop: () => child.kill("SIGTERM"), started: true };
    }
    await new Promise((resolve) => setTimeout(resolve, 500));
  }
  child.kill("SIGTERM");
  throw new Error(`server did not answer at ${APP_URL}`);
}

// The native library server for `/library`: reuse dev-stack's process when it answers, otherwise
// start `target/debug/machinista serve` on the loopback port with the committed fixture root.
export async function ensureLibraryServer() {
  if (await reachable(`${LIBRARY_URL}/`)) return { url: LIBRARY_URL, stop: null, started: false };
  if (process.env.SKIP_SPAWN) throw new Error(`nothing answers at ${LIBRARY_URL} and SKIP_SPAWN is set`);
  const build = await run("cargo", ["build", "-q", "-p", "machinista-app"]);
  if (build !== 0) throw new Error("cannot build machinista-app for the library server");
  const port = new URL(LIBRARY_URL).port || "8081";
  const child = spawn(join(ROOT, "target/debug/machinista"), ["serve", "--bind", "127.0.0.1", "--port", port, "--root", LIBRARY_ROOT], {
    cwd: ROOT,
    // The native server logs its URL on stdout; discard it and keep the test's stderr pipe unblocked.
    stdio: ["ignore", "ignore", "pipe"],
  });
  child.stderr.on("data", (chunk) => process.stderr.write(chunk));
  for (let i = 0; i < 60; i += 1) {
    if (await reachable(`${LIBRARY_URL}/`)) return { url: LIBRARY_URL, stop: () => child.kill("SIGTERM"), started: true };
    await new Promise((resolve) => setTimeout(resolve, 250));
  }
  child.kill("SIGTERM");
  throw new Error(`library server did not answer at ${LIBRARY_URL}`);
}

// Prototypes live in SPEC/html only; there is no second copy to drift from.
export function defaultPrototypeDir() {
  return join(ROOT, "SPEC", "html");
}

function run(cmd, args, cwd = ROOT) {
  return new Promise((resolve) => {
    const child = spawn(cmd, args, { cwd, stdio: "inherit" });
    child.on("exit", (code) => resolve(code ?? 1));
  });
}

// Builds the preview server; returns false instead of falling back to prod. The shared helper also
// builds the stylesheet and the wasm bundle (`dx build --web`) the Dioxus binary needs.
export async function buildPreview() {
  return (await run(join(ROOT, "scripts", "build-preview.sh"))) === 0;
}

// Measurements that must match between app and prototype. Returns the values plus the
// selectors that were missing, so a renamed id is a loud failure instead of null === null.
export async function metrics(page, selectors = HOME.selectors, textKeys = TEXT_METRIC_KEYS) {
  return page.evaluate(({ selectors, textKeys }) => {
    const missing = [];
    const box = (selector) => {
      const node = document.querySelector(selector);
      if (!node) {
        missing.push(selector);
        return null;
      }
      const r = node.getBoundingClientRect();
      return [Math.round(r.width), Math.round(r.height)];
    };
    const size = (selector) => {
      const node = document.querySelector(selector);
      if (!node) {
        missing.push(selector);
        return null;
      }
      return getComputedStyle(node).fontSize;
    };
    const result = {
      background: getComputedStyle(document.body).backgroundColor,
      font: getComputedStyle(document.body).fontFamily.split(",")[0].replaceAll('"', ""),
      overflowX: document.documentElement.scrollWidth > window.innerWidth,
    };
    for (const [key, selector] of Object.entries(selectors)) {
      result[key] = textKeys.includes(key) ? size(selector) : box(selector);
    }
    return { ...result, missing };
  }, { selectors, textKeys });
}

// A page counts as styled when the theme reached it: the body background is not transparent
// and the font is not the browser default.
export function isStyled(m) {
  return m.background !== "rgba(0, 0, 0, 0)" && !["-apple-system", "Times"].includes(m.font);
}

export function diff(a, b, keys) {
  const all = keys ?? [...new Set([...Object.keys(a), ...Object.keys(b)])].filter((k) => k !== "missing");
  return all.filter((k) => JSON.stringify(a[k]) !== JSON.stringify(b[k]));
}

export function checksPath() {
  return join(ROOT, "e2e", "checks.json");
}

// Validates e2e/checks.json before any browser work: a bad file must stop the run.
export function validateChecks(checks, textKeys = TEXT_METRIC_KEYS) {
  const problems = [];
  if (!checks.home || typeof checks.home !== "object") problems.push("home entry");
  const { selectors, compare, path, prototype } = checks.home ?? {};
  if (!path?.startsWith("/")) problems.push("home.path");
  if (!/^[a-z0-9_-]+$/.test(prototype ?? "")) problems.push("home.prototype (lowercase letters, digits, - or _)");
  if (!selectors || Object.keys(selectors).length === 0) problems.push("home.selectors");
  if (!Array.isArray(compare) || compare.length === 0) problems.push("home.compare");
  for (const [key, value] of Object.entries(selectors ?? {})) {
    if (typeof value !== "string" || !/^#[a-z0-9_-]+$/i.test(value)) problems.push(`home.selectors.${key} must be an id selector`);
    if (!compare?.includes(key)) problems.push(`home.selectors.${key} is not in home.compare`);
  }
  // Measurement kind comes from the key family: h1..h6 are font sizes, anything else is a box.
  const unknown = compare?.filter((key) => !(key in (selectors ?? {})) && key !== "background" && key !== "font" && key !== "overflowX");
  if (unknown?.length) problems.push(`home.compare has unknown keys: ${unknown.join(", ")}`);
  if (textKeys.length === 0) problems.push("text metric keys");
  return problems;
}

// Network weather (fonts, CDNs) is not a regression: retry once, then report what is left.
export async function stableMetrics(page) {
  const first = await metrics(page, HOME.selectors, TEXT_METRIC_KEYS);
  if (isStyled(first)) return first;
  await page.reload({ waitUntil: "networkidle" });
  await page.waitForTimeout(1500);
  return metrics(page, HOME.selectors, TEXT_METRIC_KEYS);
}

export function report(name, ok, detail) {
  console.log(`${ok ? "ok  " : "FAIL"} ${name}${detail ? ` - ${detail}` : ""}`);
  return ok;
}
