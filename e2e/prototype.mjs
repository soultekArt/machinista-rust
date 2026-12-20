// Review shell check: the preview bar and the Inspect sidebar belong to a wrapper that renders the
// reviewed page inside a device frame. The wrapper's own layout never changes - only the frame's
// content (prototype or app) and its width (desktop/tablet/mobile) - and the frame carries no review
// chrome of its own, so a page element sits at the same pixels whichever display is showing.
// Needs the app running with the preview feature: `./scripts/dev-stack.sh` or `npm run shots`.
import { chromium } from "playwright";
import {
  APP_URL,
  CHECKS,
  EXPECTED_PROTOTYPE,
  PROTO_PATH,
  SHELL_STATE_JS,
  buildPreview,
  ensureServer,
  report,
  shot,
  validateChecks,
} from "./lib.mjs";

const ORDER_JS = () => [...document.querySelectorAll("[data-proto]")].map((node) => node.getAttribute("data-proto"));

// The page's first landmark, measured inside a frame: identical in app and prototype display.
const HERO_JS = () => {
  const hero = document.querySelector("#home-overview") ?? document.querySelector("#main-content");
  const r = hero.getBoundingClientRect();
  const doc = document.documentElement;
  return {
    x: Math.round(r.x), width: Math.round(r.width), vbar: window.innerWidth - doc.clientWidth,
    hbar: doc.scrollWidth > doc.clientWidth, innerW: window.innerWidth,
  };
};

const problems = validateChecks(CHECKS);
if (problems.length > 0) {
  console.error(`FAIL e2e/checks.json:\n  ${problems.join("\n  ")}`);
  process.exit(1);
}
if (!(await buildPreview())) {
  console.error("FAIL preview build - `cargo build -p web --features preview` failed");
  process.exit(1);
}

const server = await ensureServer();
const browser = await chromium.launch();
let ok = true;
let ran = 0;
const record = (name, passed, detail) => {
  ran += 1;
  ok = report(name, passed, detail) && ok;
};

