// Live proof for tickets 0034, 0048, 0049 and 0053, run by hand against the running stack
// (npm run card-video): the card turns once and fades, the back expands into the video, the title
// stays put, the frame has no title and one edge, closing never turns the card back, focus moves in
// and comes back, and nothing third-party loads before the click.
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

const state = () => page.getAttribute("#home-hero", "data-state");
const box = async (selector) =>
  page
    .locator(selector)
    .boundingBox()
    .catch(() => null);
const round = (value) => Math.round(value);

// 0049/0053/0054: sample the card's visible Y angle and the frame's transform at 60fps for a full
// open or close. `dt` is the frame interval, `iframes` the embed count in the frame.
const sampleCard = (ms) =>
  page.evaluate(
    (duration) =>
      new Promise((resolve) => {
        const hero = document.querySelector("#home-hero");
        const frames = [];
        const start = performance.now();
        let last = start;
        const tick = () => {
          const now = performance.now();
          const card = document.querySelector("#tarot-card");
          const inner = document.querySelector("#tarot-card .card-inner");
          const frame = document.querySelector("#card-video");
          const visible = card ? getComputedStyle(card).display !== "none" : false;
          let deg = null;
          if (visible && inner) {
            const t = getComputedStyle(inner).transform;
            if (t && t !== "none") {
              const m = new DOMMatrixReadOnly(t);
              deg = Math.round((Math.atan2(m.m13, m.m11) * 180) / Math.PI);
            } else deg = 0;
          }
          const expander = document.querySelector("#card-expander");
          frames.push({
            t: Math.round(now - start),
            dt: Math.round(now - last),
            state: hero.dataset.state,
            deg,
            opacity: card ? Number(getComputedStyle(card).opacity) : null,
            border: inner ? getComputedStyle(inner).borderTopColor : null,
            cardW: card ? Math.round(card.getBoundingClientRect().width) : 0,
            expW: expander ? Math.round(expander.getBoundingClientRect().width) : null,
            frameTransform: frame ? getComputedStyle(frame).transform : null,
            iframes: frame ? frame.querySelectorAll("iframe").length : 0,
          });
          last = now;
          if (now - start < duration) requestAnimationFrame(tick);
          else resolve(frames);
        };
        requestAnimationFrame(tick);
      }),
    ms,
  );

// Nothing third-party is requested before the first activation; after it, only once the back lands.
const external = [];
page.on("request", (request) => {
  if (/youtube(-nocookie)?\.com\/(embed|iframe_api)/.test(request.url()))
    external.push({ url: request.url(), at: Date.now() });
});
await page.goto(app, { waitUntil: "networkidle" });
// The hero shader compiles and draws its still once on mount; that load cost is not the card's.
await page
  .waitForFunction(() => document.querySelector("canvas[data-shader]")?.dataset.shaderReady === "1", null, { timeout: 15000 })
  .catch(() => {});
await page.waitForTimeout(400);
record(
  "no YouTube request before the click",
  external.length === 0,
  external.map((e) => e.url).join(", "),
);
record(
  "the card rests on the prototype's markup",
  (await state()) === "rest" &&
    (await page.locator("#tarot-card").count()) === 1 &&
    (await page.locator("#card-video").count()) === 0,
  `state ${await state()}`,
);

const titleBefore = await box("#hero-title");
const wordmark = await box("#app-header img");

// Open from the keyboard: focus, Enter, and the four states walk in order.
await page.focus("#tarot-card");
const openFrames = sampleCard(1600);
const activatedAt = Date.now();
await page.keyboard.press("Enter");
const flipped = await state();
record("activating the card starts the flip", flipped === "flipped", `state ${flipped}`);
await page.waitForFunction(() => {
  const frame = document.getElementById("card-video");
  return !!frame && getComputedStyle(frame).display !== "none";
}, null, { timeout: 4000 });
// Wait for the open state and for every animation it starts (0079: the expansion has landed).
await page.waitForFunction(() => document.querySelector("#home-hero").dataset.state === "open", null, { timeout: 4000 });
await page.evaluate(() => Promise.all(document.querySelector("#card-video").getAnimations().map((a) => a.finished)));
const openSamples = await openFrames;
const openAngles = openSamples.filter((f) => f.deg !== null).map((f) => Math.abs(f.deg));
const monotonic = openAngles.every((a, i) => i === 0 || a >= openAngles[i - 1] - 0.5);
record(
  "the card turns exactly once and never back",
  monotonic && Math.max(...openAngles) >= 179,
  `max ${Math.max(...openAngles)}`,
);

