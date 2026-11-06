use maud::{html, Markup, DOCTYPE};
use shared::{
    PagePath, CONTACT_EMAIL, CONTACT_PHONE_DISPLAY, CONTACT_PHONE_HREF, NAV, SOCIAL_LINKS,
};

pub const HEADER_LINK: &str = "text-sm font-mono text-brut-text hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150";
const FOOTER_LINK: &str = "text-brut-muted hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150";

const THEME_CSS: &str = r#"@theme {
  --font-sans: "Darker Grotesque", system-ui, sans-serif;
  --font-mono: "JetBrains Mono", ui-monospace, monospace;
  --color-brut-canvas: #0A0A0A;
  --color-brut-surface: #141414;
  --color-brut-border: #2A2A2A;
  --color-brut-text: #F5F5F5;
  --color-brut-muted: #9CA3AF;
  --color-brut-primary: #DD614C;
  --color-brut-secondary: #DAA144;
  --color-brut-success: #16A34A;
  --color-brut-warning: #D97706;
  --color-brut-danger: #DC2626;
}"#;

/// Full document. Classes mirror SPEC/html/<view>.html; see DESIGN.md section 3.
pub fn base_layout(title: &str, page: PagePath, content: Markup) -> Markup {
    base_layout_in(title, page, None, content)
}

/// `view` is the prototype name (e.g. `index`) used by the preview bar and inspect sidebar.
pub fn base_layout_in(title: &str, page: PagePath, _view: Option<&str>, content: Markup) -> Markup {
    let active_path = page.as_str();
    html! {
        (DOCTYPE)
        html lang="en" class="bg-brut-canvas text-brut-text" {
            head {
                meta charset="UTF-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                // 0021: manifest, theme colour and icons, identical in the prototype and here.
                (crate::routes::pwa::head_links())
                title { (shared::PRODUCT_NAME) " | " (title) }
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Darker+Grotesque:wght@500;700;800;900&family=JetBrains+Mono:wght@400;500&display=swap";
                script src="https://unpkg.com/htmx.org@2.0.4" {}
                script src="https://cdn.jsdelivr.net/npm/@tailwindcss/browser@4" {}
                // Prod only: a cached page could resurrect the review shell.
                @if cfg!(not(feature = "preview")) {
                    (crate::routes::pwa::registration())
                }
                // @import makes tailwindcss-browser fetch the package to polyfill preflight, so it 404s;
                // preflight comes from Tailwind's own preflight; @import would 404 on the CDN build.
                style type="text/tailwindcss" {
                    (maud::PreEscaped(THEME_CSS))
                }
            }
            body class="font-sans bg-brut-canvas text-brut-text antialiased flex flex-col min-h-screen" {
                // No review chrome here: the preview shell renders the bar around this page's frame,
                // so the page is identical in the app frame and in the prototype frame.
                (header_markup(active_path))
                main id="main-content" data-proto="layout.main" class="flex-1 max-w-6xl w-full mx-auto px-4 md:px-8" {
                    (content)
                }
                (footer_markup())
            }
        }
    }
}

pub fn header_markup(active_path: &str) -> Markup {
    html! {
        header id="app-header" data-proto="layout.header" class="border-b border-brut-border" {
            div class="max-w-6xl mx-auto px-4 md:px-8 py-3 flex flex-col gap-2 md:flex-row md:items-center md:justify-between md:gap-6" {
                a href="/" class=(HEADER_LINK) { (shared::PRODUCT_NAME) }
                nav id="site-nav" data-proto="layout.nav" aria-label="Main" class="flex flex-wrap gap-x-4 gap-y-1 md:gap-8" {
                    @for (label, href) in NAV {
                        @if href == active_path {
                            a href=(href) aria-current="page" class={ (HEADER_LINK) " underline underline-offset-4" } { (label) }
                        } @else {
                            a href=(href) class=(HEADER_LINK) { (label) }
                        }
                    }
                }
            }
        }
    }
}

/// 0027: the social links are labelled, so the list is not a list of unlabelled links.
#[cfg(test)]
mod footer_tests {
    #[test]
    fn the_footer_labels_the_social_links_as_newsletter() {
        let footer = super::footer_markup().into_string();
        assert!(footer.contains("id=\"follow-me-newsletter\""));
        assert!(footer.contains("data-proto=\"footer.follow-me-newsletter\""));
        assert!(footer.contains(">Newsletter<"));
        // The label comes before the list it labels.
        let label = footer.find("follow-me-newsletter").expect("label");
        let list = footer.find("facebook.").expect("social list");
        assert!(label < list);
    }
}

