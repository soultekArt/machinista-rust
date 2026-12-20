use dioxus::prelude::*;
use shared::site::{self, APP_NAV};

pub const HEADER_LINK: &str = "link mk-link text-sm";
pub const HEADER_LINK_ACTIVE: &str = "link mk-link border-b border-mk-line text-sm text-mk-text";

/// On the client a route change renders the page after the layout, so the page publishes whether
/// the editor is signed in and the header follows; a direct load reads the page's embedded view
/// before hydration, and the server decides from the request's session.
#[cfg(target_arch = "wasm32")]
static MANAGE_EDITOR: GlobalSignal<Option<bool>> = Signal::global(|| None);

/// `/manage` publishes its state so the header can show the sign-out once the page is there.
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

/// The review app's fixed header: brand, shared page menu and the probe action; a signed-in editor
/// also gets the sign-out form. Preview exposes all four menu pages, production only the existing
/// Dashboard/Manage surface.
#[component]
pub fn Header(
    manage: bool,
    signed_in: bool,
    #[props(default)] active: Option<&'static str>,
) -> Element {
    let editor = manage && signed_in;
    let active_key = active.unwrap_or(if manage { "manage" } else { "dashboard" });
    let entries: &[(&str, &str, &str)] = if cfg!(feature = "preview") {
        &APP_NAV
    } else {
        &APP_NAV[..2]
    };
    rsx! {
        header {
            id: "app-header",
            "data-proto": "layout.header",
            class: "nav fixed inset-x-0 top-0 z-50 border-b border-mk-line bg-mk-ground",
            div { class: "mk-wrap wrap flex h-[72px] items-center justify-between gap-6",
                a {
                    href: "#main-content",
                    class: "sr-only focus:not-sr-only focus:absolute focus:left-4 focus:top-4 focus:z-[60] focus:rounded focus:bg-mk-text focus:px-4 focus:py-2 focus:text-sm focus:text-mk-ground",
                    "Skip to content"
                }
                a {
                    href: "/",
                    class: "flex items-center gap-3 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-mk-accent",
                    "aria-label": "Machinista Rust, back to top",
                    span { class: "grid size-6 grid-cols-2 gap-0.5", "aria-hidden": "true",
                        span { class: "bg-mk-accent" }
                        span { class: "bg-mk-text" }
                        span { class: "bg-mk-text" }
                        span { class: "bg-mk-accent" }
                    }
                    span { class: "text-lg font-medium tracking-tight",
                        "Machinista "
                        span { class: "text-mk-muted", "Rust" }
                    }
                }
                nav {
                    id: "app-nav",
                    "data-proto": "layout.nav",
                    "aria-label": "Main",
                    class: "hidden items-center gap-7 md:flex",
                    for (label, key, href) in entries.iter().copied() {
                        a {
                            href: href,
                            class: if key == active_key { HEADER_LINK_ACTIVE } else { HEADER_LINK },
                            "aria-current": if key == active_key { "page" } else { "false" },
                            {label}
                        }
                    }
                }
                div { class: "flex items-center gap-3",
                    a { href: site::PROBE_PATH, class: "btn mk-btn mk-btn-primary text-sm", "Open the probe" }
                    if editor {
                        form { id: "header-signout", action: "/manage/sign-out", method: "post",
                            button { id: "manage-signout", r#type: "submit", class: "btn mk-btn text-sm", "Sign out" }
                        }
                    }
                }
            }
        }
    }
}

/// Server-rendered shared header for the preview-only `/probe` and `/library` pages; same markup
/// as the Dioxus component so the bar cannot drift.
#[cfg(feature = "preview")]
pub fn header_html(active: &'static str) -> String {
    dioxus_ssr::render_element(rsx! {
        Header { manage: false, signed_in: false, active: Some(active) }
    })
}

/// The shared page frame: header, the page's own `main`, footer. A layout route, so it can read the
/// active route while the pages stay section-only (they mirror their prototypes).
fn use_page_content() -> Signal<shared::content::Content> {
    #[cfg(feature = "server")]
    let initial = crate::content::content_blocking(shared::site::DEFAULT_PAGE);
    #[cfg(target_arch = "wasm32")]
    let initial = read_embedded_content();
    #[cfg(not(any(feature = "server", target_arch = "wasm32")))]
    let initial = shared::site::content();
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

/// One layout for every route: the chrome is chosen here, never by stacking two layouts.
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

/// The page frame: one header, the page in `main`, and the footer that route owns - the dashboard
/// close on home, the thin copyright one on `/manage`.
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
    let main_class = if manage {
        "flex-1 flex flex-col pt-[72px]"
    } else {
        "flex-1 flex flex-col"
    };
    rsx! {
        div { class: "mk-page min-h-screen flex flex-col bg-mk-ground text-mk-text",
            Header { manage, signed_in }
            main {
                id: "main-content",
                "data-proto": "layout.main",
                "data-page": page_key,
                "data-view": view,
                class: main_class,
                {children}
            }
            if manage {
                ManageFooter {}
            } else {
                Footer {}
            }
        }
    }
}

/// The editor's footer: the prototype's thin copyright line, never the dashboard close.
#[component]
pub fn ManageFooter() -> Element {
    rsx! {
        footer { class: "border-t border-mk-line",
            p { class: "mk-wrap wrap py-4 font-code text-[11px] text-mk-muted",
                {site::COPYRIGHT}
            }
        }
    }
}

/// The dashboard close: the review action, the probe command and the legal row.
#[component]
pub fn Footer() -> Element {
    rsx! {
        footer {
            id: "home-footer",
            "data-proto": "layout.footer",
            class: "closing flex min-h-[100svh] flex-col border-t border-mk-line",
            div { class: "mk-wrap wrap flex h-full flex-1 flex-col justify-between gap-16 py-24",
                div {
                    h2 { class: "max-w-[16ch] text-4xl font-semibold leading-[1.05] tracking-[-0.03em] sm:text-5xl", "Review the build" }
                    p { class: "mt-5 max-w-[52ch] text-base leading-7 text-mk-muted",
                        "Open the probe prototype, then comment on any element in the preview sidebar. The tickets and the protocol fixtures are the contract."
                    }
                    a { href: "/probe", class: "btn mk-btn mk-btn-primary mt-8", "Open the probe" }
                    pre { class: "mt-10 overflow-x-auto rounded border border-mk-line bg-mk-surface py-4 font-code text-[12px] text-mk-text",
                        "$ machinista probe mk2 --displays"
                    }
                }
                div { class: "flex flex-col justify-between gap-6 border-t border-mk-line pt-6 sm:flex-row sm:items-center",
                    p { class: "font-code text-[11px] uppercase tracking-[0.14em] text-mk-muted",
                        {site::COPYRIGHT}
                    }
                    nav { "aria-label": "Footer", class: "flex gap-5 font-code text-[11px] uppercase tracking-[0.14em]",
                        a { href: "#home-overview", class: "link mk-link", "Top" }
                        a { href: "#home-roadmap", class: "link mk-link", "Roadmap" }
                        a { href: "#home-checklist", class: "link mk-link", "Checklist" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_offers_sign_out_only_to_a_signed_in_editor() {
        let editor = dioxus_ssr::render_element(rsx! {
            Header { manage: true, signed_in: true }
        });
        assert!(editor.contains(r#"action="/manage/sign-out""#), "{editor}");
        assert!(editor.contains(r#"id="manage-signout""#), "{editor}");
        assert!(editor.contains("Open the probe"), "{editor}");

        let public = dioxus_ssr::render_element(rsx! {
            Header { manage: false, signed_in: false }
        });
        assert!(public.contains("Open the probe"), "{public}");
        assert!(!public.contains("manage-signout"), "{public}");
        assert!(public.contains(r#"href="/probe""#), "{public}");

        let signed_out = dioxus_ssr::render_element(rsx! {
            Header { manage: true, signed_in: false }
        });
        assert!(!signed_out.contains("manage-signout"), "{signed_out}");
        assert!(signed_out.contains("Open the probe"), "{signed_out}");
    }

    #[cfg(feature = "preview")]
    #[test]
    fn the_header_renders_the_shared_four_page_menu_and_active_entry() {
        let html = dioxus_ssr::render_element(rsx! {
            Header { manage: false, signed_in: false, active: Some("library") }
        });
        assert_eq!(html.matches(r#"id="app-nav""#).count(), 1, "{html}");
        for (label, href) in [
            ("Dashboard", "/"),
            ("Manage", "/manage"),
            ("Library", "/library"),
            ("Probe", "/probe"),
        ] {
            assert!(
                html.contains(&format!(r#"href="{href}""#)),
                "{label}: {html}"
            );
            assert!(html.contains(&format!(">{label}</a>")), "{label}: {html}");
        }
        assert!(html.contains(r#"aria-current="page""#), "{html}");
    }

    #[test]
    fn the_page_chrome_publishes_the_current_page_context() {
        let home = dioxus_ssr::render_element(rsx! {
            PageChrome { manage: false, page: Some(site::DEFAULT_PAGE), div { "page" } }
        });
        assert!(home.contains(r#"data-page="home""#), "{home}");
        assert!(home.contains(r#"data-view="home""#), "{home}");

        let manage = dioxus_ssr::render_element(rsx! {
            PageChrome { manage: true, div { "page" } }
        });
        assert!(manage.contains(r#"data-page="""#), "{manage}");
        assert!(manage.contains(r#"data-view="manage""#), "{manage}");
    }

    #[test]
    fn the_manage_chrome_is_one_header_and_the_thin_footer() {
        let html = dioxus_ssr::render_element(rsx! {
            PageChrome { manage: true, div { id: "the-page", "page" } }
        });

        assert_eq!(html.matches(r#"id="app-header""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"id="home-footer""#).count(), 0, "{html}");
        assert!(!html.contains(r#"id="home-roadmap""#), "{html}");
        assert!(html.contains(site::COPYRIGHT), "{html}");
        assert!(html.contains(r#"id="the-page""#), "{html}");
    }

    #[test]
    fn the_public_chrome_keeps_the_dashboard_footer() {
        let html = dioxus_ssr::render_element(rsx! {
            PageChrome { manage: false, div { id: "the-page", "page" } }
        });

        assert_eq!(html.matches(r#"id="app-header""#).count(), 1, "{html}");
        assert!(html.contains(r#"id="home-footer""#), "{html}");
        assert!(html.contains("Open the probe"), "{html}");
        assert!(!html.contains("subscribe-form"), "{html}");
    }
}
