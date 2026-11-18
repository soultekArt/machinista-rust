use dioxus::prelude::*;
use shared::{LISTEN_LINKS, NAV};

use crate::subscribe::SubscribeForm;

pub const HEADER_LINK: &str = "inline-flex min-h-11 items-center font-mono text-xs uppercase tracking-widest text-brut-muted hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150";
pub const FOOTER_LINK: &str = "group inline-flex min-h-11 flex-col items-center gap-1 text-brut-text hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150";

/// Mirrors the prototype's `#app-header`: the supplied wordmark, and one way to reach the artist.
#[component]
pub fn Header() -> Element {
    let content = try_consume_context::<Signal<shared::content::Content>>()
        .map(|signal| signal())
        .unwrap_or_default();
    rsx! {
        header {
            id: "app-header",
            "data-proto": "layout.header",
            class: "border-b border-brut-border",
            div { class: "max-w-6xl mx-auto px-4 md:px-8 py-4 flex items-center justify-between gap-6",
                a {
                    href: "/",
                    class: "inline-flex items-center hover:opacity-80 focus-visible:outline-4 focus-visible:outline-offset-4 focus-visible:outline-brut-primary transition-opacity duration-150",
                    img {
                        src: "/static/soultek/soultek-logo.webp",
                        alt: shared::PRODUCT_NAME,
                        width: "256",
                        height: "45",
                        class: "h-6 md:h-7 w-auto",
                    }
                }
                nav { id: "site-nav", "data-proto": "layout.nav", "aria-label": "Main", class: "flex gap-6",
                    for (label, _) in NAV {
                        a { href: format!("mailto:{}", content.text("header.contact_email")), class: HEADER_LINK, {label} }
                    }
                }
            }
        }
    }
}

/// The shared page frame: header, the page's own `main`, footer. A layout route, so it can read the
/// active route while the pages stay section-only (they mirror their prototypes).
/// The page's content: the server reads it synchronously and embeds it as JSON; the client
/// hydrates from that same JSON, so SSR and hydration agree with no suspense and no flash.
fn use_page_content() -> Signal<shared::content::Content> {
    #[cfg(feature = "server")]
    let initial = crate::content::content_blocking(shared::content::Page::Home);
    #[cfg(target_arch = "wasm32")]
    let initial = read_embedded_content();
    use_signal(|| initial)
}

#[cfg(target_arch = "wasm32")]
fn read_embedded_content() -> shared::content::Content {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return shared::content::Content::default();
    };
    let Some(script) = document.get_element_by_id("content-data") else {
        return shared::content::Content::default();
    };
    script
        .text_content()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// The content as a JSON script for the client to read during hydration.
fn content_script(content: &shared::content::Content) -> String {
    serde_json::to_string(content)
        .unwrap_or_else(|_| "{}".to_string())
        .replace('<', "\\u003c")
}

