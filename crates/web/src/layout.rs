use dioxus::prelude::*;
use shared::{LISTEN_LINKS, NAV};

use crate::subscribe::SubscribeForm;

pub const HEADER_LINK: &str = "inline-flex min-h-11 items-center font-mono text-xs uppercase tracking-widest text-brut-muted hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150";
pub const FOOTER_LINK: &str = "inline-flex min-h-11 items-center gap-2 text-brut-text hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150";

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
                div { class: "max-w-6xl mx-auto px-4 md:px-8 py-12 flex flex-col gap-4",
                    h2 { id: "listen-heading", class: "font-display text-xl text-brut-text", "Listen" }
                    ul { class: "flex flex-wrap gap-x-6 gap-y-3 list-none p-0 m-0 font-mono text-xs uppercase tracking-widest",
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
                                        class: "size-5",
                                    }
                                    {label}
                                }
                            }
                        }
                    }
                }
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
