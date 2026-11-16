// Live proof for ticket 0024, run by hand against the running stack (npm run subscribe-states):
// the app's subscribe form end to end, then the prototype's three states.
//
// The form is a Dioxus server function now: one click, one call, and the section re-renders in
// place. The browser enforces `required`, so the consent box is really checked before submitting.
import { chromium } from "playwright";

const base = process.env.APP_URL ?? "http://127.0.0.1:3001";
const app = `${base}/?__preview_frame=1`; // the app's own clean document, not the review shell
let failures = 0;

const record = (label, ok, detail = "") => {
  console.log(`${ok ? "ok  " : "FAIL"} ${label}${detail ? ` - ${detail}` : ""}`);
  if (!ok) failures += 1;
};

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });

/// Check consent for real: the field is `required`, so a synthetic click would leave the submit
/// blocked by the browser instead of reaching the form's handler.
const consent = async () => {
  await page.evaluate(() => {
    const box = document.querySelector("#subscribe-consent");
    box.checked = true;
    box.dispatchEvent(new Event("change", { bubbles: true }));
  });
  return page.isChecked("#subscribe-consent");
};

/// Submits the form and reports how the page changed.
const submit = async (email) => {
  await page.goto(app, { waitUntil: "networkidle" });
  await page.fill("#subscribe-email", email);
  await consent();
  const before = await page.getAttribute("#subscribe-form", "data-proto");
  await page.locator("#subscribe-form button[type=submit]").click();
  // The call crosses the network and PocketBase; wait for the section to change state.
  const deadline = Date.now() + 12000;
  let after = before;
  while (Date.now() < deadline && after === before) {
    await page.waitForTimeout(200);
    after = await page.getAttribute("#subscribe-form", "data-proto").catch(() => before);
  }
  return after === before ? "no change" : `server function -> ${after}`;
};

/// Text of a selector, or a marker when the state never rendered.
const text = async (selector) => page.textContent(selector).catch(() => "missing");

const email = `browser.${Date.now()}@example.com`;
const successPath = await submit(email);
record(
  "a new address reaches the success state",
  (await page.getAttribute("#subscribe-form", "data-proto")) === "footer.subscribe-success",
  `${successPath}, shown: ${await text("#subscribe-success-email")}`,
);

const duplicatePath = await submit(email);
record(
  "the same address again keeps the input and says why",
  (await page.getAttribute("#subscribe-form", "data-proto")) === "footer.subscribe-error" &&
    (await page.inputValue("#subscribe-email")) === email,
  `${duplicatePath}, message: ${(await text("#subscribe-error")).trim()}`,
);

// The prototype carries the same three states by id, so a comment can be filed on each.
await page.goto(`${base}/__preview/prototype/index`, { waitUntil: "networkidle" });
for (const id of ["subscribe-success", "subscribe-error", "subscribe-unavailable"]) {
  record(`prototype has #${id}`, (await page.$(`#${id}`)) !== null);
}
// The states sit below the home page's hero: capture that section on its own.
await page.locator("#subscribe-success").scrollIntoViewIfNeeded();
await page.screenshot({ path: "e2e/screenshots/subscribe-states.png", fullPage: false });

await browser.close();
console.log(`subscribe states: ${failures === 0 ? "ok" : `${failures} failure(s)`}`);
process.exit(failures === 0 ? 0 : 1);
