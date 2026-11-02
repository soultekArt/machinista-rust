use maud::{html, Markup, DOCTYPE};
use shared::{CONTACT_EMAIL, CONTACT_PHONE_DISPLAY, CONTACT_PHONE_HREF, NAV, SOCIAL_LINKS};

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

/// Full document. Classes mirror SPEC/html/index.html; see DESIGN.md section 3.
pub fn base_layout(title: &str, active_path: &str, content: Markup) -> Markup {
    base_layout_in(title, active_path, None, content)
}

/// `view` is the prototype name (e.g. `index`) used by the preview bar and inspect sidebar.
pub fn base_layout_in(
    title: &str,
    active_path: &str,
    view: Option<&str>,
    content: Markup,
) -> Markup {
    base_layout_with_chrome(title, active_path, view, true, content)
}

/// `chrome = false` renders the page without the review bar (the Compare panel's implemented side).
pub fn base_layout_with_chrome(
    title: &str,
    active_path: &str,
    view: Option<&str>,
    chrome: bool,
    content: Markup,
) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" class="bg-brut-canvas text-brut-text" {
            head {
                meta charset="UTF-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                title { (shared::PRODUCT_NAME) " | " (title) }
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Darker+Grotesque:wght@500;700;800;900&family=JetBrains+Mono:wght@400;500&display=swap";
                script src="https://unpkg.com/htmx.org@2.0.4" {}
                script src="https://cdn.jsdelivr.net/npm/@tailwindcss/browser@4" {}
                // @import makes tailwindcss-browser fetch the package to polyfill preflight, so it 404s;
                // preflight comes from Tailwind's own preflight; @import would 404 on the CDN build.
                style type="text/tailwindcss" {
                    (maud::PreEscaped(THEME_CSS))
                }
            }
            body class="font-sans bg-brut-canvas text-brut-text antialiased flex flex-col min-h-screen" {
                @if chrome {
                    (preview_bar(view))
                }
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

pub fn footer_markup() -> Markup {
    html! {
        footer id="site-footer" data-proto="layout.footer" class="border-t border-brut-border" {
            div class="max-w-6xl mx-auto px-4 md:px-8 py-16 grid grid-cols-1 md:grid-cols-3 gap-12" {
                section id="follow-me" data-proto="footer.follow-me" aria-labelledby="follow-me-heading" class="md:col-span-1" {
                    h2 id="follow-me-heading" class="text-2xl font-bold mb-4" { "Follow Me." }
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
                section id="subscribe-form" aria-labelledby="subscribe-heading" class="md:col-span-2" {
                    (crate::views::subscribe_form::markup())
                }
            }
            div class="border-t border-brut-border" {
                p class="max-w-6xl mx-auto px-4 md:px-8 py-4 text-xs font-mono text-brut-muted" { "© 2025 by Julián Martínez." }
            }
        }
    }
}

#[cfg(feature = "preview")]
fn preview_bar(view: Option<&str>) -> Markup {
    view.map(crate::routes::preview::bar_markup)
        .unwrap_or_default()
}

#[cfg(not(feature = "preview"))]
fn preview_bar(_view: Option<&str>) -> Markup {
    Markup::default()
}

#[cfg(all(test, not(feature = "preview")))]
mod prod_tests {
    #[test]
    fn no_review_chrome_in_a_prod_build() {
        let page = super::base_layout_in("Home", "/", Some("index"), maud::Markup::default())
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

#[cfg(all(test, feature = "preview"))]
mod preview_tests {
    #[test]
    fn active_nav_link_carries_the_underline_in_the_class_attribute() {
        let page = super::base_layout_in("Home", "/", Some("index"), maud::Markup::default())
            .into_string();
        assert!(page.contains("class=\"text-sm font-mono text-brut-text hover:text-brut-primary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary transition-colors duration-150 underline underline-offset-4\""));
        assert!(!page.contains("\"  underline"));
    }

    #[test]
    fn preview_bar_offers_compare_both() {
        let page = super::base_layout_in("Home", "/", Some("index"), maud::Markup::default())
            .into_string();
        assert!(page.contains("id=\"preview-compare\""));
        assert!(page.contains("data-preview-action=\"compare\""));
        assert!(
            page.contains("id=\"preview-prototype\" title=\"HTML prototype\" data-view=\"index\"")
        );
        assert!(page.contains("sandbox=\"allow-scripts allow-same-origin allow-forms\""));
    }

    #[test]
    fn preview_bar_is_rendered_when_a_view_is_named() {
        let page = super::base_layout_in("Home", "/", Some("index"), maud::Markup::default())
            .into_string();
        assert!(page.contains("id=\"preview-bar\""));
        assert!(page.contains("/__preview/inspect.js"));
        assert!(page.contains("data-view=\"index\""));
    }

    #[test]
    fn pages_without_a_prototype_get_no_bar() {
        let page = super::base_layout_in("Dashboard", "/dashboard", None, maud::Markup::default())
            .into_string();
        assert!(!page.contains("preview-bar"));
    }
}
