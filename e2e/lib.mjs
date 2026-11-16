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

// Measured selectors live in e2e/checks.json next to the prototype they describe.
const EMPTY_CHECKS = {
  home: {
    path: "/",
    prototype: "index",
    selectors: { h1: "#main-content" },
    compare: ["background", "font", "h1", "overflowX"],
  },
};
export const CHECKS = existsSync(checksPath()) ? JSON.parse(readFileSync(checksPath(), "utf8")) : EMPTY_CHECKS;
export const HOME = CHECKS.home;
export const TEXT_METRIC_KEYS = ["h1", "h2", "h3", "h4", "h5", "h6"];
export const PROTO_PATH = `/__preview/prototype/${HOME.prototype}`;
// `||`, not `??`: an empty PROTO_URL must not resolve to the origin root.
export const PROTO_URL = process.env.PROTO_URL || `${APP_URL}${PROTO_PATH}`;
// The preview container serves whichever folder dev-stack picked; the prototype leg must hit it,
// not whichever folder this machine happens to have on disk.
export const PROTOTYPE_DIR = process.env.SPEC_HTML_DIR ?? defaultPrototypeDir();
export const EXPECTED_CHECKS = 4 * WIDTHS.length; // styled, overflow, elements present, prototype match
export const EXPECTED_PROTOTYPE = 28; // shell: bar, chrome split, renders once, frame flag, starts app, frame width, switch, parity, route, images, bar, presets, defaults, scrollbars, close, reopen, order, home link, repeated nav, cross-path, inspect style, overlay, picking, scroll, save, archive, bar height, other page bar, chrome split, renders once, starts app, frame width, switch, parity, route, images, bar, presets, defaults, scrollbars, close, reopen, order, home link, repeated nav, cross-path, inspect style, overlay, picking, scroll, save, archive, bar height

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

// Returns a stop() for a server this script started, or null when one already answers.
// Always the preview build: a prod build has no prototype endpoint, and silently checking
// prod would drop half the review loop.
export async function ensureServer() {
  if (await reachable(APP_URL)) return { stop: null, started: false };
  if (process.env.SKIP_SPAWN) throw new Error(`nothing answers at ${APP_URL} and SKIP_SPAWN is set`);

  // The Dioxus server needs both halves: the wasm bundle (dx) and the compiled stylesheet. Build
  // them rather than checking against a stale public dir.
  const css = await run("npm", ["run", "css"]);
  if (css !== 0) throw new Error("cannot build the stylesheet (npm run css)");
  // The cargo-installed CLI, not npm's unrelated `dx` package.
  const client = await run(process.env.DX ?? "dx", ["build", "--web"], join(ROOT, "crates", "web"));
  if (client !== 0) throw new Error("cannot build the wasm client (dx build --web)");

  const url = new URL(APP_URL);
  const child = spawn(join(ROOT, "target/debug/web"), [], {
    cwd: ROOT,
    env: {
      ...process.env,
      PORT: url.port || "3000",
      APP_MODE: "preview",
      // Prototypes live in SPEC/html.
      SPEC_HTML_DIR: PROTOTYPE_DIR,
      POCKETBASE_URL: process.env.POCKETBASE_URL ?? "http://127.0.0.1:8090",
      // Where `dx build --web` put the wasm bundle and its index.html.
      DIOXUS_PUBLIC_PATH: join(ROOT, "target/dx/web/debug/web/public"),
    },
    stdio: ["ignore", "pipe", "pipe"],
  });
  child.on("error", (err) => {
    throw new Error(`cannot start target/debug/web (${err.message}); run ./scripts/dev-stack.sh`);
  });
  child.stderr.on("data", (chunk) => process.stderr.write(chunk));

  for (let i = 0; i < 60; i += 1) {
    if (await reachable(APP_URL)) {
      return { stop: () => child.kill("SIGTERM"), started: true };
    }
    await new Promise((resolve) => setTimeout(resolve, 500));
  }
  child.kill("SIGTERM");
  throw new Error(`server did not answer at ${APP_URL}`);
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

// Builds the preview server; returns false instead of falling back to prod. The Dioxus binary also
// needs its wasm bundle, which `dx build --web` produces.
export async function buildPreview() {
  const css = await run("npm", ["run", "css"]);
  if (css !== 0) return false;
  const client = await run(process.env.DX ?? "dx", ["build", "--web"], join(ROOT, "crates", "web"));
  if (client !== 0) return false;
  return (await run("cargo", ["build", "-q", "-p", "web", "--features", "preview"])) === 0;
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
  return m.background !== "rgba(0, 0, 0, 0)" && !["-apple-system", "system-ui", "Times"].includes(m.font);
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
