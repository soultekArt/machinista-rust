//! The PWA bits the app shares with the prototype: the service worker is served at `/sw.js` and
//! only a build without review tooling registers it (0021).

/// Registered only when the `preview` feature is off; see `app.rs`.
#[cfg(not(feature = "preview"))]
pub const REGISTER_JS: &str =
    "if ('serviceWorker' in navigator) navigator.serviceWorker.register('/sw.js');";

/// Static files the service worker precaches. Mirrors `PRECACHE` in `SPEC/assets/sw.js`; a test
/// keeps the two equal, so a new asset cannot ship un-precached.
#[cfg(test)]
pub const PRECACHE: &[&str] = &[
    "/static/tailwind.css",
    "/static/motion.css",
    "/static/manifest.webmanifest",
    "/static/icons/favicon.svg",
    "/static/icons/icon-192.png",
    "/static/icons/icon-512.png",
    "/static/icons/icon-maskable-512.png",
    "/static/probe/mk2-left.png",
    "/static/probe/mk2-right.png",
    "/static/probe/mk3-left.png",
];

#[cfg(test)]
mod tests {
    use super::*;
    use shared::site;

    fn asset_path(entry: &str) -> String {
        format!(
            "{}/../../SPEC/assets/{}",
            env!("CARGO_MANIFEST_DIR"),
            entry.trim_start_matches("/static/")
        )
    }

    fn worker_entries() -> Vec<String> {
        let path = asset_path("/static/sw.js");
        let sw = std::fs::read_to_string(path).expect("sw.js");
        let list = sw
            .split("const PRECACHE = [")
            .nth(1)
            .expect("PRECACHE list")
            .split("];")
            .next()
            .expect("closed list");
        list.split('"')
            .enumerate()
            .filter(|(index, _)| index % 2 == 1)
            .map(|(_, entry)| entry.to_string())
            .collect()
    }

    #[test]
    fn the_precache_list_matches_the_service_worker_exactly() {
        assert_eq!(worker_entries(), PRECACHE);
    }

    #[test]
    fn every_precached_file_exists() {
        for entry in PRECACHE {
            assert!(
                std::path::Path::new(&asset_path(entry)).is_file(),
                "{entry} is precached but missing"
            );
        }
    }

    #[test]
    fn the_manifest_carries_the_application_identity() {
        let path = asset_path("/static/manifest.webmanifest");
        let manifest: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).expect("manifest")).expect("json");
        assert_eq!(manifest["name"], site::PWA_NAME);
        assert_eq!(manifest["short_name"], site::PWA_SHORT_NAME);
        assert_eq!(manifest["description"], site::PWA_DESCRIPTION);
        assert_eq!(manifest["theme_color"], site::THEME_COLOR);
        assert_eq!(manifest["background_color"], site::THEME_COLOR);
    }
}