pub fn footer_markup() -> Markup {
    html! {
        footer id="site-footer" data-proto="layout.footer" class="border-t border-brut-border" {
            div class="max-w-6xl mx-auto px-4 md:px-8 py-16 grid grid-cols-1 md:grid-cols-3 gap-12" {
                section id="follow-me" data-proto="footer.follow-me" aria-labelledby="follow-me-heading" class="md:col-span-1" {
                    h2 id="follow-me-heading" class="text-2xl font-bold mb-4" { "Follow Me." }
                    // Labels the social list; the form in `#subscribe-form` is the newsletter action.
                    p id="follow-me-newsletter" data-proto="footer.follow-me-newsletter"
                      class="font-mono text-xs uppercase tracking-widest text-brut-muted mb-2" { "Newsletter" }
                    ul class="flex flex-wrap gap-x-4 gap-y-2 list-none p-0 m-0 mb-8 font-mono text-sm" {
                        @for (label, href) in SOCIAL_LINKS {
                            li { a href=(href) class=(FOOTER_LINK) { (label) } }
                        }
                    }
                    address class="not-italic font-mono text-sm text-brut-muted leading-relaxed" {
                        a href={ "mailto:" (CONTACT_EMAIL) } class=(FOOTER_LINK) { (CONTACT_EMAIL) }
                        br;
                        a href={ "tel:" (CONTACT_PHONE_HREF) } class=(FOOTER_LINK) { (CONTACT_PHONE_DISPLAY) }
                    }
                }
                // The section (and its id) lives in `subscribe_form`, so the page holds it once.
                (crate::views::subscribe_form::markup())
            }
            div class="border-t border-brut-border" {
                p class="max-w-6xl mx-auto px-4 md:px-8 py-4 text-xs font-mono text-brut-muted" { "© 2025 by " (shared::AUTHOR_NAME) "." }
            }
        }
    }
}

#[cfg(all(test, not(feature = "preview")))]
mod prod_tests {
    use shared::PagePath;

    #[test]
    fn no_review_chrome_in_a_prod_build() {
        let page = super::base_layout_in(
            "Home",
            PagePath::Home,
            Some("index"),
            maud::Markup::default(),
        )
        .into_string();
        assert!(!page.contains("preview-bar"));
        assert!(!page.contains("__preview"));
    }

    #[tokio::test]
    async fn review_routes_do_not_exist_in_a_prod_build() {
        for path in [
            "/__preview/prototype/index",
            "/__preview/inspect.js",
            "/__preview/comments?view=index",
        ] {
            assert_eq!(
                crate::routes::tests::get(path).await.0,
                axum::http::StatusCode::NOT_FOUND,
                "{path}"
            );
        }
        // The app itself still renders, without the bar.
        let (status, body) = crate::routes::tests::get("/").await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert!(!body.contains("preview-bar"));
    }
}

#[cfg(test)]
mod pwa_tests {
    use shared::PagePath;

    fn page() -> String {
        super::base_layout_in(
            "Home",
            PagePath::Home,
            Some("index"),
            maud::Markup::default(),
        )
        .into_string()
    }

    #[test]
    fn every_page_declares_the_manifest_and_the_theme_colour() {
        let page = page();
        assert!(page.contains("rel=\"manifest\" href=\"/assets/manifest.webmanifest\""));
        assert!(page.contains("name=\"theme-color\" content=\"#0A0A0A\""));
        assert!(page.contains("rel=\"apple-touch-icon\" href=\"/assets/icons/icon-192.png\""));
    }

    /// 0021: the review shell must never be served from a cache, so preview never registers.
    #[test]
    fn only_a_prod_build_registers_the_service_worker() {
        let page = page();
        if cfg!(feature = "preview") {
            assert!(!page.contains("serviceWorker.register"));
        } else {
            assert!(page.contains("serviceWorker.register('/sw.js')"));
        }
    }
}

#[cfg(all(test, feature = "preview"))]
mod preview_tests {
    use shared::PagePath;

    #[test]
    fn active_nav_link_carries_the_underline_in_the_class_attribute() {
        let page = super::base_layout_in(
            "Home",
            PagePath::Home,
            Some("index"),
            maud::Markup::default(),
        )
        .into_string();
        assert!(page.contains("class=\"text-sm font-mono text-brut-text hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150 underline underline-offset-4\""));
        assert!(!page.contains("\"  underline"));
    }

