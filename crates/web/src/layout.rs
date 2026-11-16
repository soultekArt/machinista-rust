use dioxus::prelude::*;
use shared::{CONTACT_EMAIL, CONTACT_PHONE_DISPLAY, CONTACT_PHONE_HREF, NAV, SOCIAL_LINKS};

use crate::subscribe::SubscribeForm;

pub const HEADER_LINK: &str = "text-sm font-mono text-brut-text hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150";
pub const FOOTER_LINK: &str = "text-brut-muted hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150";

/// Mirrors `#app-header` and `#site-nav` in SPEC/html (DESIGN.md section 3).
#[component]
pub fn Header(active: &'static str) -> Element {
    let items: Vec<(&'static str, &'static str, bool)> = NAV
        .iter()
        .map(|(label, href)| (*label, *href, *href == active))
        .collect();

    rsx! {
        header {
            id: "app-header",
            "data-proto": "layout.header",
            class: "border-b border-brut-border",
            div { class: "max-w-6xl mx-auto px-4 md:px-8 py-3 flex flex-col gap-2 md:flex-row md:items-center md:justify-between md:gap-6",
                a { href: "/", class: HEADER_LINK, {shared::PRODUCT_NAME} }
                nav {
                    id: "site-nav",
                    "data-proto": "layout.nav",
                    "aria-label": "Main",
                    class: "flex flex-wrap gap-x-4 gap-y-1 md:gap-8",
                    for (label, href, current) in items {
                        a {
                            href,
                            "aria-current": current.then_some("page"),
                            class: if current { format!("{HEADER_LINK} underline underline-offset-4") } else { HEADER_LINK.to_string() },
                            {label}
                        }
                    }
                }
            }
        }
    }
}

/// The shared page frame: header, the page's own `main`, footer. A layout route, so it can read the
/// active route for `aria-current` while the pages stay section-only (they mirror their prototypes).
#[component]
pub fn Shell() -> Element {
    let active = match use_route::<crate::app::Route>() {
        crate::app::Route::Home {} => "/",
        crate::app::Route::About {} => "/about",
    };

    rsx! {
        Header { active }
        main {
            id: "main-content",
            "data-proto": "layout.main",
            class: "flex-1 max-w-6xl w-full mx-auto px-4 md:px-8",
            Outlet::<crate::app::Route> {}
        }
        Footer {}
    }
}

/// Mirrors `#site-footer`; the subscribe section lives in `subscribe.rs` so the page holds it once.
#[component]
pub fn Footer() -> Element {
    rsx! {
        footer {
            id: "site-footer",
            "data-proto": "layout.footer",
            class: "border-t border-brut-border",
            div { class: "max-w-6xl mx-auto px-4 md:px-8 py-16 grid grid-cols-1 md:grid-cols-3 gap-12",
                section {
                    id: "follow-me",
                    "data-proto": "footer.follow-me",
                    "aria-labelledby": "follow-me-heading",
                    class: "md:col-span-1",
                    h2 { id: "follow-me-heading", class: "text-2xl font-bold mb-4", "Follow Me." }
                    p {
                        id: "follow-me-newsletter",
                        "data-proto": "footer.follow-me-newsletter",
                        class: "font-mono text-xs uppercase tracking-widest text-brut-muted mb-2",
                        "Newsletter"
                    }
                    ul { class: "flex flex-wrap gap-x-4 gap-y-2 list-none p-0 m-0 mb-8 font-mono text-sm",
                        for (label, href) in SOCIAL_LINKS.iter() {
                            li { a { href: *href, class: FOOTER_LINK, {*label} } }
                        }
                    }
                    address { class: "not-italic font-mono text-sm text-brut-muted leading-relaxed",
                        a { href: format!("mailto:{CONTACT_EMAIL}"), class: FOOTER_LINK, {CONTACT_EMAIL} }
                        br {}
                        a { href: format!("tel:{CONTACT_PHONE_HREF}"), class: FOOTER_LINK, {CONTACT_PHONE_DISPLAY} }
                    }
                }
                SubscribeForm {}
            }
            div { class: "border-t border-brut-border",
                p { class: "max-w-6xl mx-auto px-4 md:px-8 py-4 text-xs font-mono text-brut-muted",
                    "© 2025 by " {shared::AUTHOR_NAME} "."
                }
            }
        }
    }
}
