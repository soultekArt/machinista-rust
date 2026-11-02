use axum::{extract::Request, response::IntoResponse};
use maud::html;
use shared::PagePath;

use crate::routes::render;

const PAGE_TITLE: &str = "About";

/// Prototype file the shell compares this page with (`SPEC/html/about.html`).
pub const PROTOTYPE_NAME: &str = "about";

pub const PATH: PagePath = PagePath::About;

pub async fn about_handler(req: Request) -> impl IntoResponse {
    render(&req, page, content)
}

pub fn page() -> maud::Markup {
    crate::views::layout::base_layout_in(PAGE_TITLE, PATH, Some(PROTOTYPE_NAME), content())
}

fn content() -> maud::Markup {
    html! {
        section id="about-hero" data-proto="about.hero" aria-labelledby="about-heading" class="py-16 md:py-24 border-b border-brut-border" {
            p class="font-mono text-xs uppercase tracking-widest text-brut-muted mb-2" { "About" }
            h1 id="about-heading" class="text-4xl md:text-5xl font-extrabold tracking-tight" { (shared::AUTHOR_NAME) }
            p class="mt-4 max-w-2xl text-brut-muted" { (shared::PRODUCT_TAGLINE) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_carries_its_own_ids_and_prototype_marker() {
        let page = page().into_string();
        for id in [
            "app-header",
            "site-nav",
            "main-content",
            "site-footer",
            "about-hero",
        ] {
            assert!(page.contains(&format!("id=\"{id}\"")), "missing id {id}");
        }
        assert_eq!(page.matches("data-proto=\"about.hero\"").count(), 1);
        assert!(page.contains("<title>Robert Banziziki | About</title>"));
    }

    /// The nav entry is the page's own, so the header marks About current and never Home.
    #[test]
    fn the_nav_marks_about_as_the_current_page() {
        let page = page().into_string();
        assert_eq!(page.matches("aria-current=\"page\"").count(), 1);
        let current = page.find("aria-current=\"page\"").expect("current link");
        let about = page.find("href=\"/about\"").expect("about link");
        assert!(
            current > about && current - about < 200,
            "the current link is the About one"
        );
    }

    #[tokio::test]
    async fn the_route_answers_in_both_modes() {
        use tower::ServiceExt;

        let response = crate::routes::create_router()
            .oneshot(
                axum::http::Request::builder()
                    .uri("/about?__preview_frame=1")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let body = http_body_util::BodyExt::collect(response.into_body())
            .await
            .unwrap()
            .to_bytes();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("id=\"about-hero\""));
        assert!(
            !body.contains("preview-bar"),
            "the frame document carries no chrome"
        );
    }
}