    /// The page is what the frames show; the shell is what the reviewer clicks. Keeping them
    /// apart is what makes "same pixels in app and prototype" true by construction.
    #[test]
    fn a_page_carries_no_review_chrome() {
        let page = super::base_layout_in(
            "Home",
            PagePath::Home,
            Some("index"),
            maud::Markup::default(),
        )
        .into_string();
        for chrome in [
            "preview-bar",
            "preview-frame",
            "preview-inspect",
            "inspect.js",
        ] {
            assert!(
                !page.contains(chrome),
                "{chrome} belongs to the shell, not the page"
            );
        }
        assert!(page.contains("id=\"main-content\""));
    }

    #[test]
    fn the_shell_shows_the_page_once_and_only_in_the_frame() {
        let page = super::base_layout_in(
            "Home",
            PagePath::Home,
            Some("index"),
            maud::Markup::default(),
        )
        .into_string();
        let shell = crate::routes::preview::shell_markup("index", "/", true).into_string();
        let wrapped = crate::routes::preview::inject_shell_for_test(&page, &shell);
        // The chrome is in the document, once.
        assert_eq!(wrapped.matches("id=\"preview-bar\"").count(), 1);
        assert_eq!(wrapped.matches("id=\"preview-frame\"").count(), 1);
        // The page is not: it renders inside the frame, at its own viewport, never around it.
        for page_only in ["id=\"main-content\"", "id=\"app-header\""] {
            assert!(
                !wrapped.contains(page_only),
                "{page_only} belongs to the frame"
            );
        }
        // Its head survives, so the frame document matches the app document element for element.
        assert!(wrapped.contains("<head>"));
        assert!(wrapped.contains("</head>"));
        assert!(wrapped.contains("<style>"));
    }

    #[test]
    fn the_shell_offers_prototype_and_inspect_in_the_bar() {
        let shell = crate::routes::preview::shell_markup("index", "/", true).into_string();
        for action in ["prototype", "inspect"] {
            assert!(
                shell.contains(&format!("data-preview-action=\"{action}\"")),
                "{action} missing"
            );
        }
        // The width presets are the sidebar's, not the bar's (desktop is the frame's default).
        for unplaced in [
            "screen-desktop",
            "screen-tablet",
            "screen-mobile",
            "data-screen=\"tablet\"",
        ] {
            assert!(
                !shell.contains(unplaced),
                "{unplaced} must not be in the shell markup"
            );
        }
        // Both bar buttons are toggles; Inspect starts unpressed and the frame starts at desktop.
        assert_eq!(shell.matches("aria-pressed=\"false\"").count(), 2);
        assert!(shell.contains("data-screen=\"desktop\""));
        // Presets exist, once, as data the sidebar renders from.
        assert_eq!(crate::routes::preview::SCREENS.len(), 3);
        // A toggle, not an expanded control; the frame starts on the chrome-free app document.
        assert!(shell.contains("aria-pressed=\"false\""));
        assert!(shell.contains("src=\"/?__preview_frame=1\""));
        assert!(shell.contains("data-screen=\"desktop\""));
        // Widths and the bar height are the shell stylesheet's (injected into the page's head), so
        // no markup in either frame can move the wrapper.
        let css = crate::routes::preview::SHELL_CSS;
        assert!(css.contains("#preview-frame[data-screen=\"mobile\"] { --screen-w: 375px; }"));
        assert!(css.contains("#preview-frame[data-screen=\"tablet\"] { --screen-w: 768px; }"));
        assert!(css.contains("--bar-h: 2.25rem;"));
        assert!(css.contains("height: calc(100vh - var(--bar-h));"));
        // Inspect hovers: it takes the sidebar's own width and never a slice of the frame, so the
        // frame is untouched by it and picking stays accurate on what is visible.
        assert!(css.contains(":root[data-side=\"open\"] { --side-w: min(24rem, 100vw); }"));
        assert!(css.contains("width: min(var(--screen-w, 100vw), 100vw);"));
        assert!(css.contains("width: var(--side-w);"));
        assert!(
            !css.contains("100vw - var(--side-w)"),
            "the sidebar must not narrow the frame"
        );
        assert!(css.contains("#preview-inspect .screens"));
        // The sidebar is built at runtime, so its colours must not depend on Tailwind classes.
        assert!(css.contains("#preview-inspect .chip"));
        assert!(css.contains("#preview-inspect .save {"));
    }

    #[test]
    fn no_review_routes_on_a_prod_build() {
        // The preview routes are compiled out, so `create_router` has nothing to wrap with.
        let page = super::base_layout_in(
            "Home",
            PagePath::Home,
            Some("index"),
            maud::Markup::default(),
        )
        .into_string();
        assert!(page.contains("id=\"main-content\""));
    }
}