/// One layout for every route (0065): the chrome is chosen here, never by stacking two layouts.
/// Dioxus applies a `#[layout]` to every following route at its level, so a second layout on
/// `/manage` used to render the public shell inside the manage one.
#[component]
pub fn Shell() -> Element {
    let content = use_page_content();
    provide_context(content);
    let json = content_script(&content());
    let manage = matches!(
        use_route::<crate::app::Route>(),
        crate::app::Route::Manage {}
    );
    rsx! {
        script { id: "content-data", r#type: "application/json", dangerous_inner_html: "{json}" }
        PageChrome { manage, Outlet::<crate::app::Route> {} }
    }
}

/// The page frame: one header, the page in `main`, and the footer that route owns - the public
/// listen/newsletter footer on home, the thin copyright one on `/manage`.
#[component]
pub fn PageChrome(manage: bool, children: Element) -> Element {
    rsx! {
        div { class: "min-h-screen flex flex-col",
            Header {}
            main {
                id: "main-content",
                "data-proto": "layout.main",
                class: "flex-1 max-w-6xl w-full mx-auto px-4 md:px-8 flex flex-col",
                {children}
            }
        }
        if manage {
            ManageFooter {}
        } else {
            Footer {}
        }
    }
}

/// Mirrors the prototype's `#listen-links`: the heading, then one stacked item per brand.
const LISTEN_KEYS: [&str; 4] = [
    "listen.spotify",
    "listen.youtube_music",
    "listen.apple_music",
    "listen.instagram",
];

#[component]
pub fn ListenLinks() -> Element {
    let content = try_consume_context::<Signal<shared::content::Content>>()
        .map(|signal| signal())
        .unwrap_or_default();
    rsx! {
        div { class: "max-w-6xl mx-auto px-4 md:px-8 py-12 flex flex-col gap-4",
            h2 { id: "listen-heading", class: "font-display text-xl text-brut-text", "Listen" }
            ul { class: "flex flex-wrap gap-x-8 gap-y-4 list-none p-0 m-0 font-mono text-xs uppercase tracking-widest",
                for (index, (label, _href, icon)) in LISTEN_LINKS.into_iter().enumerate() {
                    li {
                        a {
                            href: content.text(LISTEN_KEYS[index]),
                            rel: "noreferrer",
                            target: "_blank",
                            class: FOOTER_LINK,
                            img {
                                src: format!("/static/soultek/{icon}.png"),
                                alt: "",
                                "aria-hidden": "true",
                                width: "64",
                                height: "64",
                                class: "size-6 brightness-0 invert motion-safe:transition-transform motion-safe:duration-200 group-hover:scale-110",
                            }
                            {label}
                        }
                    }
                }
            }
        }
    }
}

/// The editor's footer (0060, 0065): the prototype's thin copyright line, never the public
/// listen/newsletter band.
#[component]
pub fn ManageFooter() -> Element {
    rsx! {
        footer { class: "border-t border-brut-border",
            p { class: "max-w-6xl mx-auto px-4 md:px-8 py-4 text-xs font-mono text-brut-muted",
                "© 2025 Soultek. All rights reserved."
            }
        }
    }
}

/// Mirrors `#site-footer`: where to listen, the newsletter, the notice.
#[component]
pub fn Footer() -> Element {
    let content = try_consume_context::<Signal<shared::content::Content>>()
        .map(|signal| signal())
        .unwrap_or_default();
    rsx! {
        footer {
            id: "site-footer",
            "data-proto": "layout.footer",
            class: "border-t border-brut-border",
            section {
                id: "listen-links",
                "data-proto": "home.listen",
                "aria-labelledby": "listen-heading",
                class: "border-b border-brut-border",
                ListenLinks {}
            }
            div { class: "max-w-6xl mx-auto px-4 md:px-8 py-16 grid grid-cols-1 md:grid-cols-2 gap-12",
                section { id: "newsletter", "aria-labelledby": "newsletter-heading",
                    h2 { id: "newsletter-heading", class: "font-display text-xl mb-4", "Newsletter" }
                    p { class: "text-brut-muted max-w-md",
                        {content.text("footer.newsletter_body")}
                    }
                }
                SubscribeForm {}
            }
            div { class: "border-t border-brut-border",
                p { class: "max-w-6xl mx-auto px-4 md:px-8 py-4 text-xs font-mono text-brut-muted",
                    "© 2025 Soultek. All rights reserved."
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0046: each item stacks the brand mark above its label, and the mark is drawn white over the
    /// source PNG rather than recoloured (`brightness-0 invert`), so one asset serves one brand.
    #[test]
    fn the_listening_marks_are_white_and_sit_above_their_labels() {
        let html = dioxus_ssr::render_element(rsx! { ListenLinks {} });

        assert!(html.contains(r#"id="listen-heading""#), "{html}");
        assert_eq!(
            html.matches("brightness-0 invert").count(),
            LISTEN_LINKS.len()
        );
        assert_eq!(
            html.matches("flex-col items-center").count(),
            LISTEN_LINKS.len()
        );
        assert_eq!(
            html.matches(r#"rel="noreferrer""#).count(),
            LISTEN_LINKS.len()
        );
        // The label is the link's accessible name; the mark is decoration and must not be announced.
        assert_eq!(html.matches(r#"alt="""#).count(), LISTEN_LINKS.len());
        assert!(html.contains("YouTube Music"), "{html}");
    }

    /// 0065: `/manage` renders the manage chrome only. The review round 9 defect was two stacked
    /// layouts: two `#app-header`s and the public listen/newsletter footer next to the thin one.
    #[test]
    fn the_manage_chrome_is_one_header_and_the_thin_footer() {
        let html = dioxus_ssr::render_element(rsx! {
            PageChrome { manage: true, div { id: "the-page", "page" } }
        });

        assert_eq!(html.matches(r#"id="app-header""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"id="site-footer""#).count(), 0, "{html}");
        assert!(!html.contains(r#"id="listen-links""#), "{html}");
        assert!(!html.contains(r#"id="newsletter""#), "{html}");
        assert!(!html.contains(r#"id="subscribe-form""#), "{html}");
        assert!(
            html.contains("© 2025 Soultek. All rights reserved."),
            "{html}"
        );
        assert!(html.contains(r#"id="the-page""#), "{html}");
    }

    /// 0065: the home page keeps the public chrome: one header and the full footer.
    #[test]
    fn the_public_chrome_keeps_the_listen_and_newsletter_footer() {
        let html = dioxus_ssr::render_element(rsx! {
            PageChrome { manage: false, div { id: "the-page", "page" } }
        });

        assert_eq!(html.matches(r#"id="app-header""#).count(), 1, "{html}");
        assert!(html.contains(r#"id="site-footer""#), "{html}");
        assert!(html.contains(r#"id="listen-links""#), "{html}");
        assert!(html.contains(r#"id="newsletter""#), "{html}");
        assert!(html.contains(r#"id="subscribe-form""#), "{html}");
    }

    /// 0038/0046: the links start under the heading and share its left edge; no right-aligned row.
    #[test]
    fn the_links_stack_under_the_heading_not_beside_it() {
        let html = dioxus_ssr::render_element(rsx! { ListenLinks {} });

        assert!(html.contains("flex flex-col gap-4"), "{html}");
        assert!(!html.contains("justify-between"), "{html}");
        assert!(!html.contains("md:flex-row"), "{html}");
    }
}
