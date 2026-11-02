// Review-loop check: the Prototype button shows SPEC/html, and the app and prototype expose the
// same components in the same order (the join key behind every review comment).
// Needs the app running with the preview feature: `./scripts/dev-stack.sh` or `npm run shots`.
import { chromium } from "playwright";
import { APP_URL, CHECKS, EXPECTED_COMPARE, PROTO_URL, buildPreview, ensureServer, report, shot, validateChecks } from "./lib.mjs";

const ORDER_JS = () => [...document.querySelectorAll("[data-proto]")].map((node) => node.getAttribute("data-proto"));

// `target` is a Page, or a FrameLocator for the prototype iframe.
async function componentOrder(target) {
  return target.locator("body").first().evaluate(ORDER_JS);
}

const problems = validateChecks(CHECKS);
if (problems.length > 0) {
  console.error(`FAIL e2e/checks.json:\n  ${problems.join("\n  ")}`);
  process.exit(1);
}
if (!(await buildPreview())) {
  console.error("FAIL preview build - `cargo build -p server --features preview` failed");
  process.exit(1);
}

// A throw from Playwright (bar missing, iframe never loads) must read as a failure, not a crash.
const server = await ensureServer();
const browser = await chromium.launch();
const crash = (step) => report(`crash in ${step}`, false);
let ok = true;
const record = (name, passed, detail) => {
  ok = report(name, passed, detail) && ok;
};
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  await page.goto(APP_URL, { waitUntil: "networkidle" });

  const hasBar = await page.locator("#preview-bar").isVisible().catch(() => false);
  if (!hasBar) {
    record("preview bar present", false, "app is running without the preview feature");
  } else {
    record("preview bar present", true);
    await page.click('[data-preview-action="prototype"]');
    await page.waitForSelector("#preview-prototype:not(.hidden)");
    const frame = page.frameLocator("#preview-prototype");
    await frame.locator("body").waitFor({ timeout: 15000 });
    record("prototype loads in the iframe", true, PROTO_URL);

    const appOrder = await componentOrder(page);
    const protoOrder = await componentOrder(frame);
    const same = appOrder.length > 0 && JSON.stringify(appOrder) === JSON.stringify(protoOrder);
    record("components in the same order", same, same ? `${appOrder.length} markers` : `app ${appOrder.length} vs prototype ${protoOrder.length}`);
    await page.screenshot({ path: shot("compare-prototype"), fullPage: false });
  }
  console.log("screenshot: e2e/screenshots/compare-prototype.png");
} catch (error) {
  crash(error.message.split("\n")[0]);
  ok = false;
} finally {
  await browser.close();
  server.stop?.();
}

if (ok) console.log(`summary: ${EXPECTED_COMPARE}/${EXPECTED_COMPARE} ok`);
if (!ok) process.exit(1);
