use dioxus::prelude::*;
use shared::site::{self, LISTEN_LINKS, NAV};

use crate::subscribe::SubscribeForm;

pub const HEADER_LINK: &str = "inline-flex min-h-11 items-center font-mono text-xs uppercase tracking-widest text-brut-muted hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150";
pub const FOOTER_LINK: &str = "group inline-flex min-h-11 flex-col items-center gap-1 text-brut-text hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150";

/// On the client a route change renders the page after the layout, so the page publishes whether
/// the editor is signed in and the header follows; a direct load reads the page's embedded view
/// before hydration, and the server decides from the request's session.
#[cfg(target_arch = "wasm32")]
static MANAGE_EDITOR: GlobalSignal<Option<bool>> = Signal::global(|| None);

/// 0077: `/manage` publishes its state so the header can show the sign-out once the page is there.
#[cfg(target_arch = "wasm32")]
pub(crate) fn publish_manage_editor(signed_in: bool) {
    MANAGE_EDITOR.with_mut(|value| *value = Some(signed_in));
}

#[cfg(feature = "server")]
fn manage_signed_in() -> bool {
    if let Some(ctx) = dioxus::fullstack::FullstackContext::current() {
        return crate::manage::session::session(&ctx.parts_mut().headers).is_some();
    }
    false
}

#[cfg(target_arch = "wasm32")]
fn manage_signed_in() -> bool {
    let embedded = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("manage-view-data"))
        .and_then(|element| element.text_content());
    if let Some(text) = embedded {
        return text.contains(r#""state":"editor""#);
    }
    MANAGE_EDITOR() == Some(true)
}

#[cfg(not(any(feature = "server", target_arch = "wasm32")))]
fn manage_signed_in() -> bool {
    false
}

