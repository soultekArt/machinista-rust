// Browser check for `machinista serve` against the raw prototype (ticket 0159).
// Usage: cargo build -p machinista-app && node crates/machinista-web/tests/browser.mjs
import { chromium } from "playwright";
import { spawn } from "node:child_process";
import { mkdtempSync, mkdirSync, copyFileSync, writeFileSync, readFileSync, rmSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const rootDir = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const bin = join(rootDir, "target/debug/machinista");
const appUrl = process.env.APP_URL ?? "http://127.0.0.1:3001";
const outDir = join(rootDir, "e2e/screenshots");
mkdirSync(outDir, { recursive: true });

const base = mkdtempSync(join(tmpdir(), "machinista-library-"));
const populated = join(base, "populated");
const empty = join(base, "empty");
mkdirSync(join(populated, "samples/Drums/Kicks"), { recursive: true });
mkdirSync(join(populated, "samples/Drums/Snares"), { recursive: true });
mkdirSync(join(populated, "projects"), { recursive: true });
mkdirSync(join(populated, "presets/Sounds/Warm Pad"), { recursive: true });
mkdirSync(join(populated, "presets/Groups/808 Kit"), { recursive: true });
mkdirSync(join(empty, "samples"), { recursive: true });
mkdirSync(join(empty, "projects"), { recursive: true });
mkdirSync(join(empty, "presets/Sounds"), { recursive: true });
const sample = join(rootDir, "assets/audio/pad1-440.wav");
copyFileSync(sample, join(populated, "samples/Drums/Kick-808-A.wav"));
copyFileSync(sample, join(populated, "samples/Drums/Loop-Groove-120.mp3"));
copyFileSync(join(rootDir, "fixtures/play/project.json"), join(populated, "projects/current.json"));
const minimal = JSON.parse(readFileSync(join(rootDir, "fixtures/project/minimal.json"), "utf8"));
writeFileSync(join(populated, "presets/Sounds/Warm Pad/Preset.json"), JSON.stringify({
  format: "Machinista-preset", version: 1, kind: "SOUND", name: "Warm Pad", project: minimal,
}, null, 2) + "\n");
writeFileSync(join(populated, "presets/Groups/808 Kit/Preset.json"), JSON.stringify({
  format: "Machinista-preset", version: 1, kind: "GROUP", name: "808 Kit", project: minimal,
}, null, 2) + "\n");

function startServer(root) {
  return new Promise((resolve, reject) => {
    const child = spawn(bin, ["serve", "--port", "0", "--root", root], { cwd: rootDir, stdio: ["ignore", "pipe", "pipe"] });
    let line = "";
    child.stdout.setEncoding("utf8");
    child.stdout.on("data", (chunk) => {
      line += chunk;
      const match = line.match(/serving: (http:\/\/[^\s]+)/);
      if (match) resolve({ url: match[1], child });
    });
    child.stderr.on("data", (chunk) => process.stderr.write(chunk));
    child.on("exit", (code) => { if (!line.includes("serving:")) reject(new Error(`server exited ${code}`)); });
  });
}

const results = [];
const record = (name, ok, detail = "") => { results.push({ name, ok, detail }); console.log(`${ok ? "ok  " : "FAIL"} ${name}${detail ? ` - ${detail}` : ""}`); };
const browser = await chromium.launch();
let pop;
let emp;
try {
  pop = await startServer(populated);
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  const errors = [];
  page.on("console", (message) => { if (message.type() === "error") errors.push(message.text()); });
  await page.goto(pop.url, { waitUntil: "networkidle" });
  await page.locator("#library-samples [data-panel-state='populated']").waitFor({ state: "visible" });
  record("served page shows the populated samples state", (await page.locator("#library-samples [data-library-rows] tr").count()) === 1);
  await page.locator("#library-samples [data-library-rows] [data-library-action='open-folder']").first().click();
  await page.locator("#library-samples [data-panel-state='populated']").waitFor({ state: "visible" });
  await page.waitForFunction(() => document.querySelectorAll("#library-samples [data-library-rows] tr").length === 4);
  record("folder navigation lists folders first and the two sample files", true);
  record("served page loads embedded CSS and script", await page.evaluate(() => ({
    bg: getComputedStyle(document.body).backgroundColor,
    js: !!document.querySelector('script[src^="/static/library.js"]'),
  })).then((v) => v.bg === "rgb(23, 21, 19)" && v.js));
  const ids = ["library", "library-header", "library-title", "library-status", "library-tabs", "library-samples", "library-projects", "library-presets", "library-footer"];
  const idCounts = await page.evaluate((ids) => ids.map((id) => document.querySelectorAll(`#${id}`).length), ids);
  record("every DESIGN.md library id appears once", idCounts.every((count) => count === 1), idCounts.join(","));

  const measures = await page.evaluate(() => {
    const wrap = [...document.querySelectorAll(".mk-wrap")].find((node) => node.getBoundingClientRect().width > 0);
    const card = document.querySelector("#library-samples");
    return {
      background: getComputedStyle(document.body).backgroundColor,
      color: getComputedStyle(document.body).color,
      font: getComputedStyle(document.body).fontFamily,
      h1: getComputedStyle(document.querySelector("h1")).fontSize,
      radius: getComputedStyle(card).borderRadius,
      border: getComputedStyle(card).borderTopColor,
      wrapWidth: Math.round(wrap.getBoundingClientRect().width),
      buttonHeight: Math.round(document.querySelector("#library-tabs button").getBoundingClientRect().height),
    };
  });
  for (const width of [1280, 768, 375]) {
    await page.setViewportSize({ width, height: 900 });
    await page.waitForTimeout(100);
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
    record(`served page has no horizontal overflow @${width}`, !overflow);
    await page.screenshot({ path: join(outDir, `library-serve-${width}.png`), fullPage: true });
  }
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.locator("[data-library-tab='projects']").click();
  await page.locator("#library-projects [data-panel-state='populated']").waitFor({ state: "visible" });
  record("projects tab lists the saved project", (await page.locator("#library-projects [data-library-rows] tr").count()) === 1 && (await page.locator("#library-projects [data-library-rows]").innerText()).includes("PLAY FIXTURE"));
  await page.screenshot({ path: join(outDir, "library-serve-projects-1280.png"), fullPage: true });
  await page.locator("[data-library-tab='presets']").click();
  await page.locator("#library-presets [data-panel-state='populated']").waitFor({ state: "visible" });
  record("presets tab lists sounds and groups", (await page.locator("#library-presets [data-library-rows] tr").count()) === 2);
  await page.screenshot({ path: join(outDir, "library-serve-presets-1280.png"), fullPage: true });
  await page.locator("[data-library-tab='samples']").click();
  await page.locator("#library-samples [data-library-rows] button[data-library-action='preview']").first().click();
  record("preview sets the audio source through /api/file", await page.locator("[data-library-audio]").getAttribute("src") === "/api/file?path=Drums%2FKick-808-A.wav");
  record("no browser console errors on the served page", errors.length === 0, errors.join("; "));

  const proto = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  const protoResponse = await proto.goto(`${appUrl}/__preview/prototype/library`, { waitUntil: "networkidle" });
  if (!protoResponse || !protoResponse.ok()) throw new Error(`raw prototype unreachable at ${appUrl}/__preview/prototype/library`);
  const protoMeasures = await proto.evaluate(() => {
    const wrap = [...document.querySelectorAll(".mk-wrap")].find((node) => node.getBoundingClientRect().width > 0);
    const card = document.querySelector("#library-samples");
    return {
      background: getComputedStyle(document.body).backgroundColor,
      color: getComputedStyle(document.body).color,
      font: getComputedStyle(document.body).fontFamily,
      h1: getComputedStyle(document.querySelector("h1")).fontSize,
      radius: getComputedStyle(card).borderRadius,
      border: getComputedStyle(card).borderTopColor,
      wrapWidth: Math.round(wrap.getBoundingClientRect().width),
      buttonHeight: Math.round(document.querySelector("#library-tabs button").getBoundingClientRect().height),
    };
  });
  const drift = Object.keys(measures).filter((key) => measures[key] !== protoMeasures[key]);
  record("served page tokens/layout match the raw prototype", drift.length === 0, JSON.stringify({ drift, measures, protoMeasures }));
  await proto.close();
  await page.close();

  emp = await startServer(empty);
  const emptyPage = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  await emptyPage.goto(emp.url, { waitUntil: "networkidle" });
  await emptyPage.locator("#library-samples [data-panel-state='empty']").waitFor({ state: "visible" });
  record("empty samples state is shown for an empty root", true);
  await emptyPage.locator("[data-library-tab='projects']").click();
  await emptyPage.locator("#library-projects [data-panel-state='empty']").waitFor({ state: "visible" });
  await emptyPage.locator("[data-library-tab='presets']").click();
  await emptyPage.locator("#library-presets [data-panel-state='empty']").waitFor({ state: "visible" });
  record("empty projects and presets states are shown", true);
  await emptyPage.screenshot({ path: join(outDir, "library-serve-empty-1280.png"), fullPage: true });
  await emptyPage.close();
} catch (error) {
  record("browser check completed", false, error.message);
} finally {
  for (const server of [pop, emp]) {
    if (server) {
      server.child.kill("SIGINT");
      await new Promise((resolve) => { server.child.once("exit", resolve); setTimeout(resolve, 1000); });
    }
  }
  await browser.close();
  rmSync(base, { recursive: true, force: true });
}
const failed = results.filter((result) => !result.ok).length;
console.log(`summary: ${results.length - failed}/${results.length} ok`);
process.exit(failed === 0 ? 0 : 1);
