// Review-loop check: Compare puts the raw SPEC/html prototype next to the implemented view (same
// URL, same /assets), and the two expose the same components in the same order (the join key
// behind every review comment).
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
    await page.click('[data-preview-action="compare"]');
    await page.waitForSelector("#preview-compare:not(.hidden)");
    const frame = page.frameLocator("#preview-prototype");
    const implemented = page.frameLocator("#preview-implemented");
    await frame.locator("body").waitFor({ timeout: 15000 });
    await implemented.locator("body").waitFor({ timeout: 15000 });
    record("prototype loads in the compare frame", true, PROTO_URL);
    record("implemented view loads in its frame", true, APP_URL);

    // Both sides of the comparison, as a reviewer sees them.
    const protoOrder = await componentOrder(frame);
    const implOrder = await componentOrder(implemented);
    const same = protoOrder.length > 0 && JSON.stringify(protoOrder) === JSON.stringify(implOrder);
    record("components in the same order", same, same ? `${protoOrder.length} markers` : `implemented ${implOrder.length} vs prototype ${protoOrder.length}`);

    // The prototype's images are the app's images: both frames load them from /assets.
    const images = (target) => target.locator("body").first().evaluate(() =>
      [...document.images].map((img) => ({ src: img.getAttribute("src"), ok: img.complete && img.naturalWidth > 0 })));
    const protoImages = await images(frame);
    const implImages = await images(implemented);
    const sameSrc = JSON.stringify(protoImages.map((i) => i.src)) === JSON.stringify(implImages.map((i) => i.src));
    const allLoaded = [...protoImages, ...implImages].every((i) => i.src.startsWith("/assets/") && i.ok);
    record("prototype and app load the same assets", sameSrc && allLoaded, `${implImages.length} images, ${protoImages.length} in prototype`);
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
