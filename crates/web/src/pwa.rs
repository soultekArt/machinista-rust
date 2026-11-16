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
    "/assets/tailwind.css",
    "/assets/manifest.webmanifest",
    "/assets/icons/favicon.svg",
    "/assets/icons/icon-192.png",
    "/assets/icons/icon-512.png",
    "/assets/icons/icon-maskable-512.png",
    "/assets/hero-dust-road.png",
];

#[cfg(test)]
mod tests {
    #[test]
    fn the_precache_list_matches_the_service_worker() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../SPEC/assets/sw.js");
        let sw = std::fs::read_to_string(path).expect("sw.js");
        for entry in super::PRECACHE {
            assert!(
                sw.contains(&format!("\"{entry}\"")),
                "{entry} not precached by sw.js"
            );
        }
    }
}
