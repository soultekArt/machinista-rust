// Browser check for the shared top menu and the four functional preview pages: Dashboard,
// Manage, Library (through the same-origin native proxy) and Probe. Works against the live
// dev-stack or starts the preview web + native fixture library servers itself.
import { chromium } from "playwright";
import { APP_URL, buildPreview, ensureLibraryServer, ensureServer, report, shot } from "./lib.mjs";

const EXPECTED = 17;
const NAV = [
  ["Dashboard", "/"],
  ["Manage", "/manage"],
  ["Library", "/library"],
  ["Probe", "/probe"],
];
const PAGES = [
  ["dashboard", "/?__preview_frame=1"],
  ["manage", "/manage?__preview_frame=1"],
  ["library", "/library"],
  ["probe", "/probe"],
];

let ran = 0;
let failed = 0;
const record = (name, ok, detail = "") => {
  ran += 1;
  report(name, ok, detail);
  if (!ok) failed += 1;
};

const pathOf = (frame) => {
  try {
    return new URL(frame.url()).pathname;
  } catch {
    return "";
  }
};

async function frameAt(page, path, timeout = 15000) {
  const deadline = Date.now() + timeout;
  for (;;) {
    const found = page.frames().find((f) => pathOf(f) === path && f.url().includes("__preview_frame=1"));
    if (found) {
      await found.locator("body").waitFor({ timeout: 5000 }).catch(() => {});
      return found;
    }
    if (Date.now() > deadline) throw new Error(`no review frame at ${path}`);
    await page.waitForTimeout(100);
  }
}

const navIn = (frame) =>
  frame.evaluate(() =>
    [...document.querySelectorAll("#app-nav a")].map((a) => ({
      label: a.textContent.trim(),
      href: a.getAttribute("href"),
      current: a.getAttribute("aria-current"),
    })),
  );

function navMatches(nav, activeHref) {
  return (
    nav.length === NAV.length &&
    NAV.every(([label, href], index) =>
      nav[index].label === label &&
      nav[index].href === href &&
      nav[index].current === (href === activeHref ? "page" : "false"),
    )
  );
}

const activeHrefFor = (path) => (path === "/" ? "/" : path);

