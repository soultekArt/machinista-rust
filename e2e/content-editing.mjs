// Live proof for tickets 0060-0063 and 0070, run against the review stack (npm run
// content-editing): the first-run setup card on an empty `editors` collection, sign in, save a
// title, the home page shows it, reset returns the static value, an unauthenticated write is
// refused. Creates and removes a temporary editor and its rows; on an empty collection the
// account the setup form creates is removed again, so the first run stays available.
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

// 0070: the first-run legs run only while `editors` is empty, and the account they create is
// deleted in cleanup, so the run never consumes the real first run.
const start = await admin("editors/records?perPage=1");
const firstRun = start.ok && ((await start.json()).items ?? []).length === 0;

let editorId = null;

const countEditors = async () => {
  const response = await admin("editors/records?perPage=200");
  return response.ok ? ((await response.json()).items ?? []).length : -1;
};

const cleanup = async () => {
  const rows = await admin("page_content/records?perPage=100");
  if (rows.ok) {
    for (const row of (await rows.json()).items) {
      await admin(`page_content/records/${row.id}`, { method: "DELETE" });
    }
  }
  if (editorId) await admin(`editors/records/${editorId}`, { method: "DELETE" });
};

const browser = await chromium.launch();
try {
  const page = await browser.newPage();
  await page.goto(`${base}/manage`, { waitUntil: "networkidle" });
  const frame = page.frameLocator("#preview-frame");

  if (firstRun) {
    // 0070: with no editor account, /manage offers the setup card only.
    record(
      "first run: only the setup card is shown",
      (await frame.locator("#manage-setup").count()) === 1 &&
        (await frame.locator("#manage-login").count()) === 0 &&
        (await frame.locator("#manage-title").count()) === 1,
    );
    await frame.locator("#manage-setup-email").fill(email);
    await frame.locator("#manage-setup-password").fill(password);
    await frame.locator("#manage-setup-confirm").fill(password);
    await frame.locator("#manage-setup-submit").click();
    await frame.locator("#manage-editor").waitFor({ timeout: 8000 });
    const account = await (await admin("editors/records?perPage=1")).json();
    editorId = account.items?.[0]?.id ?? null;
    record(
      "first run: the setup form created the one editor",
      Boolean(editorId),
      editorId ?? "no record",
    );
    // The setup POST signs the editor in; the save flow below starts from this session.
  } else {
    const created = await admin("editors/records", {
      method: "POST",
      body: JSON.stringify({ email, password, passwordConfirm: password }),
    });
    const editor = await created.json();
    editorId = editor.id;
    record("a temporary editor account is created", created.ok, editor.id ?? JSON.stringify(editor));

    record(
      "a stranger sees only the login",
      (await frame.locator("#manage-login").count()) === 1 &&
        (await frame.locator("#manage-editor").count()) === 0,
    );

    await frame.locator("#manage-email").fill(email);
    await frame.locator("#manage-password").fill(password);
    await frame.locator("#manage-signin").click();
    await frame.locator("#manage-editor").waitFor({ timeout: 8000 });
  }

  // 0070: once an account exists the setup route is closed: 409, and no second editor.
  const beforeRefusal = await countEditors();
  const refusedSetup = await fetch(`${base}/manage/setup`, {
    method: "POST",
    headers: { "content-type": "application/x-www-form-urlencoded", origin: base },
    body: "email=again%40example.test&password=longenough&confirm=longenough",
  });
  record(
    "setup is refused while an editor exists",
    refusedSetup.status === 409,
    `status ${refusedSetup.status}`,
  );
  const afterRefusal = await countEditors();
  record(
    "the refusal created no second editor",
    afterRefusal === beforeRefusal,
    `${beforeRefusal} -> ${afterRefusal}`,
  );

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
  // 0093: reset has no other confirmation, so it keeps the toast.
  const resetToast = page.frameLocator("#preview-frame").locator("#manage-toast");
  record(
    "reset: the toast confirms it",
    (await resetToast.isVisible()) && (await resetToast.innerText()).includes("Reset"),
    (await resetToast.innerText()).trim(),
  );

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

  // 0085: with Inspect open, a section header picks its section instead of collapsing it.
  await page.goto(`${base}/manage`, { waitUntil: "networkidle" });
  const manage = page.frameLocator("#preview-frame");
  await manage.locator("#manage-editor").waitFor({ timeout: 8000 });

  // 0093/0095: the app's editor agrees with the prototype — a 112px rail, the group rules spanning
  // the full column to the right rule, and the content and panel keeping their 40px inset.
  const layout = await manage.locator("#manage-form").evaluate((form) => {
    const box = (el) => el.getBoundingClientRect();
    const sections = [...form.querySelectorAll("details")];
    const actions = document.getElementById("manage-actions");
    const field = document.getElementById("manage-field-hero-title");
    return {
      paneWidth: Math.round(box(document.getElementById("manage-pages-pane")).width),
      formRight: Math.round(box(form).right),
      ruleRight: Math.round(box(sections[0]).right),
      fieldGap: Math.round(box(form).right - box(field).right),
      actionsGap: Math.round(box(form).right - box(actions).right),
      rulesFullWidth: sections.every((section) => Math.abs(box(section).left - box(form).left) < 1),
    };
  });
  record(
    "layout: the rail is 112px and the rules close on the right rule",
    layout.paneWidth === 112 &&
      layout.ruleRight === layout.formRight - 1 &&
      layout.fieldGap === 41 &&
      layout.actionsGap === 41 &&
      layout.rulesFullWidth,
    JSON.stringify(layout),
  );
  await manage.locator("#manage-pages-toggle").click();
  await page.waitForTimeout(250);
  const foldedWidth = await manage
    .locator("#manage-pages-pane")
    .evaluate((pane) => Math.round(pane.getBoundingClientRect().width));
  record("layout: the folded rail is 64px", foldedWidth === 64, `${foldedWidth}px`);
  await manage.locator("#manage-pages-toggle").click();
  await page.waitForTimeout(250);

  await page.locator('[data-preview-action="inspect"]').click();
  const section = manage.locator("#manage-section-card");
  record("inspect: the card section starts closed", (await section.getAttribute("open")) === null);
  await manage.locator("#manage-section-card summary").click();
  await page.waitForTimeout(400);
  const pickedSection = await page.evaluate(
    () => document.getElementById("inspect-picked")?.innerText.trim() ?? "",
  );
  const stillClosed = (await section.getAttribute("open")) === null;
  record(
    "inspect: a section header picks its section and does not collapse it",
    pickedSection === "#manage-section-card" && stillClosed,
    JSON.stringify({ pickedSection, stillClosed }),
  );

  // 0089: the save button carries the state; no sentence beside it, a toast for success and an
  // inline error line (hidden when clean). Inspect floats over the frame's right side, so it is
  // closed first — the save button sits under it.
  if (await page.evaluate(() => !document.getElementById("preview-inspect").hidden)) {
    await page.locator('[data-preview-action="inspect"]').click();
    await page.waitForTimeout(300);
  }
  const saveButton = manage.locator("#manage-save");
  const saveState = () => saveButton.getAttribute("data-state");
  const panelText = await manage.locator("#manage-actions").innerText();
  record(
    "save: the panel has no status sentence",
    !panelText.includes("Everything is at the site default.") &&
      (await manage.locator("#manage-error-line").getAttribute("hidden")) !== null,
    panelText.replace(/\s+/g, " ").trim(),
  );
  record("save: starts clean", (await saveState()) === "clean", await saveState());
  await manage.locator("#manage-field-hero-title").fill("Dirty title");
  await page.waitForTimeout(200);
  record("save: typing makes it dirty", (await saveState()) === "dirty", await saveState());
  await saveButton.click();
  await page.waitForTimeout(250);
  const saved = {
    state: await saveState(),
    toastHidden: (await manage.locator("#manage-toast").getAttribute("hidden")) !== null,
    toast: (await manage.locator("#manage-toast").innerText()).trim(),
  };
  // 0093: the button alone confirms a save; the toast is for reset and upload.
  record(
    "save: the saved state shows the button and no toast",
    saved.state === "saved" && saved.toastHidden && saved.toast === "",
    JSON.stringify(saved),
  );
  await page.waitForTimeout(1000);
  record("save: afterwards the button is clean again", (await saveState()) === "clean", await saveState());

  // 0093: a refused save shows red text with no box, fades on the button's 800ms clock and empties;
  // the button stays dirty. The registry refuses a non-http url, so nothing is written.
  // A save reloads the page after 1.2s, so let the fresh document land before editing again.
  await page.waitForTimeout(1800);
  await manage.locator("#manage-editor").waitFor({ timeout: 8000 });
  await manage.locator("#manage-section-listen summary").click();
  await manage.locator("#manage-field-listen-spotify").fill("ftp://example.test/x");
  await saveButton.click();
  const errorLine = manage.locator("#manage-error-line");
  await errorLine.waitFor({ state: "visible", timeout: 8000 });
  const failed = await errorLine.evaluate((el) => {
    const cs = getComputedStyle(el);
    return {
      text: el.textContent.trim(),
      color: cs.color,
      border: cs.borderTopWidth,
      save: document.getElementById("manage-save").dataset.state,
      toastHidden: document.getElementById("manage-toast").hidden,
    };
  });
  record(
    "save: a refused save is red text without a box",
    failed.color === "rgb(220, 38, 38)" &&
      failed.border === "0px" &&
      failed.text.startsWith("Not saved") &&
      failed.save === "dirty" &&
      failed.toastHidden,
    JSON.stringify(failed),
  );
  await page.waitForTimeout(1200);
  const faded = await errorLine.evaluate((el) => ({
    hidden: el.hidden,
    text: el.textContent.trim(),
    save: document.getElementById("manage-save").dataset.state,
  }));
  record(
    "save: the error fades and empties, the button stays dirty",
    faded.hidden && faded.text === "" && faded.save === "dirty",
    JSON.stringify(faded),
  );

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
