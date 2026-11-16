use dioxus::prelude::*;

/// The video the card opens. `youtube-nocookie` so the page ships no tracking script, and the embed
/// is only created when the card is activated.
pub const VIDEO_ID: &str = "L0pX3p9YzhU";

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

/// The embed URL for the open state.
pub fn embed_url() -> String {
    format!("https://www.youtube-nocookie.com/embed/{VIDEO_ID}?autoplay=1&rel=0")
}

/// Mirrors `#home-hero` in `SPEC/html/index.html`: the title, and the card that opens the video.
#[component]
pub fn Home() -> Element {
    let mut open = use_signal(|| false);

    // After the dialog commits, focus its close control so Escape and Tab stay inside it.
    use_effect(move || {
        if open() {
            focus("card-video-close");
        }
    });

    // The card is the page's one action. Clicking it flips the card (CSS, by `data-state`) and then
    // mounts the 16:9 frame; closing unmounts it, which stops playback.
    let state = if open() { "open" } else { "rest" };

    rsx! {
        section {
            id: "home-hero",
            "data-proto": "home.hero",
            "data-state": state,
            "aria-labelledby": "hero-title",
            class: "flex-1 flex flex-col px-4 py-6",
            onkeydown: move |event| {
                if event.key() == Key::Escape && open() {
                    open.set(false);
                    focus("tarot-card");
                }
            },
            div { class: "flex-1 flex items-center justify-center",
                h1 {
                    id: "hero-title",
                    class: "font-display text-[clamp(1.5rem,7.5vw,4rem)] leading-tight tracking-wide text-brut-text text-center max-w-full",
                    {shared::PRODUCT_TAGLINE}
                }
            }
            div { class: "relative flex items-end justify-center w-full",
                button {
                    id: "tarot-card",
                    "data-proto": "home.card",
                    r#type: "button",
                    "aria-haspopup": "dialog",
                    "aria-controls": "card-video",
                    "aria-label": "Play the video for The Dancer",
                    class: "group relative block h-[min(52vh,30rem)] aspect-[827/1470] rounded-xl p-1 bg-[linear-gradient(to_bottom_right,#000_0%,#000_70%,var(--color-brut-gold-light)_100%)] bg-brut-canvas motion-safe:transition-[transform,box-shadow] motion-safe:duration-200 motion-safe:ease-out motion-safe:hover:scale-[1.03] motion-safe:hover:shadow-[0_0_28px_rgba(220,196,158,0.35)] focus-visible:outline-4 focus-visible:outline-offset-4 focus-visible:outline-brut-primary",
                    onclick: move |_| open.set(true),
                    span {
                        class: if open() {
                            "block h-full w-full overflow-hidden rounded-lg border-2 border-brut-gold bg-brut-canvas motion-safe:transition-transform motion-safe:duration-500 motion-safe:ease-out [transform:rotateY(180deg)]"
                        } else {
                            "block h-full w-full overflow-hidden rounded-lg border-2 border-brut-gold bg-brut-canvas motion-safe:transition-transform motion-safe:duration-500 motion-safe:ease-out"
                        },
                        img {
                            src: "/static/soultek/card-the-dancer.png",
                            alt: "The Dancer, card XVI: a black silhouette with gold filigree on a sepia ground",
                            width: "827",
                            height: "1470",
                            class: "h-full w-full object-cover rounded-lg",
                        }
                    }
                }
                if open() {
                    div {
                        id: "card-video",
                        tabindex: "-1",
                        "data-proto": "home.card-video",
                        role: "dialog",
                        "aria-modal": "true",
                        "aria-labelledby": "card-video-title",
                        class: "absolute inset-x-0 z-40 mx-auto flex w-full max-w-3xl flex-col border-2 border-brut-gold bg-brut-canvas",
                        div { class: "flex items-center justify-between gap-4 border-b border-brut-border px-4 py-2",
                            h2 { id: "card-video-title", class: "font-display text-base text-brut-text", "The Dancer" }
                            button {
                                id: "card-video-close",
                                r#type: "button",
                                class: "font-mono text-xs uppercase tracking-widest text-brut-muted hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary",
                                onclick: move |_| {
                                    open.set(false);
                                    focus("tarot-card");
                                },
                                "Close"
                            }
                        }
                        div { class: "aspect-video w-full bg-brut-surface",
                            iframe {
                                src: embed_url(),
                                title: "Soultek — The Dancer",
                                class: "h-full w-full",
                                allow: "autoplay; encrypted-media; picture-in-picture",
                                allowfullscreen: true,
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_embed_is_nocookie_and_autoplays_only_once_opened() {
        let url = super::embed_url();
        assert!(
            url.starts_with("https://www.youtube-nocookie.com/embed/"),
            "{url}"
        );
        assert!(url.contains(super::VIDEO_ID), "{url}");
        assert!(url.contains("autoplay=1"), "{url}");
    }
}