// 0054: only the back moves. The frame is never scaled, and the embed is created only after the
// expansion has landed — never during the motion.
const moving = openSamples.filter((f) => f.state !== "rest");
record(
  "the frame is never scaled",
  moving.length > 0 && moving.every((f) => f.frameTransform === "none" || f.frameTransform === null),
  [...new Set(moving.map((f) => f.frameTransform))].join(" | "),
);
const firstOpen = openSamples.find((f) => f.state === "open");
const openedAt = firstOpen?.t ?? 0;
const beforeOpen = openSamples.filter((f) => f.state !== "open");
const afterOpen = openSamples.filter((f) => f.state === "open");
record(
  "the embed is absent before the frame opens",
  beforeOpen.length > 0 && beforeOpen.every((f) => f.iframes === 0),
  `${beforeOpen.filter((f) => f.iframes > 0).length}/${beforeOpen.length} frames had an iframe`,
);
record(
  "the embed mounts when the frame opens",
  afterOpen.some((f) => f.iframes === 1),
  `${afterOpen.filter((f) => f.iframes === 1).length}/${afterOpen.length} frames`,
);
// 0119/0120: the card darkens and fades, and only then does the frame expand.
const fadedSamples = openSamples.filter((f) => f.state === "faded");
const lastFaded = fadedSamples[fadedSamples.length - 1];
record(
  "the card fades out before the frame expands",
  fadedSamples.length > 0 && (lastFaded?.opacity ?? 1) < 0.3,
  `last faded opacity ${lastFaded?.opacity}`,
);
record(
  "no expander shows while the card is visible",
  openSamples
    .filter((f) => f.state !== "open" && f.expW !== null)
    .every((f) => f.expW < 60),
  [...new Set(openSamples.filter((f) => f.state !== "open").map((f) => f.expW))].join(" | "),
);
record(
  "the frame expands after the fade, by about 500ms",
  openedAt >= 450 && openedAt <= 700,
  `${openedAt}ms`,
);
const deltas = moving
  // The back's own motion is the turn plus the expansion; the YouTube embed mounts after it and
  // its load is not the card's frame pacing (0119/0120).
  .filter((f) => f.state !== "open" || f.t <= openedAt + 280)
  .map((f) => f.dt)
  .sort((a, b) => a - b);
const p95 = deltas[Math.min(deltas.length - 1, Math.floor(deltas.length * 0.95))] ?? 0;
record("the back moves at 60fps (p95 <= 34ms)", p95 <= 34, `p95 ${p95}ms over ${deltas.length} frames`);
const firstExternal = external[0]?.at ?? null;
record(
  "the embed is requested only once the frame opens",
  firstExternal !== null && firstExternal - activatedAt >= 250,
  firstExternal === null ? "no request" : `${firstExternal - activatedAt}ms after activation`,
);
record("the frame replaces the card", (await page.locator("#tarot-card").count()) === 0);
record("the opened frame plays the embed", (await page.locator("#card-video iframe").count()) === 1, await page.getAttribute("#card-video iframe", "src"));
await page
  .waitForFunction(() => document.activeElement?.id === "card-video-close", null, { timeout: 2000 })
  .catch(() => {});
record(
  "focus moves into the frame once the expansion has landed",
  await page.evaluate(() => document.activeElement?.id === "card-video-close"),
  await page.evaluate(() => document.activeElement?.id ?? "none"),
);

const titleAfter = await box("#hero-title");
record(
  "the title does not move while the card opens",
  titleBefore && titleAfter && round(titleBefore.y) === round(titleAfter.y) && round(titleBefore.height) === round(titleAfter.height),
  `${JSON.stringify({ before: titleBefore, after: titleAfter })}`,
);

