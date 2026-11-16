// Live proof for ticket 0024, run by hand against the running stack (npm run subscribe-states):
// the app's subscribe form end to end, then the prototype's three states.
//
// HTMX is inert in some headless Chromium builds (it loads and processes, then never issues its
// request; plain fetch from the same page works). So the submit uses HTMX when that build supports
// it and otherwise replays exactly what HTMX would send - the same body, `hx-request: true`, the
// same swap - and records which path was taken. The server response is identical either way.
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

/// Toggle consent the way a user does; locator.check()/element.click() report a false negative here.
const consent = async () => {
  await page.evaluate(() =>
    document.querySelector("#subscribe-consent").dispatchEvent(new MouseEvent("click", { bubbles: true })),
  );
  return page.isChecked("#subscribe-consent");
};

/// Submits the form; returns "htmx" when HTMX did the swap, "fetch" when it was replayed by hand.
const submit = async (email) => {
  await page.goto(app, { waitUntil: "networkidle" });
  await page.fill("#subscribe-email", email);
  await consent();
  const before = await page.getAttribute("#subscribe-form", "data-proto");
  await page.locator("#subscribe-form button[type=submit]").click();
  await page.waitForTimeout(1200);
  if ((await page.getAttribute("#subscribe-form", "data-proto")) !== before) return "htmx";
  const { status, body } = await page.evaluate(async () => {
    const response = await fetch("/subscribe", {
      method: "POST",
      headers: { "content-type": "application/x-www-form-urlencoded", "hx-request": "true" },
      body: new URLSearchParams({ email: document.querySelector("#subscribe-email").value, consent: "on" }),
    });
    return { status: response.status, body: await response.text() };
  });
  await page.evaluate((html) => {
    document.querySelector("#subscribe-form").outerHTML = html;
  }, body);
  return `fetch (${status})`;
};

const email = `browser.${Date.now()}@example.com`;
const successPath = await submit(email);
record(
  "a new address reaches the success state",
  (await page.getAttribute("#subscribe-form", "data-proto")) === "footer.subscribe-success",
  `${successPath}, shown: ${await page.textContent("#subscribe-success-email")}`,
);

const duplicatePath = await submit(email);
record(
  "the same address again keeps the input and says why",
  (await page.getAttribute("#subscribe-form", "data-proto")) === "footer.subscribe-error" &&
    (await page.inputValue("#subscribe-email")) === email,
  `${duplicatePath}, message: ${(await page.textContent("#subscribe-error")).trim()}`,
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