/// Mirrors the prototype's `#app-header`: the wordmark, and either the public way to reach the
/// artist or, for a signed-in editor on `/manage`, the sign-out (0077/0082).
#[component]
pub fn Header(manage: bool, signed_in: bool) -> Element {
    let content = try_consume_context::<Signal<shared::content::Content>>()
        .map(|signal| signal())
        .unwrap_or_else(shared::site::content);
    let editor = manage && signed_in;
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
                        src: site::WORDMARK,
                        alt: site::PRODUCT_NAME,
                        width: "256",
                        height: "45",
                        class: "h-6 md:h-7 w-auto",
                    }
                }
                nav { id: "site-nav", "data-proto": "layout.nav", "aria-label": "Main", class: "flex gap-6",
                    if editor {
                        form { id: "header-signout", action: "/manage/sign-out", method: "post",
                            button {
                                id: "manage-signout",
                                r#type: "submit",
                                class: HEADER_LINK,
                                "Sign out"
                            }
                        }
                    } else {
                        for (label, _) in NAV {
                            a { href: format!("mailto:{}", content.text("header.contact_email")), class: HEADER_LINK, {label} }
                        }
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
    let initial = crate::content::content_blocking(shared::site::DEFAULT_PAGE);
    #[cfg(target_arch = "wasm32")]
    let initial = read_embedded_content();
    use_signal(|| initial)
}

#[cfg(target_arch = "wasm32")]
fn read_embedded_content() -> shared::content::Content {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return shared::site::content();
    };
    let Some(script) = document.get_element_by_id("content-data") else {
        return shared::site::content();
    };
    script
        .text_content()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_else(shared::site::content)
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
    let route = use_route::<crate::app::Route>();
    let manage = matches!(route, crate::app::Route::Manage {});
    let page = match route {
        crate::app::Route::Home {} => Some(site::DEFAULT_PAGE),
        crate::app::Route::Manage {} => None,
    };
    rsx! {
        script { id: "content-data", r#type: "application/json", dangerous_inner_html: "{json}" }
        PageChrome { manage, page, Outlet::<crate::app::Route> {} }
    }
}

/// The page frame: one header, the page in `main`, and the footer that route owns - the public
/// listen/newsletter footer on home, the thin copyright one on `/manage`.
#[component]
pub fn PageChrome(
    manage: bool,
    #[props(default)] page: Option<site::Page>,
    children: Element,
) -> Element {
    let signed_in = manage && manage_signed_in();
    let page_key = page.map(|page| page.key()).unwrap_or_default();
    let view = page.map(|page| page.prototype()).unwrap_or(if manage {
        site::MANAGE_PROTOTYPE
    } else {
        ""
    });
    rsx! {
        div { class: "min-h-screen flex flex-col",
            Header { manage, signed_in }
            main {
                id: "main-content",
                "data-proto": "layout.main",
                "data-page": page_key,
                "data-view": view,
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
        .unwrap_or_else(shared::site::content);
    rsx! {
        div { class: "max-w-6xl mx-auto px-4 md:px-8 py-6 flex flex-col items-center gap-3 text-center",
            h2 { id: "listen-heading", class: "font-display text-xl text-brut-text", "Listen" }
            ul { class: "flex flex-wrap justify-center gap-x-8 gap-y-4 list-none p-0 m-0 font-mono text-xs uppercase tracking-widest",
                for (index, (label, _href, icon)) in LISTEN_LINKS.into_iter().enumerate() {
                    li {
                        a {
                            href: content.text(LISTEN_KEYS[index]),
                            rel: "noreferrer",
                            target: "_blank",
                            class: FOOTER_LINK,
                            img {
                                src: format!("{}/{icon}.png", site::LISTEN_ICON_DIR),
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
                {site::COPYRIGHT}
            }
        }
    }
}

/// Mirrors `#site-footer`: where to listen, the newsletter, the notice.
#[component]
pub fn Footer() -> Element {
    let content = try_consume_context::<Signal<shared::content::Content>>()
        .map(|signal| signal())
        .unwrap_or_else(shared::site::content);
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
                    {site::COPYRIGHT}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0077: the header offers Sign out only to a signed-in editor on `/manage`; every other
    /// visitor gets the public link, and the public pages never carry the editor's control.
    #[test]
    fn the_header_offers_sign_out_only_to_a_signed_in_editor() {
        let editor = dioxus_ssr::render_element(rsx! {
            Header { manage: true, signed_in: true }
        });
        assert!(editor.contains(r#"action="/manage/sign-out""#), "{editor}");
        assert!(editor.contains(r#"id="manage-signout""#), "{editor}");
        assert!(!editor.contains("Get in touch"), "{editor}");

        for (manage, signed_in) in [(true, false), (false, false), (false, true)] {
            let html = dioxus_ssr::render_element(rsx! {
                Header { manage: manage, signed_in: signed_in }
            });
            assert!(html.contains("Get in touch"), "{html}");
            assert!(!html.contains("manage-signout"), "{html}");
        }
    }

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
            html.matches("flex-col items-center gap-1").count(),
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

    /// 0086/0087: the listen band sits tight under the card's screen, centred — not a left-aligned
    /// footer block a screen's padding away.
    #[test]
    fn the_listen_band_is_centred_under_the_card() {
        let html = dioxus_ssr::render_element(rsx! { ListenLinks {} });

        assert!(html.contains(r#"id="listen-heading""#), "{html}");
        assert!(html.contains("items-center"), "{html}");
        assert!(html.contains("text-center"), "{html}");
        assert!(html.contains("justify-center"), "{html}");
        assert!(html.contains("py-6"), "{html}");
        assert!(!html.contains("py-12"), "{html}");
    }

    /// 0109: the app page publishes the page key and prototype view that Inspect reads after a
    /// client-side navigation; `/manage` publishes no content page.
    #[test]
    fn the_page_chrome_publishes_the_current_page_context() {
        let home = dioxus_ssr::render_element(rsx! {
            PageChrome { manage: false, page: Some(site::DEFAULT_PAGE), div { "page" } }
        });
        assert!(home.contains(r#"data-page="home""#), "{home}");
        assert!(home.contains(r#"data-view="index""#), "{home}");

        let manage = dioxus_ssr::render_element(rsx! {
            PageChrome { manage: true, div { "page" } }
        });
        assert!(manage.contains(r#"data-page="""#), "{manage}");
        assert!(manage.contains(r#"data-view="manage""#), "{manage}");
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
        assert!(html.contains(site::COPYRIGHT), "{html}");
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

    /// 0038/0046/0086: the links sit under the heading in one centred column block - no
    /// right-aligned row, no side-by-side arrangement.
    #[test]
    fn the_links_stack_under_the_heading_not_beside_it() {
        let html = dioxus_ssr::render_element(rsx! { ListenLinks {} });

        assert!(html.contains("flex flex-col items-center gap-3"), "{html}");
        assert!(!html.contains("justify-between"), "{html}");
        assert!(!html.contains("md:flex-row"), "{html}");
    }
}
