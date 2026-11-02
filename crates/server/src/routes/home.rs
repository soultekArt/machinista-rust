use axum::{extract::Request, response::IntoResponse};
use maud::html;
use shared::{coming_soon_films, latest_films};

use crate::routes::render;
use crate::views::film_card::{coming_soon_card, released_card};
use crate::views::section_heading::section_heading;

const PAGE_TITLE: &str = "Documentary Filmmaker";

/// Prototype file the shell compares this page with (`SPEC/html/index.html`).
pub const PROTOTYPE_NAME: &str = "index";

pub async fn home_handler(req: Request) -> impl IntoResponse {
    render(&req, page, content)
}

fn page() -> maud::Markup {
    crate::views::layout::base_layout_in(PAGE_TITLE, "/", Some("index"), content())
}

fn content() -> maud::Markup {
    html! { (hero()) (latest_films_section()) (coming_soon_section()) }
}

fn hero() -> maud::Markup {
    html! {
        section id="home-hero" data-proto="home.hero" aria-labelledby="hero-name" class="relative mt-6 md:mt-8 border border-brut-border overflow-hidden" {
            img src="/assets/hero-dust-road.png" alt="Dusty road at dusk with long shadows across the asphalt" class="w-full h-64 md:h-[420px] object-cover opacity-90" width="160" height="90";
            div class="absolute inset-0 flex flex-col justify-center gap-2 px-6 md:px-10 bg-gradient-to-r from-brut-canvas/70 to-transparent" {
                h1 id="hero-name" class="text-4xl md:text-5xl font-extrabold tracking-tight" { (shared::PRODUCT_NAME) }
                p class="font-mono text-xs md:text-sm uppercase tracking-widest text-brut-muted" { (shared::PRODUCT_TAGLINE) }
            }
        }
    }
}

fn latest_films_section() -> maud::Markup {
    html! {
        section id="latest-films" data-proto="home.latest-films" aria-labelledby="latest-films-heading" class="py-16 md:py-24" {
            (section_heading("Six films / field work", "Latest Films", "latest-films-heading"))
            ul class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-4 list-none p-0 m-0" {
                @for film in latest_films() {
                    (released_card(&film.slug, &film.title, &film.poster, &film.alt))
                }
            }
        }
    }
}

