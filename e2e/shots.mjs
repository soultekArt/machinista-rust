// Screenshots of the app and its prototype at three widths, with measured-token checks.
// Fails on: unstyled page, horizontal scroll, missing measured element, prototype leg broken
// or drifting. Nothing is skipped unless ALLOW_SKIP_PROTOTYPE=1 is set explicitly (e.g. a
// prod-only smoke run), and then the summary says so and the expected count drops.
import { chromium } from "playwright";
import {
  APP_URL,
  CHECKS,
  EXPECTED_CHECKS,
  HOME,
  PROTO_URL,
  WIDTHS,
  buildPreview,
  diff,
  ensureServer,
  isStyled,
  report,
  shot,
  stableMetrics,
  validateChecks,
} from "./lib.mjs";

const ALLOW_SKIP = process.env.ALLOW_SKIP_PROTOTYPE === "1";
const perWidth = 4; // styled, overflow, measured elements present, prototype match
let expected = WIDTHS.length * perWidth;

async function capture(browser, name, url, width) {
  const page = await browser.newPage({ viewport: { width, height: 900 } });
  try {
    await page.goto(url, { waitUntil: "networkidle" });
    await page.waitForTimeout(1200);
    await page.screenshot({ path: shot(`${name}-${width}`), fullPage: true });
    return await stableMetrics(page);
  } finally {
    await page.close();
  }
}

const problems = validateChecks(CHECKS);
if (problems.length > 0) {
  console.error(`FAIL e2e/checks.json:\n  ${problems.join("\n  ")}`);
  process.exit(1);
}

if (!(await buildPreview())) {
  console.error("FAIL preview build - `cargo build -p server --features preview` failed; the prototype leg cannot run");
  process.exit(1);
}

const server = await ensureServer();
const browser = await chromium.launch();
let passed = 0;
const record = (name, ok, detail) => {
  report(name, ok, detail);
  if (ok) passed += 1;
  else failed += 1;
};
let failed = 0;
try {
  for (const width of WIDTHS) {
    // The page under review is the frame's clean document (the shell URL is chrome only), so the
    // app leg and the prototype leg are measured as equals: same element, same viewport.
    const app = await capture(browser, "app", `${APP_URL}${HOME.path}?__preview_frame=1`, width);
    record(`app styled @${width}`, isStyled(app), JSON.stringify({ ...app, missing: undefined }));
    record(`app no horizontal scroll @${width}`, !app.overflowX);
    record(`measured elements present @${width}`, app.missing.length === 0, app.missing.join(", "));

    try {
      const proto = await capture(browser, "proto", PROTO_URL, width);
      const drift = diff(app, proto, HOME.compare);
      const protoMissing = proto.missing;
      record(`app matches prototype @${width}`, drift.length === 0 && protoMissing.length === 0, [...drift, ...protoMissing.map((s) => `missing ${s}`)].join(", "));
    } catch (error) {
      if (ALLOW_SKIP) {
        expected -= 1;
        console.log(`note prototype leg skipped @${width} (ALLOW_SKIP_PROTOTYPE=1): ${error.message.split("\n")[0]}`);
      } else {
        record(`app matches prototype @${width}`, false, `prototype not reachable at ${PROTO_URL}: ${error.message.split("\n")[0]}`);
      }
    }
  }
  console.log(`screenshots: e2e/screenshots/app-*.png (app), e2e/screenshots/proto-*.png (prototype)`);
} finally {
  await browser.close();
  server.stop?.();
}

// Guards against the checks themselves disappearing: the number of results must equal the
// number expected, and without an explicit opt-out that must be the full prototype matrix.
const ran = passed + failed;
console.log(`summary: ${passed}/${expected} ok (${ran} checks, ${EXPECTED_CHECKS} with the prototype leg)`);
if (ran !== expected || (failed === 0 && expected !== EXPECTED_CHECKS)) {
  console.error("FAIL check count - the browser checks did not all run");
  process.exit(1);
}
if (failed > 0) process.exit(1);
