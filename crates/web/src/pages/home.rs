use dioxus::prelude::*;

/// The card's four states (ticket 0048). The prototype writes the same values to
/// `#home-hero[data-state]`; the shared stylesheet owns the motion, so app and prototype move
/// identically.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CardState {
    Rest,
    Flipped,
    Faded,
    Open,
}

/// Which way the sequence is running. The stylesheet keys the close on `data-dir` (0053).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Open,
    Close,
}

impl Direction {
    /// The value the stylesheet keys on.
    pub const fn as_str(self) -> &'static str {
        match self {
            Direction::Open => "open",
            Direction::Close => "close",
        }
    }
}

impl CardState {
    /// The value the stylesheet keys on.
    pub const fn as_str(self) -> &'static str {
        match self {
            CardState::Rest => "rest",
            CardState::Flipped => "flipped",
            CardState::Faded => "faded",
            CardState::Open => "open",
        }
    }

    /// In `open` the card is gone; while closing it is already gone from the `faded` step, when the
    /// back collapses in its place (0053).
    pub const fn card_hidden(self, direction: Direction) -> bool {
        matches!(self, CardState::Open)
            || (matches!(self, CardState::Faded) && matches!(direction, Direction::Close))
    }

    /// The frame is mounted from the first turn of an opening, so the expansion can run under the
    /// card (0079), and through the close's `faded` step so the back can collapse out of it (0053).
    pub const fn frame_mounted(self, direction: Direction) -> bool {
        match direction {
            Direction::Open => matches!(
                self,
                CardState::Flipped | CardState::Faded | CardState::Open
            ),
            Direction::Close => matches!(self, CardState::Faded),
        }
    }

    /// The embed exists only in `open`, so nothing third-party loads before the click and playback
    /// stops as soon as closing starts.
    pub const fn video_mounted(self) -> bool {
        matches!(self, CardState::Open)
    }
}

/// Opening (0119/0120): the turn starts at 0, the card is dark and fading at 300ms, and the frame
/// opens at 500ms; the expansion (280ms) starts there and the content fades in after it. Each delay
/// is milliseconds after the previous step; the prototype's script carries the same numbers.
pub const OPEN_SEQUENCE: [(u32, CardState); 3] = [
    (0, CardState::Flipped),
    (300, CardState::Faded),
    (200, CardState::Open),
];

/// Closing: the frame's content goes, the back collapses into the card, and the card appears face
/// up in one step. No `flipped` stop and no turn back (0053); focus returns to the card.
pub const CLOSE_SEQUENCE: [(u32, CardState); 2] = [(0, CardState::Faded), (200, CardState::Rest)];

/// The back's expansion (0049) starts at `open` and lasts 280ms (0119); the content fades in after
/// it and the embed is created then — never inside the motion (0054).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub const EXPAND_MS: u32 = 280;

/// Move focus to an element by id, once it is in the document.
#[cfg(target_arch = "wasm32")]
fn focus(id: &str) {
    use wasm_bindgen::JsCast;
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(id))
        .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = el.focus();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn focus(_id: &str) {}

/// The prototype reaches every state instantly when motion is reduced; so does the app.
#[cfg(target_arch = "wasm32")]
fn prefers_reduced_motion() -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|list| list.matches())
}

#[cfg(not(target_arch = "wasm32"))]
fn prefers_reduced_motion() -> bool {
    false
}

/// The embed URL for the open state.
pub fn embed_url(video_id: &str) -> String {
    format!("https://www.youtube-nocookie.com/embed/{video_id}?autoplay=1&rel=0")
}

/// Where focus belongs once a state has rendered: the frame's close control is focused by the
/// content effect once the expansion has landed (0119), and the card when it returns.
const fn focus_target(state: CardState) -> Option<&'static str> {
    match state {
        CardState::Rest => Some("tarot-card"),
        CardState::Flipped | CardState::Faded | CardState::Open => None,
    }
}

