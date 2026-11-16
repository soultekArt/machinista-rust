use dioxus::prelude::*;
use shared::{LISTEN_LINKS, NAV};

use crate::subscribe::SubscribeForm;

pub const HEADER_LINK: &str = "inline-flex min-h-11 items-center font-mono text-xs uppercase tracking-widest text-brut-muted hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150";
pub const FOOTER_LINK: &str = "group inline-flex min-h-11 flex-col items-center gap-1 text-brut-text hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150";

/// Mirrors the prototype's `#app-header`: the supplied wordmark, and one way to reach the artist.
#[component]
pub fn Header() -> Element {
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
                    for (label, href) in NAV {
                        a { href: href, class: HEADER_LINK, {label} }
                    }
                }
            }
        }
    }
}

/// The shared page frame: header, the page's own `main`, footer. A layout route, so it can read the
/// active route while the pages stay section-only (they mirror their prototypes).
#[component]
pub fn Shell() -> Element {
    rsx! {
        div { class: "min-h-screen flex flex-col",
            Header {}
            main {
                id: "main-content",
                "data-proto": "layout.main",
                class: "flex-1 max-w-6xl w-full mx-auto px-4 md:px-8 flex flex-col",
                Outlet::<crate::app::Route> {}
            }
        }
        Footer {}
    }
}

/// Mirrors the prototype's `#listen-links`: the heading, then one stacked item per brand.
#[component]
pub fn ListenLinks() -> Element {
    rsx! {
        div { class: "max-w-6xl mx-auto px-4 md:px-8 py-12 flex flex-col gap-4",
            h2 { id: "listen-heading", class: "font-display text-xl text-brut-text", "Listen" }
            ul { class: "flex flex-wrap gap-x-8 gap-y-4 list-none p-0 m-0 font-mono text-xs uppercase tracking-widest",
                for (label, href, icon) in LISTEN_LINKS {
                    li {
                        a {
                            href: href,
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

/// Mirrors `#site-footer`: where to listen, the newsletter, the notice.
#[component]
pub fn Footer() -> Element {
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
                        "Occasional notes from the studio: new music, screenings, the next card."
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

    /// 0038/0046: the links start under the heading and share its left edge; no right-aligned row.
    #[test]
    fn the_links_stack_under_the_heading_not_beside_it() {
        let html = dioxus_ssr::render_element(rsx! { ListenLinks {} });

        assert!(html.contains("flex flex-col gap-4"), "{html}");
        assert!(!html.contains("justify-between"), "{html}");
        assert!(!html.contains("md:flex-row"), "{html}");
    }
}
