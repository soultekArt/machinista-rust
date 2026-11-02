use crate::routes::render;
use crate::views::layout::base_layout_in;
use axum::{extract::Request, response::IntoResponse};
use maud::html;
use shared::PagePath;

fn content() -> maud::Markup {
    html! {
        div class="space-y-4 py-16" {
            h1 class="text-2xl md:text-3xl font-bold text-brut-text" { "Dashboard" }
            div class="p-6 border-2 border-brut-border bg-brut-surface" {
                p class="text-sm font-mono text-brut-muted" { "PocketBase Integration Status: Connected" }
            }
        }
    }
}

/// The prototype the shell swaps to (`SPEC/html/dashboard.html`); every route names one.
pub const PROTOTYPE_NAME: &str = "dashboard";

/// The dashboard is the home page's working copy, so it keeps the Home nav entry current.
pub const PATH: PagePath = PagePath::Home;

pub async fn dashboard_handler(req: Request) -> impl IntoResponse {
    render(&req, page, content)
}

pub fn page() -> maud::Markup {
    base_layout_in("Dashboard", PATH, Some(PROTOTYPE_NAME), content())
}

#[cfg(all(test, feature = "preview"))]
mod preview_tests {
    /// Pinned `wrap_page` behaviour for `/dashboard`: the frame is the dashboard itself, and the
    /// bar offers no Prototype button until `SPEC/html/dashboard.html` exists.
    #[tokio::test]
    async fn the_shell_wraps_the_dashboard_without_a_prototype_toggle() {
        let (status, body) = crate::routes::tests::get("/dashboard").await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert_eq!(body.matches("id=\"preview-bar\"").count(), 1);
        assert!(
            body.contains("src=\"/dashboard?__preview_frame=1\""),
            "the frame must open the dashboard, not the home page"
        );
        assert!(body.contains("data-view=\"dashboard\""));
        assert!(!body.contains("data-preview-action=\"prototype\""));
    }
}

#[cfg(all(test, not(feature = "preview")))]
mod prod_tests {
    #[tokio::test]
    async fn the_dashboard_answers_without_the_wrapper() {
        let (status, body) = crate::routes::tests::get("/dashboard").await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert!(body.contains("id=\"main-content\""));
        assert!(!body.contains("preview-bar"));
    }
}