/// Walks a sequence. `generation` invalidates an older walk when the visitor clicks again mid-way,
/// so open and close never interleave.
fn advance(
    steps: &'static [(u32, CardState)],
    direction: Direction,
    mut dir: Signal<Direction>,
    mut state: Signal<CardState>,
    mut generation: Signal<u32>,
    mut focus_on: Signal<Option<&'static str>>,
) {
    let mine = *generation.peek() + 1;
    generation.set(mine);
    dir.set(direction);

    if prefers_reduced_motion() {
        let last = steps[steps.len() - 1].1;
        state.set(last);
        focus_on.set(focus_target(last));
        return;
    }

    state.set(steps[0].1);

    #[cfg(target_arch = "wasm32")]
    spawn(async move {
        for (delay, next) in steps.iter().copied().skip(1) {
            if delay > 0 {
                gloo_timers::future::TimeoutFuture::new(delay).await;
            }
            if *generation.peek() != mine {
                return;
            }
            state.set(next);
            if let Some(id) = focus_target(next) {
                focus_on.set(Some(id));
            }
        }
    });

    // The server never runs the interaction; the sequence exists for the hydrated client.
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (&mut state, &mut focus_on, &steps);
    }
}

/// The hero's ground (tickets 0110/0113): a shader canvas, a palette colour, an uploaded image, or
/// nothing. The CSS in `tailwind.css` gives it the band, the blur and the dim.
#[component]
fn HeroGround(mode: String, value: String) -> Element {
    rsx! {
        if mode == "shader" {
            canvas { "data-shader": "{value}", "aria-hidden": "true" }
        } else if mode == "color" {
            div {
                class: "hero-colour",
                style: "background-color: var(--color-brut-{value});",
            }
        } else if mode == "image" {
            img { src: "{value}", alt: "", class: "hero-image" }
        }
    }
}

/// Mirrors `#home-hero` in `SPEC/html/index.html`: the title, and the card that opens the video.
#[component]
pub fn Home() -> Element {
    let state = use_signal(|| CardState::Rest);
    let dir = use_signal(|| Direction::Open);
    let generation = use_signal(|| 0u32);
    let mut focus_on = use_signal(|| None::<&'static str>);
    let mut video_ready = use_signal(|| false);

    // 0054: the embed is mounted only once the back has landed (and at once with reduced motion),
    // so no third-party frame is painted or requested inside the opening motion.
    use_effect(move || {
        let open = state() == CardState::Open && dir() == Direction::Open;
        if !open {
            video_ready.set(false);
        } else if prefers_reduced_motion() {
            video_ready.set(true);
            focus_on.set(Some("card-video-close"));
        } else {
            #[cfg(target_arch = "wasm32")]
            {
                let mine = generation();
                spawn(async move {
                    gloo_timers::future::TimeoutFuture::new(EXPAND_MS).await;
                    if *generation.peek() == mine && *state.peek() == CardState::Open {
                        video_ready.set(true);
                        // The embed is a document of its own and takes focus when it loads; the
                        // dialog's control is focused again once it is in place (0080).
                        gloo_timers::future::TimeoutFuture::new(150).await;
                        if *generation.peek() == mine && *state.peek() == CardState::Open {
                            focus_on.set(Some("card-video-close"));
                        }
                    }
                });
            }
        }
    });

    // Focus moves only after the state that mounts the target has committed. Reading `state` makes
    // the effect re-run on every state change, not just when the target changes.
    use_effect(move || {
        let _ = state();
        if let Some(id) = focus_on() {
            focus_on.set(None);
            focus(id);
        }
    });

    let current = state();
    let direction = dir();
    let content = try_consume_context::<Signal<shared::content::Content>>()
        .map(|signal| signal())
        .unwrap_or_else(shared::site::content);
    // 0113: the hero's ground is a content field; its value is `none`, `color:<token>`,
    // `shader:<key>` or `image:<media url>`.
    let background = content.text("hero.background").to_string();
    let (background_mode, background_value) = match background.split_once(':') {
        Some((mode, value)) => (mode.to_string(), value.to_string()),
        None => (background.clone(), String::new()),
    };

    rsx! {
        section {
            id: "home-hero",
            "data-proto": "home.hero",
            "data-state": current.as_str(),
            "data-dir": direction.as_str(),
            "aria-labelledby": "hero-title",
            class: "relative isolate flex-1 flex flex-col px-4 pt-6 pb-6 gap-6",
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape && state() != CardState::Rest {
                    advance(&CLOSE_SEQUENCE, Direction::Close, dir, state, generation, focus_on);
                }
            },
            div { class: "hero-ground", "aria-hidden": "true",
                HeroGround { mode: background_mode.clone(), value: background_value.clone() }
            }
            h1 {
                id: "hero-title",
                class: "text-outline font-display text-[clamp(1.5rem,7.2vw,4rem)] leading-tight tracking-wide [word-spacing:0.3em] text-brut-text text-center max-w-full",
                {content.text("hero.title")}
            }
            div { class: "relative flex-1 min-h-0 flex items-center justify-center w-full [container-type:inline-size]",
                if !current.card_hidden(direction) {
                    button {
                        id: "tarot-card",
                        "data-proto": "home.card",
                        r#type: "button",
                        "aria-haspopup": "dialog",
                        "aria-controls": "card-video",
                        "aria-label": content.text("card.label"),
                        class: "group relative block h-[calc(100vh-15rem)] w-auto max-w-full aspect-[827/1470] rounded-card p-1 bg-[linear-gradient(to_bottom_right,#000_0%,#000_70%,var(--color-brut-gold-light)_100%)] bg-brut-canvas focus-visible:outline-4 focus-visible:outline-offset-4 focus-visible:outline-brut-primary",
                        onclick: move |_| advance(&OPEN_SEQUENCE, Direction::Open, dir, state, generation, focus_on),
                        // 0052: the hover is a static, blurred glow (opacity only); nothing animates
                        // a shadow or a filter on the card itself.
                        span {
                            class: "card-glow pointer-events-none absolute -inset-3 rounded-card bg-brut-gold-light blur-2xl",
                            "aria-hidden": "true",
                        }
                        span { class: "card-inner relative block h-full w-full rounded-card border-2 border-brut-gold bg-brut-canvas motion-safe:transition-transform motion-safe:duration-[300ms] motion-safe:ease-out",
                            img {
                                src: content.image("card.image"),
                                alt: content.text("card.alt"),
                                width: "827",
                                height: "1470",
                                class: "card-face absolute inset-0 h-full w-full object-cover rounded-card [backface-visibility:hidden]",
                            }
                            // The black back the card turns to before it opens.
                            span {
                                class: "absolute inset-0 rounded-card border-2 border-brut-gold bg-brut-canvas [transform:rotateY(180deg)] [backface-visibility:hidden]",
                                "aria-hidden": "true",
                            }
                        }
                    }
                }
                if current.frame_mounted(direction) {
                    CardVideo {
                        show_video: current.video_mounted() && video_ready(),
                        onclose: move |_| advance(&CLOSE_SEQUENCE, Direction::Close, dir, state, generation, focus_on),
                    }
                }
            }
        }
    }
}