fn coming_soon_section() -> maud::Markup {
    html! {
        section id="coming-soon" data-proto="home.coming-soon" aria-labelledby="coming-soon-heading" class="py-16 md:py-24 border-t border-brut-border" {
            (section_heading("In production / 2026", "Coming Soon", "coming-soon-heading"))
            ul class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-4 list-none p-0 m-0" {
                @for film in coming_soon_films() {
                    (coming_soon_card(&film.title, &film.poster, &film.alt, film.status.label()))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full_page() -> String {
        page().into_string()
    }

    #[test]
    fn every_prototype_id_is_present() {
        let page = full_page();
        for id in [
            "app-header",
            "site-nav",
            "main-content",
            "site-footer",
            "home-hero",
            "latest-films",
            "coming-soon",
            "follow-me",
            "subscribe-form",
        ] {
            assert!(page.contains(&format!("id=\"{id}\"")), "missing id {id}");
        }
    }

    /// 0026: the author's name is project identity, so it lives in `shared` and the page renders it.
    #[test]
    fn the_hero_renders_the_author_from_shared() {
        let page = full_page();
        assert_eq!(shared::AUTHOR_NAME, "Robert Banziziki");
        assert!(page.contains("Robert Banziziki"));
        assert!(
            !page.contains("Julián Martínez"),
            "the old name must be gone"
        );
    }

    /// 0026: identity lives in `shared` only - the footer renders it, and no old identity survives.
    #[test]
    fn the_footer_renders_the_shared_contact_and_no_old_identity() {
        let page = full_page();
        assert!(page.contains(&format!("mailto:{}", shared::CONTACT_EMAIL)));
        assert!(page.contains(&format!("tel:{}", shared::CONTACT_PHONE_HREF)));
        assert!(page.contains(shared::CONTACT_PHONE_DISPLAY));
        // The phone itself is unchanged fact; what must be gone is the demo's identity around it.
        for old in [
            "info@julianmartinez.film",
            "julianmartinez.films",
            "jmartinezfilms",
            "Julián Martínez",
        ] {
            assert!(!page.contains(old), "old identity left in the page: {old}");
        }
        // The values come from exactly one place: `shared`.
        let source = include_str!("../views/layout.rs");
        assert!(source.contains("CONTACT_EMAIL") && source.contains("CONTACT_PHONE_DISPLAY"));
        assert!(!source.contains("@") || !source.contains("mailto:info@"));
    }

    /// 0028: every released poster shows its caption on hover and on focus.
    #[test]
    fn released_posters_carry_a_caption_for_hover_and_focus() {
        let page = full_page();
        assert!(page.contains("data-proto=\"home.film-caption\""));
        assert!(page.contains("group-focus-within:opacity-100"));
        let cards = page.matches("data-proto=\"home.film-card\"").count();
        let captions = page.matches("data-proto=\"home.film-caption\"").count();
        assert!(
            captions > 0 && captions <= cards,
            "{captions} captions for {cards} cards"
        );
    }

    #[test]
    fn data_proto_markers_count() {
        let page = full_page();
        let cards = page.matches("data-proto=\"home.film-card\"").count();
        assert_eq!(cards, 9, "6 latest + 3 coming soon");
        for marker in [
            "layout.header",
            "layout.nav",
            "layout.main",
            "layout.footer",
            "footer.follow-me",
            "footer.follow-me-newsletter",
            "footer.subscribe",
            "home.hero",
            "home.latest-films",
            "home.coming-soon",
        ] {
            assert_eq!(
                page.matches(&format!("data-proto=\"{marker}\"")).count(),
                1,
                "{marker}"
            );
        }
    }

    #[test]
    fn nav_marks_the_active_page() {
        let page = full_page();
        assert!(page.contains("aria-current=\"page\""));
        assert_eq!(page.matches("aria-current=\"page\"").count(), 1);
    }

    #[test]
    fn document_title_matches_the_prototype() {
        // Snapshot of <title> in SPEC/html/index.html; drift means the prototype moved.
        assert!(full_page().contains("<title>Robert Banziziki | Documentary Filmmaker</title>"));
    }

    #[test]
    fn home_links_only_to_routes_that_exist() {
        // /films, /screenings and /contact were dropped (tickets 0013/0015): a link to them
        // would 404 in the preview.
        let page = full_page();
        for dead in ["/films", "/screenings", "/contact"] {
            assert!(
                !page.contains(&format!("href=\"{dead}")),
                "dead link {dead}"
            );
        }
        assert!(page.contains("href=\"/about\""));
    }

    #[tokio::test]
    async fn htmx_request_returns_fragment_only() {
        let response = crate::routes::create_router()
            .oneshot(
                axum::http::Request::builder()
                    .uri("/")
                    .header("hx-request", "true")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let body = http_body_util::BodyExt::collect(response.into_body())
            .await
            .unwrap()
            .to_bytes();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("id=\"home-hero\""));
        assert!(!body.contains("id=\"app-header\""));
    }

    use tower::ServiceExt;

    #[tokio::test]
    async fn full_page_load_includes_the_layout() {
        // The page document is what the frame loads; with the preview feature the shell wraps it.
        let (status, body) = crate::routes::tests::get("/?__preview_frame=1").await;
        assert_eq!(status, axum::http::StatusCode::OK);
        assert!(body.starts_with("<!DOCTYPE html>"));
        assert!(body.contains("id=\"site-footer\""));
        assert!(
            !body.contains("preview-bar"),
            "the frame document carries no chrome"
        );
    }
}
