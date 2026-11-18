// Live proof for tickets 0060-0063, run against the review stack (npm run content-editing):
// sign in at /manage, save a title, the home page shows it, reset returns the static value, an
// unauthenticated write is refused. Creates and removes a temporary editor and its rows.
import { chromium } from "playwright";
import { readFileSync } from "node:fs";

const base = process.env.APP_URL ?? "http://127.0.0.1:3001";
const pocketbase = process.env.POCKETBASE_URL ?? "http://127.0.0.1:8090";
const token = readFileSync(".pb_admin_token", "utf8").trim();
let failures = 0;

const record = (label, ok, detail = "") => {
  console.log(`${ok ? "ok  " : "FAIL"} ${label}${detail ? ` - ${detail}` : ""}`);
  if (!ok) failures += 1;
};

const admin = (path, options = {}) =>
  fetch(`${pocketbase}/api/collections/${path}`, {
    ...options,
    headers: {
      authorization: token,
      "content-type": "application/json",
      ...(options.headers ?? {}),
    },
  });

const email = `e2e-${Date.now()}@example.test`;
const password = "e2e-password-123";

const created = await admin("editors/records", {
  method: "POST",
  body: JSON.stringify({ email, password, passwordConfirm: password }),
});
const editor = await created.json();
record("a temporary editor account is created", created.ok, editor.id ?? JSON.stringify(editor));

const cleanup = async () => {
  const rows = await admin("page_content/records?perPage=100");
  if (rows.ok) {
    for (const row of (await rows.json()).items) {
      await admin(`page_content/records/${row.id}`, { method: "DELETE" });
    }
  }
  if (editor.id) await admin(`editors/records/${editor.id}`, { method: "DELETE" });
};

const browser = await chromium.launch();
try {
  const page = await browser.newPage();
  await page.goto(`${base}/manage`, { waitUntil: "networkidle" });
  const frame = page.frameLocator("#preview-frame");

  record(
    "a stranger sees only the login",
    (await frame.locator("#manage-login").count()) === 1 &&
      (await frame.locator("#manage-editor").count()) === 0,
  );

  await frame.locator("#manage-email").fill(email);
  await frame.locator("#manage-password").fill(password);
  await frame.locator("#manage-signin").click();
  await frame.locator("#manage-editor").waitFor({ timeout: 8000 });
  record(
    "signing in shows the 11 fields",
    (await frame.locator("[id^=manage-field-]").count()) === 11,
  );

  await frame.locator("#manage-field-hero-title").fill("E2E live title");
  await frame.locator("#manage-save").click();
  await frame.locator("#manage-status").filter({ hasText: "Saved" }).waitFor({ timeout: 8000 });
  await page.waitForTimeout(500);
  const stored = await (await admin("page_content/records?perPage=5")).json();
  record(
    "the save reaches PocketBase",
    (stored.items ?? []).some((row) => row.value === "E2E live title"),
    JSON.stringify((stored.items ?? []).map((row) => row.value)),
  );

  await page.goto(`${base}/`, { waitUntil: "networkidle" });
  const home = page.frameLocator("#preview-frame");
  await home.locator("#hero-title").waitFor({ timeout: 15000 });
  await page.waitForTimeout(2500);
  const homeTitle = await home.locator("#hero-title").innerText();
  record("the home page shows the saved title", homeTitle === "E2E live title", homeTitle);

  await page.goto(`${base}/manage`, { waitUntil: "networkidle" });
  await page.frameLocator("#preview-frame").locator("#manage-editor").waitFor({ timeout: 8000 });
  await page.frameLocator("#preview-frame").locator("#manage-reset-hero-title").click();
  await page
    .frameLocator("#preview-frame")
    .locator("#manage-status")
    .filter({ hasText: "Reset" })
    .waitFor({ timeout: 8000 });

  await page.waitForTimeout(500);
  await page.goto(`${base}/`, { waitUntil: "networkidle" });
  const after = page.frameLocator("#preview-frame");
  await after.locator("#hero-title").waitFor({ timeout: 15000 });
  await page.waitForTimeout(2500);
  const resetTitle = await after.locator("#hero-title").innerText();
  record("reset returns the static title", resetTitle === "ImMoRtAL MemORIES", resetTitle);

  // 0066: the Inspect content panel is readable and uncramped at the sidebar's width.
  await page.goto(`${base}/`, { waitUntil: "networkidle" });
  await page.locator('[data-preview-action="inspect"]').click();
  const homeFrame = page.frameLocator("#preview-frame");
  await homeFrame.locator("#tarot-card").click({ position: { x: 10, y: 10 } });
  const edit = page.locator("#preview-edit");
  await edit.waitFor({ state: "visible", timeout: 8000 });
  const panel = await page.evaluate(() => {
    const box = document.getElementById("preview-edit");
    const fields = [...box.querySelectorAll(".field")];
    const rect = (el) => el.getBoundingClientRect();
    const gaps = fields.slice(1).map((field, i) => rect(field).top - rect(fields[i]).bottom);
    const control = fields[0].querySelector("input, textarea");
    return {
      fields: fields.length,
      minGap: gaps.length ? Math.min(...gaps) : Infinity,
      controlWidth: rect(control).width,
      fieldWidth: rect(fields[0]).width,
      saveHeight: rect(box.querySelector("#edit-save")).height,
      resetHeights: [...box.querySelectorAll("[data-edit-reset]")].map((b) => rect(b).height),
      overflow: box.scrollWidth > box.clientWidth,
    };
  });
  record("inspect: the picked card lists its 3 fields", panel.fields === 3, String(panel.fields));
  record("inspect: the fields are separated", panel.minGap >= 8, `${panel.minGap}px`);
  record(
    "inspect: the control spans the field",
    panel.controlWidth >= panel.fieldWidth - 28,
    `${Math.round(panel.controlWidth)} of ${Math.round(panel.fieldWidth)}px`,
  );
  record("inspect: Save content is a 44px target", panel.saveHeight >= 44, `${panel.saveHeight}px`);
  record(
    "inspect: Reset is a 44px target",
    panel.resetHeights.length === panel.fields && panel.resetHeights.every((height) => height >= 44),
    panel.resetHeights.map((height) => Math.round(height)).join(", "),
  );
  record("inspect: the panel does not overflow sideways", !panel.overflow);

  const refused = await fetch(`${base}/manage/content`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ page: "home", values: { "hero.title": "Nope" } }),
  });
  record("an unauthenticated write is refused", refused.status === 401, `status ${refused.status}`);
} finally {
  await browser.close();
  await cleanup();
}

console.log(`content editing: ${failures === 0 ? "ok" : `${failures} failure(s)`}`);
process.exit(failures === 0 ? 0 : 1);