// The frame takes the header's content width: the wordmark and "Get in touch" share its edges.
const frame = await box("#card-video");
const contact = await box("#site-nav a");
const edges = [wordmark?.x, contact?.x && contact.x + contact.width];
record(
  "the frame spans the header's content width",
  frame && wordmark && contact && round(frame.x) === round(wordmark.x) && round(frame.x + frame.width) === round(edges[1]),
  JSON.stringify({ frame: frame && [round(frame.x), round(frame.x + frame.width)], header: edges }),
);

// 0051/0053: no visible title, and exactly one edge: the expander is the frame's field and border.
record(
  "the frame carries no visible title",
  (await page.locator("#card-video-title").count()) === 0 &&
    !(await page.locator("#card-video").innerText()).includes("The Dancer"),
);
record(
  "the dialog is named without a title",
  (await page.getAttribute("#card-video", "aria-label")) === "Video" &&
    (await page.getAttribute("#card-video", "aria-labelledby")) === null,
);
const edge = await page.evaluate(() => {
  const frame = document.querySelector("#card-video");
  const expander = document.querySelector("#card-expander");
  const content = frame.querySelector("div:not(#card-expander)");
  const f = frame.getBoundingClientRect();
  const e = expander.getBoundingClientRect();
  const c = content.getBoundingClientRect();
  return {
    border: getComputedStyle(frame).borderTopWidth,
    reaches:
      Math.abs(e.x - f.x) < 1 && Math.abs(e.y - f.y) < 1 && Math.abs(e.width - f.width) < 1 && Math.abs(e.height - f.height) < 1,
    inset: [c.x - e.x, c.y - e.y, e.x + e.width - (c.x + c.width), e.y + e.height - (c.y + c.height)].map(
      (v) => Math.round(v),
    ),
  };
});
record("the frame draws no border of its own", edge.border === "0px", edge.border);
record("the expander is the frame's one edge", edge.reaches);
record("the content sits 6px inside the expander", edge.inset.every((v) => Math.abs(v - 6) <= 1), JSON.stringify(edge.inset));

await page.screenshot({ path: "e2e/screenshots/card-video.png" });

// Escape closes: the frame unmounts (playback stops), the card returns face up, focus comes back.
const closeFrames = sampleCard(700);
await page.keyboard.press("Escape");
await page.waitForFunction(() => document.querySelector("#home-hero")?.dataset.state === "rest", null, { timeout: 4000 });
const closeSamples = (await closeFrames).filter((f) => f.t > 50 && f.deg !== null);
record(
  "closing never turns the card back",
  closeSamples.length > 0 && closeSamples.every((f) => f.deg === 0),
  `angles ${[...new Set(closeSamples.map((f) => f.deg))]}`,
);
record("the card returns after Escape", (await page.locator("#card-video").count()) === 0, `state ${await state()}`);
record(
  "focus returns to the card",
  await page.evaluate(() => document.activeElement?.id === "tarot-card"),
  await page.evaluate(() => document.activeElement?.id ?? "none"),
);

// The close control does the same; the click path opens it again.
await page.click("#tarot-card");
await page.waitForFunction(() => {
  const button = document.getElementById("card-video-close");
  return !!button && button.getBoundingClientRect().height > 0;
}, null, { timeout: 4000 });
await page.click("#card-video-close");
await page.waitForFunction(() => {
  const card = document.getElementById("tarot-card");
  return !!card && getComputedStyle(card).display !== "none" && card.getBoundingClientRect().height > 0;
}, null, { timeout: 4000 });
record("a click opens and Close shuts it", (await page.locator("#card-video").count()) === 0);

// Reduced motion reaches the open state without the 750ms sequence.
const reduced = await browser.newContext({ reducedMotion: "reduce", viewport: { width: 1280, height: 900 } });
const calm = await reduced.newPage();
await calm.goto(app, { waitUntil: "networkidle" });
await calm.click("#tarot-card");
const calmState = await calm.getAttribute("#home-hero", "data-state");
record("reduced motion opens instantly", calmState === "open", `state ${calmState}`);
await reduced.close();

await browser.close();
console.log(`card video: ${failures === 0 ? "ok" : `${failures} failure(s)`}`);
process.exit(failures === 0 ? 0 : 1);
