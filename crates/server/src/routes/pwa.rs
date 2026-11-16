//! PWA baseline (ticket 0021): the head every page declares, and the service worker registration
//! that exists only in a build without review tooling, so preview chrome can never be cached.

use maud::{html, Markup};

/// Canvas token of DESIGN.md section 2: the browser paints the OS chrome with it.
pub const THEME_COLOR: &str = "#0A0A0A";

pub const MANIFEST_HREF: &str = "/assets/manifest.webmanifest";
pub const ICON_192: &str = "/assets/icons/icon-192.png";

/// Static files the service worker precaches. Mirrors `PRECACHE` in `SPEC/assets/sw.js`; a test
/// keeps the two lists equal, because the ticket's point is that the cache is one contract.
pub const PRECACHE: [&str; 6] = [
    "/assets/manifest.webmanifest",
    "/assets/icons/favicon.svg",
    "/assets/icons/icon-192.png",
    "/assets/icons/icon-512.png",
    "/assets/icons/icon-maskable-512.png",
    "/assets/hero-dust-road.png",
];

const MANIFEST: &str = include_str!("../../../../SPEC/assets/manifest.webmanifest");
const SERVICE_WORKER: &str = include_str!("../../../../SPEC/assets/sw.js");

/// The compiled-in copy of the prototype's files: the image ships `SPEC/assets` too, but serving
/// these from the binary means the manifest is correct even if a deploy forgets the assets dir.
/// Both are `include_str!`d into every build, so review-only route names must stay out of them
/// (`scripts/prod-smoke.sh` fails if `__preview` shows up in a prod binary).
pub fn manifest() -> &'static str {
    MANIFEST
}

pub fn service_worker() -> &'static str {
    SERVICE_WORKER
}

/// Head links every page carries: manifest, theme colour and icons.
pub fn head_links() -> Markup {
    html! {
        meta name="theme-color" content=(THEME_COLOR);
        link rel="manifest" href=(MANIFEST_HREF);
        link rel="icon" href="/assets/icons/favicon.svg" type="image/svg+xml";
        link rel="apple-touch-icon" href=(ICON_192);
    }
}

/// Service worker registration. Prod only: the review shell is never served from a cache.
pub fn registration() -> Markup {
    html! {
        script {
            (maud::PreEscaped(""))
            "if ('serviceWorker' in navigator) {"
            " window.addEventListener('load', function () {"
            " navigator.serviceWorker.register('/sw.js').catch(function () {});"
            " });"
            "}"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_worker_precaches_exactly_the_routes_precache_list() {
        let list = SERVICE_WORKER
            .split("const PRECACHE = [")
            .nth(1)
            .and_then(|rest| rest.split(']').next())
            .expect("PRECACHE in sw.js");
        let files: Vec<&str> = list
            .split(',')
            .filter_map(|item| {
                let trimmed = item.trim();
                trimmed.strip_prefix('"')?.strip_suffix('"')
            })
            .collect();
        assert_eq!(files, PRECACHE);
        // The cache is versioned, and documents are excluded: only `/assets/` and CDN origins.
        assert!(SERVICE_WORKER.contains("const CACHE = \"web-app-v1\""));
        assert!(SERVICE_WORKER.contains("url.pathname.startsWith(\"/assets/\")"));
        // The comment above the fetch listener names `/__preview`; the code must not route it.
        let code: String = SERVICE_WORKER
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!code.contains("__preview"));
    }

    #[test]
    fn the_manifest_names_the_shared_product_and_its_icons() {
        let manifest: serde_json::Value = serde_json::from_str(manifest()).expect("manifest JSON");
        assert_eq!(manifest["short_name"], shared::PWA_SHORT_NAME);
        assert_eq!(manifest["description"], shared::PWA_DESCRIPTION);
        assert_eq!(manifest["theme_color"], THEME_COLOR);
        assert_eq!(manifest["start_url"], "/");
        let icons = manifest["icons"].as_array().expect("icons");
        for size in ["192x192", "512x512"] {
            assert!(
                icons
                    .iter()
                    .any(|icon| icon["sizes"] == size && icon["purpose"] == "any"),
                "missing {size} icon"
            );
        }
        assert!(icons.iter().any(|icon| icon["purpose"] == "maskable"));
        // Every icon is a file the app actually serves.
        for icon in icons {
            // `/assets/...` is the URL; on disk that is `SPEC/assets/...` from the repo root.
            let path = icon["src"].as_str().expect("src");
            assert!(path.starts_with("/assets/"), "{path} must be under /assets");
            let file = format!("{}/../../SPEC{}", env!("CARGO_MANIFEST_DIR"), path);
            assert!(std::path::Path::new(&file).is_file(), "{path} is missing");
        }
        assert!(std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../SPEC/assets/sw.js"
        ))
        .is_file());
    }

    /// The route contract, without a server: `/assets` is a file server, so what it answers for
    /// the manifest is the file system's MIME type. Pinned here because a wrong type makes browsers
    /// ignore the manifest entirely.
    #[tokio::test]
    async fn the_manifest_is_served_as_manifest_json() {
        use axum::body::Body;
        use tower::ServiceExt;
        // Not cwd-relative like the runtime: the test's cwd is not guaranteed to be the repo root.
        let assets = concat!(env!("CARGO_MANIFEST_DIR"), "/../../SPEC/assets");
        let app = axum::Router::new()
            .nest_service("/assets", tower_http::services::ServeDir::new(assets));
        let response = app
            .oneshot(
                axum::http::Request::builder()
                    .uri("/assets/manifest.webmanifest")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        assert_eq!(
            status,
            axum::http::StatusCode::OK,
            "assets at {assets}, cwd {:?}",
            std::env::current_dir()
        );
        assert_eq!(
            response.headers()["content-type"],
            "application/manifest+json"
        );
    }

    #[test]
    fn the_head_declares_the_manifest_and_a_theme_colour() {
        let head = head_links().into_string();
        assert!(head.contains(&format!("rel=\"manifest\" href=\"{MANIFEST_HREF}\"")));
        assert!(head.contains(&format!("name=\"theme-color\" content=\"{THEME_COLOR}\"")));
        assert!(head.contains(&format!("rel=\"apple-touch-icon\" href=\"{ICON_192}\"")));
    }

    #[test]
    fn registration_is_a_script_a_csp_configurator_can_recognise() {
        let script = registration().into_string();
        assert!(script.contains("serviceWorker.register('/sw.js')"));
        // `PreUpdate` keeps Maud from escaping the registration body.
        assert!(script.contains("navigator.serviceWorker.register"));
    }
}