if (!(await buildPreview())) {
  console.error("FAIL preview build - `scripts/build-preview.sh` failed; the browser check cannot run");
  process.exit(1);
}
const library = await ensureLibraryServer();
const server = await ensureServer();
const browser = await chromium.launch();
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  await page.goto(APP_URL, { waitUntil: "networkidle" });
  await page.locator("#preview-frame").waitFor({ state: "visible" });
  let frame = await frameAt(page, "/");
  const dashboardBars = await page.evaluate(() => ({
    shell: document.querySelectorAll("#preview-bar").length,
    inFrame: document.querySelector("#preview-frame").contentDocument?.querySelectorAll("#preview-bar").length ?? -1,
  }));
  record(
    "Dashboard carries the shared top menu inside the single preview shell",
    navMatches(await navIn(frame), "/") && dashboardBars.shell === 1 && dashboardBars.inFrame === 0,
    JSON.stringify({ nav: await navIn(frame), bars: dashboardBars }),
  );
  record(
    "Dashboard keeps its overview landmark",
    (await frame.locator("#home-overview").count()) === 1,
  );

  await frame.locator('#app-nav a[href="/library"]').click();
  frame = await frameAt(page, "/library");
  await frame.locator("#library-samples [data-panel-state='populated']").waitFor({ state: "visible" });
  record(
    "top menu reaches Library through the native proxy with Library current",
    navMatches(await navIn(frame), "/library") &&
      (await frame.locator("#library-header").count()) === 1 &&
      (await frame.locator("#preview-bar").count()) === 0,
    JSON.stringify({ nav: await navIn(frame), url: frame.url() }),
  );
  record(
    "Library lists the fixture sample folder",
    (await frame.locator("#library-samples [data-library-rows] tr").count()) === 1 &&
      (await frame.locator("#library-samples [data-library-rows]").innerText()).includes("Drums"),
  );
  await frame.locator("#library-samples [data-library-rows] [data-library-action='open-folder']").first().click();
  await frame.waitForFunction(() => document.querySelectorAll("#library-samples [data-library-rows] tr").length === 2);
  const sampleRows = await frame.locator("#library-samples [data-library-rows]").innerText();
  await frame.locator("#library-samples [data-library-rows] button[data-library-action='preview']").first().click();
  await frame.waitForFunction(() => document.querySelector("[data-library-audio]")?.getAttribute("src")?.includes("/api/file?path="));
  const audioSrc = await frame.locator("[data-library-audio]").getAttribute("src");
  const firstDownload = await frame.locator("#library-samples [data-library-rows] a[download]").first().getAttribute("href");
  record(
    "Library folder opens and preview/download use same-origin /api/file",
    sampleRows.includes("Kick-808-A.wav") &&
      sampleRows.includes("Loop-Groove-120.mp3") &&
      audioSrc === "/api/file?path=Drums%2FKick-808-A.wav" &&
      firstDownload === "/api/file?path=Drums%2FKick-808-A.wav&download=1",
    JSON.stringify({ audioSrc, firstDownload }),
  );
  const api = await frame.evaluate(async () => {
    const list = await fetch("/api/list?source=sd&path=Drums", { headers: { Accept: "application/json" } });
    const json = await list.json();
    const audio = await fetch("/api/file?path=Drums%2FKick-808-A.wav", { headers: { Range: "bytes=0-3" } });
    const bytes = await audio.arrayBuffer();
    return {
      listStatus: list.status,
      entries: (json.entries ?? []).map((entry) => entry.name),
      rangeStatus: audio.status,
      rangeBytes: bytes.byteLength,
    };
  });
  record(
    "same-origin API proxy lists the folder and forwards audio Range",
    api.listStatus === 200 &&
      api.entries.includes("Kick-808-A.wav") &&
      api.entries.includes("Loop-Groove-120.mp3") &&
      api.rangeStatus === 206 &&
      api.rangeBytes === 4,
    JSON.stringify(api),
  );

  await frame.locator("[data-library-tab='projects']").click();
  await frame.locator("#library-projects [data-panel-state='populated']").waitFor({ state: "visible" });
  record(
    "Library Projects lists the fixture project with a download link",
    (await frame.locator("#library-projects [data-library-rows] tr").count()) === 1 &&
      (await frame.locator("#library-projects [data-library-rows]").innerText()).includes("current.json") &&
      (await frame.locator("#library-projects [data-library-rows] a[download]").first().getAttribute("href"))?.startsWith("/api/projects/file"),
  );
  await frame.locator("[data-library-tab='presets']").click();
  await frame.locator("#library-presets [data-panel-state='populated']").waitFor({ state: "visible" });
  const presetsText = await frame.locator("#library-presets [data-library-rows]").innerText();
  record(
    "Library Presets lists the Sound and Group fixtures",
    (await frame.locator("#library-presets [data-library-rows] tr").count()) === 2 &&
      presetsText.includes("Warm Pad") &&
      presetsText.includes("808 Kit") &&
      (await frame.locator("#library-presets [data-library-rows] a[download]").first().getAttribute("href"))?.startsWith("/api/presets/file"),
  );

  await frame.locator('#app-nav a[href="/probe"]').click();
  frame = await frameAt(page, "/probe");
  record(
    "top menu reaches Probe with Probe current",
    navMatches(await navIn(frame), "/probe") &&
      (await frame.locator("#probe-title").count()) === 1 &&
      (await frame.locator("#probe-title").isVisible()) &&
      (await frame.locator("#preview-bar").count()) === 0,
    JSON.stringify({ nav: await navIn(frame), url: frame.url() }),
  );
  record(
    "Probe renders its MK2, MK3 and help sections",
    (await frame.locator("#probe-mk2").count()) === 1 &&
      (await frame.locator("#probe-mk3").count()) === 1 &&
      (await frame.locator("#probe-help").count()) === 1,
  );

  await frame.locator('#app-nav a[href="/manage"]').click();
  frame = await frameAt(page, "/manage");
  record(
    "top menu reaches Manage with Manage current",
    navMatches(await navIn(frame), "/manage") &&
      (await frame.locator("#manage-page").count()) === 1 &&
      (await frame.locator("#preview-bar").count()) === 0,
    JSON.stringify({ nav: await navIn(frame), url: frame.url() }),
  );
  record(
    "Manage renders its working lifecycle content",
    (await frame.locator("#manage-title").count()) === 1 &&
      (await frame.locator("#manage-title").isVisible()) &&
      ((await frame.locator("#manage-login").count()) === 1 ||
        (await frame.locator("#manage-setup").count()) === 1 ||
        (await frame.locator("#manage-editor").count()) === 1),
  );

  await frame.locator('#app-nav a[href="/"]').click();
  frame = await frameAt(page, "/");
  record(
    "top menu returns to Dashboard with Dashboard current",
    navMatches(await navIn(frame), "/") && (await frame.locator("#home-overview").count()) === 1,
    JSON.stringify({ nav: await navIn(frame), url: frame.url() }),
  );

  const statuses = [];
  for (const [, href] of NAV) {
    const response = await page.request.get(`${APP_URL}${href}`);
    statuses.push({ href, status: response.status() });
  }
  record(
    "every top-menu href answers 200",
    statuses.every((entry) => entry.status === 200),
    JSON.stringify(statuses),
  );
  await page.close();

  const direct = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  for (const width of [375, 768, 1280]) {
    await direct.setViewportSize({ width, height: 900 });
    let ok = true;
    const drift = [];
    for (const [name, path] of PAGES) {
      await direct.goto(`${APP_URL}${path}`, { waitUntil: "load" });
      await direct.waitForTimeout(150);
      const info = await direct.evaluate(() => ({
        nav: [...document.querySelectorAll("#app-nav a")].map((a) => ({
          label: a.textContent.trim(),
          href: a.getAttribute("href"),
          current: a.getAttribute("aria-current"),
        })),
        overflowX: document.documentElement.scrollWidth > window.innerWidth,
        shellBar: document.querySelectorAll("#preview-bar").length,
      }));
      const pathname = new URL(path, APP_URL).pathname;
      if (!navMatches(info.nav, activeHrefFor(pathname)) || info.overflowX || info.shellBar !== 0) {
        ok = false;
        drift.push({ name, ...info });
      }
      await direct.screenshot({ path: shot(`navigation-${name}-${width}`), fullPage: true });
    }
    record(
      `all four direct pages show the shared bar with no horizontal scroll @${width}`,
      ok,
      JSON.stringify(drift),
    );
  }
  await direct.close();
} catch (error) {
  record("navigation check completed", false, error.message.split("\n")[0]);
} finally {
  await browser.close();
  server.stop?.();
  library.stop?.();
}

const passed = ran - failed;
console.log(`summary: ${passed}/${EXPECTED} ok (${ran} checks)`);
if (failed > 0 || ran !== EXPECTED) process.exit(1);