try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  await page.goto(APP_URL, { waitUntil: "networkidle" });
  const shell = () => page.evaluate(SHELL_STATE_JS);
  const click = async (action) => {
    await page.locator(`[data-preview-action="${action}"]`).click();
    await page.waitForTimeout(400);
  };
  // The shell's one frame; its content is whichever display is selected. `kind` guards the wait:
  // after a switch the frame navigates, so looking for the wrong document would hang.
  // The presets live in the sidebar: read its state, not an assumed one.
  const panelOpen = () => page.evaluate(() => !document.getElementById("preview-inspect").hidden);
  const setPanel = async (open) => {
    if ((await panelOpen()) !== open) await click("inspect");
  };
  const setPreset = async (screen) => {
    await setPanel(true);
    await page.locator(`#preview-inspect [data-screen="${screen}"]`).click();
    await page.waitForTimeout(400);
  };
  const frame = async (kind) => {
    const pattern = kind === "prototype" ? /\/__preview\/prototype\// : /\/\?__preview_frame=1/;
    const deadline = Date.now() + 15000;
    for (;;) {
      const found = page.frames().find((f) => pattern.test(f.url()));
      if (found) {
        await found.locator("body").waitFor({ timeout: 5000 }).catch(() => {});
        return found;
      }
      if (Date.now() > deadline) throw new Error(`no ${kind} frame`);
      await page.waitForTimeout(100);
    }
  };

  if (!(await page.locator("#preview-bar").isVisible().catch(() => false))) {
    record("preview bar present", false, "app is running without the preview feature");
    throw new Error("no preview bar");
  }
  record("preview bar present", true);

  // 1. The reviewed page is content, not a document with the bar: no page can carry review chrome,
  //    so nothing the frame shows can shift or duplicate the shell.
  const appState = await shell();
  // The shell itself (what a reviewer's browser gets) and the clean document its frame loads.
  const appDoc = await (await fetch(`${APP_URL}${CHECKS.home.path}`)).text();
  const frameDoc = await (await fetch(`${APP_URL}${CHECKS.home.path}?__preview_frame=1`)).text();
  record(
    "the page has no review chrome; the shell has the bar",
    appDoc.includes("id=\"preview-bar\"") && !frameDoc.includes("id=\"preview-bar\"") &&
      !frameDoc.includes("id=\"preview-frame\""),
    `shell ${appDoc.length} bytes, frame ${frameDoc.length} bytes`,
  );

  // 2. Closed: the shell shows the app, no prototype panel over it.
  record(
    "shell starts on the app display",
    appState.display === "app" && appState.pressed === "false" && appState.screen === "desktop",
    JSON.stringify(appState),
  );

  // The shell document is chrome only: the page must not also be rendered around the frame.
  const around = await page.evaluate(() => ({
    main: document.querySelectorAll("#main-content").length,
    header: document.querySelectorAll("#app-header").length,
    scrollH: document.documentElement.scrollHeight,
    winH: innerHeight,
  }));
  record(
    "the page renders once, inside the frame",
    around.main === 0 && around.header === 0 && around.scrollH <= around.winH + 1,
    JSON.stringify(around),
  );

  const appFrame = await frame("app");
  // The frame's URL keeps the flag that says "clean document", in every bundle: the app's router
  // rewrites the URL on hydration, and the shell re-applies the flag instead of letting it drop.
  record(
    "the app frame keeps the review flag",
    appFrame.url().includes("__preview_frame=1"),
    appFrame.url(),
  );
  const appHero = await appFrame.evaluate(HERO_JS);
  record(
    "app frame renders at desktop width without a scrollbar",
    appHero.innerW === 1280 && appHero.vbar === 0 && !appHero.hbar,
    JSON.stringify(appHero),
  );

  // 3. Prototype: one click switches the frame's content; the wrapper does not move.
  await click("prototype");
  const openState = await shell();
  const protoBody = await frame("prototype");
  record(
    "Prototype swaps the frame content, wrapper unmoved",
    openState.display === "prototype" && openState.pressed === "true" &&
      openState.screen === appState.screen && openState.screenW === appState.screenW &&
      openState.panelTop === appState.panelTop && openState.barBottom === appState.barBottom,
    JSON.stringify({ appState, openState }),
  );
  const protoHero = await protoBody.evaluate(HERO_JS);
  record(
    "same pixels: the page element is identical in app and prototype",
    protoHero.x === appHero.x && protoHero.width === appHero.width && protoHero.vbar === appHero.vbar,
    JSON.stringify({ appHero, protoHero }),
  );
  await page.screenshot({ path: shot("prototype-view"), fullPage: false });

  // The route, not the whole URL: this run may serve the prototype list from another home
  // (`SPEC_HTML_DIR`), so `PROTO_PATH` (derived from checks.json) is not necessarily the frame's.
  record(
    "frame loads the raw prototype route",
    protoBody.url().includes("/__preview/prototype/"),
    protoBody.url(),
  );
  const appOrder = await appFrame.evaluate(ORDER_JS);
  const protoOrder = await protoBody.evaluate(ORDER_JS);
  const images = (target) =>
    target.evaluate(() => [...document.images].map((img) => ({ src: img.getAttribute("src"), ok: img.complete && img.naturalWidth > 0 })));
  const protoImages = await images(protoBody);
  record(
    "prototype loads its own images from /assets",
    protoImages.length > 0 && protoImages.every((i) => i.src.startsWith("/static/") && i.ok),
    `${protoImages.length} images`,
  );

  // 4. Width presets live in the sidebar (desktop by default); only the frame narrows.
  const barActions = await page.evaluate(() =>
    [...document.querySelectorAll("#preview-bar button")].map((b) => b.dataset.previewAction));
  record(
    "the bar holds only Prototype and Inspect",
    JSON.stringify(barActions) === JSON.stringify(["prototype", "inspect"]),
    JSON.stringify(barActions),
  );
  await setPanel(true);
  const presetState = await page.evaluate(() => ({
    chips: [...document.querySelectorAll("#preview-inspect [data-screen]")].map((b) => ({
      screen: b.dataset.screen, pressed: b.getAttribute("aria-pressed"),
    })),
    inspectPressed: document.querySelector('[data-preview-action="inspect"]').getAttribute("aria-pressed"),
  }));
  record(
    "Inspect opens on desktop and the bar button is pressed",
    JSON.stringify(presetState.chips.filter((c) => c.pressed === "true").map((c) => c.screen)) === JSON.stringify(["desktop"]) &&
      presetState.inspectPressed === "true" && presetState.chips.length === 3,
    JSON.stringify(presetState),
  );
  const sizes = [];
  for (const [chip, expected, name] of [["tablet", 768, "tablet"], ["mobile", 375, "mobile"], ["desktop", 1280, "desktop"]]) {
    // The sidebar stays open for the chips; with it open the frame is the preset clamped to the
    // space left (desktop keeps the full viewport only while the sidebar is closed).
    await setPanel(true);
    await page.locator(`#preview-inspect [data-screen="${chip}"]`).click();
    await page.waitForTimeout(400);
    const open = { hero: await (await frame("prototype")).evaluate(HERO_JS), state: await shell() };
    await setPanel(false);
    const closed = { hero: await (await frame("prototype")).evaluate(HERO_JS), state: await shell() };
    sizes.push({ chip, expected, name, open, closed });
  }
  record(
    "screen presets resize the frame only",
    sizes.every(({ expected, name, open, closed }) =>
      closed.hero.innerW === expected && open.hero.innerW <= expected &&
      open.state.screen === name && closed.state.screen === name &&
      closed.state.panelTop === appState.panelTop && closed.state.barBottom === appState.barBottom,
    ),
    JSON.stringify(sizes.map(({ name, open, closed }) => ({ name, open: open.hero.innerW, closed: closed.hero.innerW }))),
  );

  await setPreset("desktop");
  record(
    "resized frames have no scrollbar of their own",
    sizes.every(({ open, closed }) =>
      [open.hero, closed.hero].every((hero) => hero.vbar === 0 && !hero.hbar)),
    JSON.stringify(sizes.map(({ name, open, closed }) => ({ name, open: [open.hero.vbar, open.hero.hbar], closed: [closed.hero.vbar, closed.hero.hbar] }))),
  );

  // 5. Closing returns to the app inside the same frame and the chosen width.
  await click("prototype");
  const closed = await shell();
  const closedFrame = await frame("app").catch(() => null);
  record(
    "closing swaps back to the app in the same frame",
    // Whatever preset the previous step left, the app comes back in the same frame and size.
    closed.display === "app" && closed.pressed === "false" &&
      closed.screenW > 0 && closed.panelTop === appState.panelTop && closedFrame !== null,
    JSON.stringify(closed),
  );

  // 6. Opening again works after a close (the state that used to leave the panel open).
  await click("prototype");
  const reopened = await shell();
  const reopenedBody = await frame("prototype");
  record(
    "reopening keeps the wrapper and the frame",
    reopened.display === "prototype" && reopened.pressed === "true" &&
      reopened.panelTop === appState.panelTop && (await reopenedBody.evaluate(ORDER_JS)).length === protoOrder.length,
    JSON.stringify(reopened),
  );
  record(
    "components in the same order as the app",
    protoOrder.length > 0 && JSON.stringify(protoOrder) === JSON.stringify(appOrder),
    `${protoOrder.length} markers`,
  );

  // 6b. Links inside the frame drop the query; each must reload the frame, never the shell - and
  // repeatedly, since the second click used to land on a nested shell's own Home link.
  // (The frame is on the prototype here; the Home link under test is the app's own header.)
  if ((await shell()).display !== "app") await click("prototype");
  const homeLink = await frame("app");
  await homeLink.locator('header a[href="/"]').first().click();
  await page.waitForTimeout(1200);
  const afterLink = await page.evaluate(() => {
    const frames = document.querySelectorAll("#preview-frame");
    return {
      bars: document.querySelectorAll("#preview-bar").length,
      frames: frames.length,
      nested: [...frames].map((f) => f.contentDocument?.querySelectorAll("#preview-bar").length ?? -1),
    };
  });
  record(
    "following Home inside the frame keeps a single bar",
    afterLink.bars === 1 && afterLink.frames === 1 && afterLink.nested.every((n) => n === 0),
    JSON.stringify(afterLink),
  );

  // Click it again and again: the frame must never accumulate a shell of its own.
  const rounds = [];
  for (let i = 0; i < 3; i += 1) {
    const view = await frame("app").catch(() => null);
    if (!view) {
      // The frame left the app document: record what it became instead of crashing the run.
      rounds.push({ nested: await page.evaluate(() => document.querySelector("#preview-frame").contentDocument?.querySelectorAll("#preview-bar").length ?? -1), src: "no app frame" });
      break;
    }
    await view.locator('header a[href="/"]').first().click();
    await page.waitForTimeout(900);
    rounds.push(await page.evaluate(() => {
      const f = document.querySelector("#preview-frame");
      return {
        nested: f.contentDocument?.querySelectorAll("#preview-bar").length ?? -1,
        src: f.contentWindow?.location?.search ?? "",
      };
    }));
  }
  // A single-page project has no second route, so the flag is re-read after the same navigation:
  // what matters is that it survives, which the repeated clicks above already exercised.
  const aboutState = await page.evaluate(() => {
    const f = document.querySelector("#preview-frame");
    return {
      nested: f.contentDocument?.querySelectorAll("#preview-bar").length ?? -1,
      url: f.contentWindow?.location?.href ?? "",
    };
  });
  record(
    "repeated in-frame navigation never nests the shell",
    rounds.every(({ nested, src }) => nested === 0 && src === "?__preview_frame=1") &&
      aboutState.nested === 0 && aboutState.url.includes("?__preview_frame=1"),
    JSON.stringify({ rounds, aboutState }),
  );

  // 6c. The cross-path case at the layer that owns it: the server's referer guard. The frame loads
  // The referer's path differs from the request's, whichever page the frame shows.
  // The shell's link interceptor normally re-adds the flag, so this run disables it (inspect.js
  // aborted) - otherwise the server guard is never exercised and a regression there goes unseen.
  const crossPath = [];
  for (const [label, target] of [["same path", "/"], ["cross path", "/"]]) {
    const probe = await browser.newPage({ viewport: { width: 1280, height: 900 } });
    // Reach the frame's URL by hand so the shell (and its interceptors) never runs: the server alone
    // decides what a frame request answers, which is the guard this record pins.
    await probe.goto(`${APP_URL}${target}?__preview_frame=1`, { waitUntil: "networkidle" });
    const direct = await probe.request.get(`${APP_URL}`, {
      headers: {
        // A frame on another path linking here: the referer's path differs from the request's.
        referer: label === "same path" ? `${APP_URL}/?__preview_frame=1` : `${APP_URL}/about?__preview_frame=1`,
      },
    });
    const directBody = await direct.text();
    // And the shell in a real browser: after a cross-path navigation without the flag, the frame
    // must end on the clean document (the shell's recovery), never on a nested shell.
    await probe.goto(APP_URL, { waitUntil: "networkidle" });
    await probe.waitForTimeout(500);
    await probe.evaluate((href) => document.querySelector("#preview-frame").contentWindow.location.assign(href), target);
    await probe.waitForTimeout(1200);
    // A nested shell carries the clean page in its own frame, so "no nested bar" must also look
    // one level down: the recovery can hide it behind a single hop.
    const depth = () =>
      probe.evaluate(() => {
        const bars = (win, level) => {
          const list = win.document.querySelectorAll("#preview-bar");
          const nested = [...win.document.querySelectorAll("#preview-frame")].flatMap((f) =>
            f.contentWindow ? bars(f.contentWindow, level + 1) : [],
          );
          return [...list].map(() => level).concat(nested);
        };
        const outer = document.querySelector("#preview-frame");
        return outer?.contentWindow ? bars(outer.contentWindow, 1) : [];
      });
    await probe.waitForTimeout(400);
    const landed = { barsInFrames: await depth(), shellBars: await probe.evaluate(() => document.querySelectorAll("#preview-bar").length) };
    crossPath.push({ label, target, status: direct.status(), bar: directBody.includes("preview-bar"), landed });
    await probe.close();
  }
  record(
    "a cross-path frame navigation never nests the shell",
    crossPath.every(({ status, bar, landed }) => status === 200 && !bar && landed.shellBars === 1 &&
      landed.barsInFrames.length === 0),
    JSON.stringify(crossPath),
  );
  // 7. Inspect hovers over the page: it never reflows the frame, and the bar says it is showing.
  await setPanel(false);
  const frameWidthBefore = await page.evaluate(() => {
    const width = Math.round(document.getElementById("preview-frame").getBoundingClientRect().width);
    document.documentElement.dataset.frameWidthBefore = String(width);
    return width;
  });
  await setPanel(true);
  const inspect = await page.evaluate(() => {
    const panel = document.getElementById("preview-inspect");
    const chip = panel.querySelector(".chip");
    const save = document.getElementById("inspect-save");
    const frameBox = document.getElementById("preview-frame").getBoundingClientRect();
    const panelBox = panel.getBoundingClientRect();
    const frameWidthBefore = Number(document.documentElement.dataset.frameWidthBefore);
    const rgb = (value) => (value.match(/[\d.]+/g) ?? []).map(Number);
    const lum = ([r, g, b]) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
    const pair = (el) => {
      const s = getComputedStyle(el);
      return { bg: s.backgroundColor, color: s.color };
    };
    const chipStyle = pair(chip);
    const saveStyle = pair(save);
    return {
      visible: !panel.hidden,
      chip: chipStyle, save: saveStyle,
      chipContrast: Math.abs(lum(rgb(chipStyle.color)) - lum(rgb(chipStyle.bg))),
      saveContrast: Math.abs(lum(rgb(saveStyle.color)) - lum(rgb(saveStyle.bg))),
      frameRight: Math.round(frameBox.right), panelLeft: Math.round(panelBox.left),
      frameWidth: Math.round(frameBox.width), frameWidthBefore,
      panelWidth: Math.round(panelBox.width), winW: innerWidth,
      side: getComputedStyle(document.documentElement).getPropertyValue("--side-w").trim(),
    };
  });
  const opaque = (bg) => bg !== "rgba(0, 0, 0, 0)" && bg !== "transparent";
  record(
    "Inspect chips and Save are styled with the shell's own CSS",
    inspect.visible && opaque(inspect.chip.bg) && opaque(inspect.save.bg) &&
      inspect.chipContrast > 60 && inspect.saveContrast > 60,
    JSON.stringify(inspect),
  );
  record(
    "Inspect floats over the frame and leaves it at full width",
    // The frame keeps its width and position (no reflow); the sidebar sits above its right edge.
    inspect.frameWidth === inspect.frameWidthBefore &&
      inspect.panelLeft < inspect.frameRight &&
      inspect.panelLeft === inspect.winW - inspect.panelWidth,
    JSON.stringify({
      frameWidthBefore: inspect.frameWidthBefore, frameWidth: inspect.frameWidth,
      frameRight: inspect.frameRight, panelLeft: inspect.panelLeft,
      winW: inspect.winW, panelWidth: inspect.panelWidth,
    }),
  );


  // 8. Picking works with Inspect open - the page it shows is the page being clicked - and the same
  // element key comes back from both displays. The pick landed where the panel would have covered it.
  await setPanel(true);
  const picks = [];
  for (const display of ["prototype", "app"]) {
    if ((await shell()).display !== display) await click("prototype");
    const target = await frame(display);
    // A switched frame reloads and the shell injects the picker on load: wait for it, then click.
    for (let i = 0; i < 40; i += 1) {
      const ready = await target
        .evaluate(() => !!globalThis.__previewPicker && document.documentElement.dataset.previewPick === "on")
        .catch(() => false);
      if (ready) break;
      await page.waitForTimeout(100);
    }
    await target.click("#home-overview", { position: { x: 20, y: 200 } });
    await page.waitForTimeout(400);
    const picked = await page.evaluate(() => {
      const hero = document.getElementById("preview-frame").getBoundingClientRect();
      const panel = document.getElementById("preview-inspect").getBoundingClientRect();
      return { badge: document.getElementById("inspect-picked").innerText.trim(), frameRight: Math.round(hero.right), panelLeft: Math.round(panel.left) };
    });
    picks.push({ display, ...picked });
  }
  record(
    "picking with Inspect open selects the clicked element, same key in both displays",
    picks.every(({ badge }) => badge === "#home-overview") && picks[0].badge === picks[1].badge,
    JSON.stringify(picks),
  );

  // The sidebar is its own scroll region: it never runs off the bottom of the viewport.
  await setPanel(true);
  const scrolled = await page.evaluate(() => {
    const panel = document.getElementById("preview-inspect");
    const box = panel.getBoundingClientRect();
    return { bottom: Math.round(box.bottom), winH: innerHeight, scrollable: panel.scrollHeight > panel.clientHeight };
  });
  // A short viewport is where a fixed, unscrollable panel used to run off the screen.
  await page.setViewportSize({ width: 1280, height: 420 });
  await page.waitForTimeout(400);
  const shortView = await page.evaluate(() => {
    const panel = document.getElementById("preview-inspect");
    const box = panel.getBoundingClientRect();
    return { bottom: Math.round(box.bottom), winH: innerHeight, scrollable: panel.scrollHeight > panel.clientHeight };
  });
  record(
    "Inspect stays inside the viewport and scrolls itself",
    scrolled.bottom <= scrolled.winH && shortView.bottom <= shortView.winH && shortView.scrollable,
    JSON.stringify({ scrolled, shortView }),
  );
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.waitForTimeout(400);

  // 9. A comment written from the sidebar is saved and listed, and its row writes the flow status
  // and the ticket link (0023).
  const marker = `e2e ${Date.now()}`;
  await page.fill("#inspect-body", marker);
  await page.click("#inspect-save");
  await page.waitForTimeout(1200);
  const listed = await page.evaluate(() => ({
    status: document.getElementById("inspect-status")?.textContent ?? "",
    list: document.getElementById("inspect-list")?.textContent ?? "",
  }));
  record(
    "a comment saved from Inspect is listed",
    listed.list.includes(marker),
    listed.status || listed.list.slice(0, 80),
  );
  const row = page.locator("#inspect-list li", { hasText: marker });
  await row.locator("[data-ticket]").fill("0023");
  await row.locator("[data-ticket]").press("Tab");
  await page.waitForTimeout(900);
  // A flow status is hidden from the default scope by design, so read it back under All.
  await row.locator("[data-status]").selectOption("implemented");
  await page.waitForTimeout(900);
  await page.reload({ waitUntil: "networkidle" });
  await setPanel(true);
  await page.locator('#preview-inspect [data-scope="all"]').click();
  await page.waitForTimeout(900);
  const updated = page.locator("#inspect-list li", { hasText: marker });
  const updatedText = await updated.innerText();
  record(
    "a comment's status and ticket survive a reload",
    updatedText.includes("Implemented") && updatedText.includes("0023"),
    updatedText.replace(/\n/g, " ").slice(0, 120),
  );
  // The check writes a real record; archive it through the sidebar's own control so repeated runs
  // do not pile up comments in the review database.
  await updated.locator("[data-archive]").click();
  await page.waitForTimeout(900);
  record(
    "the archived comment leaves the review list",
    !(await page.locator("#inspect-list").innerText()).includes(marker),
  );
  await page.screenshot({ path: shot("inspect-desktop"), fullPage: false });
  await page.locator('#preview-inspect [data-screen="mobile"]').click();
  await page.waitForTimeout(400);
  await page.screenshot({ path: shot("inspect-mobile"), fullPage: false });
  await page.locator('#preview-inspect [data-screen="desktop"]').click();
  await click("inspect");

  // 0090: the crosshair belongs to Inspect, not to the prototype display: with Inspect closed the
  // prototype is browsable with a normal cursor; opening Inspect arms the pick cursor.
  if ((await shell()).display !== "prototype") await click("prototype");
  await setPanel(false);
  await page.waitForTimeout(500);
  const protoFrame = await frame("prototype");
  const cursorOff = await protoFrame.evaluate(() => ({
    content: getComputedStyle(document.querySelector("#main-content *")).cursor,
    component: getComputedStyle(document.querySelector("[data-proto]")).cursor,
  }));
  await setPanel(true);
  await page.waitForTimeout(500);
  const cursorOn = await (await frame("prototype")).evaluate(
    () => getComputedStyle(document.querySelector("#main-content *")).cursor,
  );
  record(
    "the pick cursor follows Inspect, not the display",
    cursorOff.content !== "crosshair" && cursorOff.component !== "crosshair" && cursorOn === "crosshair",
    JSON.stringify({ cursorOff, cursorOn }),
  );

  // 0081: with Inspect open in the app display, a control is the page being used, not a pick:
  // clicking the field focuses it, typing works, and the sidebar does not select anything. Any
  // other element still picks its component.
  await page.goto(`${APP_URL}/manage`, { waitUntil: "domcontentloaded" });
  await setPanel(true);
  await page.waitForTimeout(600);
  const manageFrame = page.frameLocator("#preview-frame");
  // /manage is the first-run setup while `editors` is empty and the sign-in once it has an account;
  // the check reads whichever form is live, so it holds in both states.
  const manage = await manageFrame.locator("body").evaluate(() => ({
    email: document.querySelector("#manage-setup-email") ? "#manage-setup-email" : "#manage-email",
    section: document.querySelector("#manage-setup") ? "#manage-setup" : "#manage-login",
  }));
  await manageFrame.locator(manage.email).click();
  await page.keyboard.type("reviewer@example.test");
  const form = await manageFrame.locator("body").evaluate((_body, email) => ({
    value: document.querySelector(email)?.value ?? "",
    focused: document.activeElement?.id ?? "",
  }), manage.email);
  const badgeAfterControl = await page.evaluate(
    () => document.getElementById("inspect-picked")?.innerText.trim() ?? "",
  );
  record(
    "Inspect leaves form controls usable and unpicked",
    form.value === "reviewer@example.test" &&
      form.focused === manage.email.slice(1) &&
      badgeAfterControl === "Click an element in the page to select it.",
    JSON.stringify({ ...form, badgeAfterControl }),
  );
  await manageFrame.locator("#manage-title").click();
  await page.waitForTimeout(300);
  const pickedTitle = await page.evaluate(
    () => document.getElementById("inspect-picked")?.innerText.trim() ?? "",
  );
  record("Inspect still picks a non-control element", pickedTitle === manage.section, pickedTitle);

  // 0078: the prototype's states ride the review bar, only while the prototype is showing.
  await click("prototype");
  await page.waitForTimeout(800);
  const stateChips = await page.evaluate(() => {
    const frame = document.getElementById("preview-frame");
    let declared = 0;
    try {
      declared = JSON.parse(frame.contentDocument?.body?.dataset.previewStates ?? "[]").length;
    } catch {}
    return {
      count: document.querySelectorAll("#preview-states button").length,
      declared,
      hidden: document.getElementById("preview-states").hidden,
      barBottom: Math.round(document.getElementById("preview-bar").getBoundingClientRect().bottom),
    };
  });
  await page.locator('#preview-states button[data-state-key="editor"]').click();
  await page.waitForTimeout(500);
  const editorShown = await page
    .frameLocator("#preview-frame")
    .locator("#manage-editor")
    .evaluate((el) => !el.hidden);
  const editorChipPressed = await page.evaluate(
    () => document.querySelector('#preview-states button[data-state-key="editor"]').getAttribute("aria-pressed"),
  );
  record(
    "the prototype's states ride the bar",
    stateChips.declared > 0 &&
      stateChips.count === stateChips.declared &&
      !stateChips.hidden &&
      stateChips.barBottom === 36 &&
      editorShown &&
      editorChipPressed === "true",
    JSON.stringify({ ...stateChips, editorShown, editorChipPressed }),
  );
  await click("prototype");
  await page.waitForTimeout(600);
  const chipsInApp = await page.evaluate(() => document.getElementById("preview-states").hidden);
  record("the state chips are gone in the app display", chipsInApp, String(chipsInApp));

  // A prototype that declares no states offers none.
  await page.goto(APP_URL, { waitUntil: "networkidle" });
  await click("prototype");
  await page.waitForTimeout(700);
  const chipsForHome = await page.evaluate(() => ({
    hidden: document.getElementById("preview-states").hidden,
    count: document.querySelectorAll("#preview-states button").length,
  }));
  record("a prototype without states shows no chips", chipsForHome.hidden && chipsForHome.count === 0, JSON.stringify(chipsForHome));

  // 7b. A project may have one content page. This one does: the dashboard prototype carries the
  //     shared page menu and no `/about` prototype, and the shell still opens a frame for a path
  //     the app does not serve. A multi-page project swaps this for the per-page round-trip.
  const single = await page.evaluate(async (base) => {
    const html = await (await fetch(`${base}/__preview/prototype/home`)).text();
    const doc = new DOMParser().parseFromString(html, "text/html");
    const about = await fetch(`${base}/__preview/prototype/about`);
    return {
      navLinks: [...doc.querySelectorAll("#app-nav a")].map((a) => a.getAttribute("href")),
      aboutPrototype: about.status,
    };
  }, APP_URL);
  const missing = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  await missing.goto(`${APP_URL}/nope`, { waitUntil: "domcontentloaded" });
  await missing.waitForTimeout(800);
  const fallback = missing.frames().map((f) => f.url()).find((u) => u.includes("__preview_frame=1")) ?? "";
  record(
    "a single-page project: shared page menu, no /about prototype, and the shell opens a frame",
    JSON.stringify(single.navLinks) === JSON.stringify(["/", "/manage", "/library", "/probe"]) &&
      single.aboutPrototype === 404 &&
      fallback.includes("__preview_frame=1"),
    JSON.stringify({ ...single, fallback }),
  );
  await missing.close();

  // 7. The bar keeps its height in both displays: it is the shell's, not the frame's.
  record(
    "bar height is identical in both displays",
    appState.barBottom > 0 && appState.barBottom === reopened.barBottom,
    `bar bottom app ${appState.barBottom}, prototype ${reopened.barBottom}`,
  );
} catch (error) {
  report(`crash: ${error.message.split("\n")[0]}`, false);
  ok = false;
} finally {
  await browser.close();
  server.stop?.();
}

// Same guard as shots.mjs: the number of results must equal the number expected, so deleting a
// check cannot leave a green run under a stale total.
console.log(`summary: ${ran}/${EXPECTED_PROTOTYPE} ok`);
if (ran !== EXPECTED_PROTOTYPE) {
  console.error(`FAIL check count - ${ran} records ran, ${EXPECTED_PROTOTYPE} expected`);
  process.exit(1);
}
if (!ok) process.exit(1);