/// The 16:9 frame the card opens into (tickets 0051/0053): no visible title, and `#card-expander`
/// is the frame's field and its one visible edge, with the content 6px inside it. The embed is
/// created only in `open`, so the closing frame has already stopped playback.
#[component]
pub fn CardVideo(show_video: bool, onclose: EventHandler<MouseEvent>) -> Element {
    let content = try_consume_context::<Signal<shared::content::Content>>()
        .map(|signal| signal())
        .unwrap_or_else(shared::site::content);
    // 0080: the embed's document takes focus for itself when it loads. The first time it does, the
    // dialog's control takes it back (once, so a reviewer can still Tab into the player).
    let mut returned = use_signal(|| false);
    rsx! {
        div {
            id: "card-video",
            "data-proto": "home.card-video",
            role: "dialog",
            "aria-modal": "true",
            "aria-label": "Video",
            class: "absolute left-1/2 top-1/2 w-[calc(100%+2rem)] -translate-x-1/2 -translate-y-1/2 flex-col rounded-xl p-[6px]",
            div { class: "relative z-30 flex flex-col",
                div { class: "flex min-h-[41px] items-center justify-end gap-4 border-b border-brut-border px-4 py-2",
                    button {
                        id: "card-video-close",
                        r#type: "button",
                        class: "font-mono text-xs uppercase tracking-widest text-brut-muted hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary",
                        onclick: move |event| onclose.call(event),
                        "Close"
                    }
                }
                div { class: "aspect-video w-full bg-brut-surface flex items-center justify-center",
                    if show_video {
                        iframe {
                            src: embed_url(content.text("card.video_id")),
                            title: "Soultek — The Dancer",
                            class: "h-full w-full",
                            allow: "autoplay; encrypted-media; picture-in-picture",
                            allowfullscreen: true,
                            onload: move |_| focus("card-video-close"),
                            onfocus: move |_| {
                                if !returned() {
                                    returned.set(true);
                                    focus("card-video-close");
                                }
                            },
                        }
                    }
                }
            }
            // The card's black back, grown into the frame: it stays as the frame's field and edge.
            div {
                id: "card-expander",
                "aria-hidden": "true",
                class: "pointer-events-none absolute z-20 rounded-xl p-1 bg-[linear-gradient(to_bottom_right,#000_0%,#000_70%,var(--color-brut-gold-light)_100%)] bg-brut-canvas",
                div { class: "h-full w-full rounded-lg border-2 border-brut-gold bg-brut-canvas" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embed_is_nocookie_and_autoplays_only_once_opened() {
        let id = shared::site::default_for("card.video_id").expect("registered");
        assert_eq!(id, "L0pX3p9YzhU");
        let url = embed_url(id);
        assert!(
            url.starts_with("https://www.youtube-nocookie.com/embed/"),
            "{url}"
        );
        assert!(url.contains(id), "{url}");
        assert!(url.contains("autoplay=1"), "{url}");
    }

    /// 0053: opening runs rest -> flipped -> faded -> open; closing collapses the back and returns
    /// the card face up, so it is faded -> rest and never flips back. The prototype's script
    /// (SPEC/html/index.html) carries the same timings.
    #[test]
    fn the_card_runs_the_prototypes_states_in_order() {
        assert_eq!(
            OPEN_SEQUENCE.map(|(_, state)| state),
            [CardState::Flipped, CardState::Faded, CardState::Open]
        );
        assert_eq!(OPEN_SEQUENCE.map(|(delay, _)| delay), [0, 300, 200]);
        assert_eq!(
            CLOSE_SEQUENCE.map(|(_, state)| state),
            [CardState::Faded, CardState::Rest]
        );
        assert_eq!(CLOSE_SEQUENCE.map(|(delay, _)| delay), [0, 200]);
    }

    /// 0053/0079: the frame stays mounted while the back collapses (the close's `faded` step) and
    /// the card is hidden there; the iframe is gone at that point, so playback stops. Opening
    /// mounts it from the first turn so the expansion can run under the card.
    #[test]
    fn the_closing_faded_step_holds_the_frame_and_hides_the_card() {
        assert!(CardState::Faded.card_hidden(Direction::Close));
        assert!(CardState::Faded.frame_mounted(Direction::Close));
        assert!(!CardState::Faded.video_mounted());
        assert!(!CardState::Faded.card_hidden(Direction::Open));
        assert!(CardState::Faded.frame_mounted(Direction::Open));
        assert!(CardState::Flipped.frame_mounted(Direction::Open));
        for state in [CardState::Rest, CardState::Flipped] {
            assert!(!state.card_hidden(Direction::Open), "{state:?}");
            assert!(!state.card_hidden(Direction::Close), "{state:?}");
            assert!(!state.frame_mounted(Direction::Close), "{state:?}");
        }
        assert!(CardState::Open.card_hidden(Direction::Open));
        assert!(CardState::Open.frame_mounted(Direction::Open));
        assert!(CardState::Open.video_mounted());
    }

    /// 0119/0120: the card is dark and gone before the frame expands. The app's steps, the
    /// stylesheet's animations and the prototype's script are one timeline, so a drift in any of
    /// them fails here.
    #[test]
    fn the_open_sequence_fades_the_card_before_the_expansion() {
        let total: u32 = OPEN_SEQUENCE.iter().map(|(delay, _)| delay).sum();
        assert_eq!(total, 500, "the frame expands from 500ms");
        assert_eq!(EXPAND_MS, 280, "the expansion lasts 280ms");

        let css = include_str!("../../tailwind.css");
        assert!(
            css.contains("card-back-expand 280ms ease-out both"),
            "{css}"
        );
        assert!(
            css.contains("card-expander-in 180ms ease-out both"),
            "{css}"
        );
        assert!(
            css.contains("card-content-in 120ms ease-out 280ms both"),
            "{css}"
        );
        assert!(
            css.contains("[data-dir=\"open\"][data-state=\"faded\"] #tarot-card"),
            "{css}"
        );

        let prototype = include_str!("../../../../SPEC/html/index.html");
        assert!(prototype.contains("}, 300);"), "fade step: {prototype}");
        assert!(prototype.contains("}, 500);"), "open step: {prototype}");
        assert!(
            prototype.contains("motion-safe:duration-[300ms]"),
            "the turn is 300ms: {prototype}"
        );
    }

    #[test]
    fn the_states_are_the_prototypes_attribute_values() {
        let values: Vec<&str> = [
            CardState::Rest,
            CardState::Flipped,
            CardState::Faded,
            CardState::Open,
        ]
        .map(CardState::as_str)
        .into();
        assert_eq!(values, ["rest", "flipped", "faded", "open"]);
    }

    /// 0047: the title is the hero's first child, directly under the header, and the card takes the
    /// rest of the screen. The rest state is what the browser checks compare with the prototype.
    /// 0113: the ground renders each stored mode, and `none` renders no layer at all.
    #[test]
    fn the_hero_ground_renders_each_background_mode() {
        let render = |mode: &str, value: &str| {
            dioxus_ssr::render_element(rsx! {
                HeroGround { mode: mode.to_string(), value: value.to_string() }
            })
        };
        let shader = render("shader", "sand");
        assert!(shader.contains(r#"data-shader="sand""#), "{shader}");

        let colour = render("color", "surface");
        assert!(colour.contains(r#"class="hero-colour""#), "{colour}");
        assert!(
            colour.contains("background-color: var(--color-brut-surface)"),
            "{colour}"
        );

        let image = render("image", "/content/media/home/hero.background?v=abc");
        assert!(image.contains(r#"class="hero-image""#), "{image}");
        assert!(
            image.contains(r#"src="/content/media/home/hero.background?v=abc""#),
            "{image}"
        );

        let none = render("none", "");
        assert!(!none.contains("<canvas"), "{none}");
        assert!(!none.contains("hero-colour"), "{none}");
        assert!(!none.contains("hero-image"), "{none}");
    }

    #[test]
    fn the_rest_state_mirrors_the_prototypes_hero() {
        let html = dioxus_ssr::render_element(rsx! { Home {} });

        assert!(html.contains(r#"id="home-hero""#), "{html}");
        assert!(html.contains(r#"data-proto="home.hero""#), "{html}");
        assert!(html.contains(r#"data-state="rest""#), "{html}");
        assert!(html.contains(r#"data-dir="open""#), "{html}");
        assert!(
            html.contains("flex-1 flex flex-col px-4 pt-6 pb-6 gap-6"),
            "{html}"
        );
        assert!(html.contains(r#"class="hero-ground""#), "{html}");
        assert!(html.contains(r#"data-shader="sand""#), "{html}");
        assert!(html.contains(r#"id="hero-title""#), "{html}");
        assert!(html.contains(shared::site::PRODUCT_TAGLINE), "{html}");
        assert!(!html.contains("hero-subtitle"), "{html}");
        assert!(html.contains(r#"id="tarot-card""#), "{html}");
        assert!(html.contains("h-[calc(100vh-15rem)]"), "{html}");
        assert!(html.contains("card-inner"), "{html}");
        // The frame is not in the document until the card is activated.
        assert!(!html.contains(r#"id="card-video""#), "{html}");
    }

    /// 0050: the title carries the prototype's 0.3em word gap and its clamp; the app reads the same
    /// values, not an older line.
    #[test]
    fn the_title_carries_the_prototypes_gap_and_clamp() {
        let html = dioxus_ssr::render_element(rsx! { Home {} });

        assert!(html.contains("text-[clamp(1.5rem,7.2vw,4rem)]"), "{html}");
        assert!(html.contains("[word-spacing:0.3em]"), "{html}");
        assert!(!html.contains("7.5vw"), "{html}");
    }

    /// 0049: the expansion's start and end are measured in the card row (`100cqw`), so the row is
    /// the inline-size container in the app too.
    #[test]
    fn the_card_row_is_the_expansions_container() {
        let html = dioxus_ssr::render_element(rsx! { Home {} });

        assert!(html.contains("[container-type:inline-size]"), "{html}");
    }

    /// 0052: the hover is a static glow (opacity only) and a 1.02 transform. No shadow is
    /// animated, and the artwork is no longer clipped into a flat plane (`overflow-hidden`).
    #[test]
    fn the_card_hover_is_the_prototypes_quiet_glow() {
        let html = dioxus_ssr::render_element(rsx! { Home {} });

        assert!(html.contains("card-glow"), "{html}");
        assert!(html.contains("blur-2xl"), "{html}");
        assert!(html.contains("bg-brut-gold-light"), "{html}");
        assert!(html.contains("pointer-events-none"), "{html}");
        assert!(!html.contains("hover:shadow"), "{html}");
        assert!(!html.contains("hover:scale-[1.03]"), "{html}");
        assert!(
            !html.contains("transition-[transform,box-shadow]"),
            "{html}"
        );
        assert!(!html.contains("overflow-hidden"), "{html}");
    }

    /// The frame takes an `EventHandler`, which is built at `rsx!` time; a probe component supplies
    /// it inside its render, where Dioxus has a runtime.
    #[component]
    fn FrameProbe(show_video: bool) -> Element {
        rsx! {
            CardVideo { show_video: show_video, onclose: move |_| {} }
        }
    }

    fn render_frame(show_video: bool) -> String {
        dioxus_ssr::render_element(rsx! { FrameProbe { show_video: show_video } })
    }

    /// 0051/0053: the frame has no title, keeps its bar height and names itself; the expander is
    /// its only edge, and the content sits 6px inside it.
    #[test]
    fn the_open_frame_has_no_title_and_one_edge() {
        let html = render_frame(false);

        assert!(html.contains(r#"id="card-video""#), "{html}");
        assert!(html.contains(r#"role="dialog""#), "{html}");
        assert!(html.contains(r#"aria-modal="true""#), "{html}");
        assert!(html.contains(r#"aria-label="Video""#), "{html}");
        assert!(!html.contains("aria-labelledby"), "{html}");
        assert!(!html.contains("card-video-title"), "{html}");
        assert!(!html.contains("The Dancer"), "{html}");
        assert!(html.contains("justify-end"), "{html}");
        assert!(html.contains("min-h-[41px]"), "{html}");
        assert!(
            html.contains(
                "absolute left-1/2 top-1/2 w-[calc(100%+2rem)] -translate-x-1/2 -translate-y-1/2 flex-col rounded-xl p-[6px]"
            ),
            "{html}"
        );
        assert!(html.contains("relative z-30 flex flex-col"), "{html}");
        assert!(html.contains(r#"id="card-expander""#), "{html}");
        assert!(html.contains(r#"id="card-video-close""#), "{html}");
    }

    /// 0034: the embed is created only in the open state, so nothing third-party loads before the
    /// click and playback stops when the frame is closing.
    #[test]
    fn the_embed_exists_only_when_the_frame_is_open() {
        let closed = render_frame(false);
        let open = render_frame(true);

        assert!(!closed.contains("<iframe"), "{closed}");
        assert!(open.contains("<iframe"), "{open}");
        assert!(
            open.contains("https://www.youtube-nocookie.com/embed/"),
            "{open}"
        );
    }

    /// 0061: the page renders saved content with every id and marker unchanged.
    #[component]
    fn WithContent() -> Element {
        let mut content = shared::site::content();
        content.insert(
            "hero.title",
            shared::content::Value::Text("A saved title".into()),
        );
        content.insert(
            "card.image",
            shared::content::Value::Media("/content/media/home/card.image?v=1".into()),
        );
        content.insert(
            "card.video_id",
            shared::content::Value::Text("abcDEF12345".into()),
        );
        provide_context(use_signal(|| content));
        rsx! { Home {} }
    }

    #[test]
    fn the_home_renders_saved_content() {
        let html = dioxus_ssr::render_element(rsx! { WithContent {} });

        assert!(html.contains("A saved title"), "{html}");
        assert!(!html.contains(shared::site::PRODUCT_TAGLINE), "{html}");
        assert!(
            html.contains("/content/media/home/card.image?v=1"),
            "{html}"
        );
        assert!(html.contains(r#"id="home-hero""#), "{html}");
        assert!(html.contains(r#"data-proto="home.card""#), "{html}");
    }

    /// 0054/0119: the embed is created after the expansion has landed; the content fades in then.
    #[test]
    fn the_embed_is_created_when_the_expansion_has_landed() {
        assert_eq!(EXPAND_MS, 280);
        let css = include_str!("../../tailwind.css");
        assert!(
            css.contains("card-content-in 120ms ease-out 280ms both"),
            "{css}"
        );
    }
}
