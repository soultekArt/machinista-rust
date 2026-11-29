//! The content read service (tickets 0057/0061): PocketBase rows merged with the registry's static
//! fallbacks, behind a short cache. The merge is pure so it is testable without PocketBase.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use shared::site::{field, Page};

/// Saved content changes rarely and the page must stay fast; a save invalidates the cache.
pub const CACHE_TTL: Duration = Duration::from_secs(30);

/// A saved row as PocketBase returns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub key: String,
    pub value: String,
    pub asset: String,
    pub updated: String,
}

pub use shared::content::{Content, Value};

/// `/content/media/<page>/<key>?v=<version>`: one URL per saved image, versioned so a save busts
/// both the browser and the app's cache.
pub fn media_url(page: Page, key: &str, updated: &str) -> String {
    let version: String = updated
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    format!("/content/media/{}/{}?v={version}", page.key(), key)
}

/// Fold PocketBase rows into the registry. An absent, blank or unknown row changes nothing; an
/// image row without an uploaded file is ignored; a known image row becomes its media URL.
pub fn merge(page: Page, rows: &[Row]) -> Content {
    let mut content = shared::site::content();
    for row in rows {
        let Some(definition) = field(&row.key) else {
            continue;
        };
        if definition.page != page.key() {
            continue;
        }
        if let Some(options) = definition.kind.background_options() {
            let value = row.value.trim();
            if value == "image" {
                if !row.asset.is_empty() {
                    content.insert(
                        definition.key,
                        Value::Text(format!(
                            "image:{}",
                            media_url(page, definition.key, &row.asset)
                        )),
                    );
                }
                continue;
            }
            if options.iter().any(|option| option.value == value) {
                content.insert(definition.key, Value::Text(value.to_string()));
            }
            continue;
        }
        if definition.kind.is_image() {
            if !row.asset.is_empty() {
                content.insert(
                    definition.key,
                    Value::Media(media_url(page, definition.key, &row.asset)),
                );
            }
            continue;
        }
        let value = row.value.trim();
        if !value.is_empty() {
            content.insert(definition.key, Value::Text(value.to_string()));
        }
    }
    content
}

/// One page's cache entry: a resolved content and the instant it was read.
#[derive(Debug)]
pub struct Cache {
    ttl: Duration,
    entry: Option<(Instant, Content)>,
}

impl Cache {
    pub fn new(ttl: Duration) -> Self {
        Self { ttl, entry: None }
    }

    pub fn get(&mut self, now: Instant) -> Option<Content> {
        match &self.entry {
            Some((at, content)) if now.duration_since(*at) < self.ttl => Some(content.clone()),
            Some(_) => {
                self.entry = None;
                None
            }
            None => None,
        }
    }

    pub fn put(&mut self, now: Instant, content: Content) {
        self.entry = Some((now, content));
    }

    pub fn invalidate(&mut self) {
        self.entry = None;
    }
}

static CACHE: std::sync::OnceLock<tokio::sync::Mutex<HashMap<&'static str, Cache>>> =
    std::sync::OnceLock::new();

/// The SSR path cannot await: one blocking read per page, cached like the async one.
static BLOCKING_CACHE: std::sync::OnceLock<std::sync::Mutex<HashMap<&'static str, Cache>>> =
    std::sync::OnceLock::new();

fn blocking_cache() -> &'static std::sync::Mutex<HashMap<&'static str, Cache>> {
    BLOCKING_CACHE.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

/// The page's content for a server render, read synchronously (ureq) so the HTML carries the saved
/// values; the client hydrates from the same JSON (no suspense, no flash).
#[cfg(feature = "server")]
pub fn content_blocking(page: Page) -> Content {
    let now = Instant::now();
    if let Ok(mut guard) = blocking_cache().lock() {
        let entry = guard
            .entry(page.key())
            .or_insert_with(|| Cache::new(CACHE_TTL));
        if let Some(hit) = entry.get(now) {
            return hit;
        }
    }
    let resolved = match fetch_rows_blocking(page) {
        Ok(rows) => merge(page, &rows),
        Err(err) => {
            tracing::warn!("content (ssr): page {} unavailable: {err}", page.key());
            merge(page, &[])
        }
    };
    if let Ok(mut guard) = blocking_cache().lock() {
        guard
            .entry(page.key())
            .or_insert_with(|| Cache::new(CACHE_TTL))
            .put(Instant::now(), resolved.clone());
    }
    resolved
}

#[cfg(feature = "server")]
fn fetch_rows_blocking(page: Page) -> Result<Vec<Row>, String> {
    let base =
        std::env::var("POCKETBASE_URL").unwrap_or_else(|_| "http://127.0.0.1:8090".to_string());
    let url = format!(
        "{base}/api/collections/page_content/records?perPage=200&skipTotal=1&filter=page%3D%27{}%27",
        page.key()
    );
    let body: serde_json::Value = ureq::get(&url)
        .call()
        .map_err(|err| err.to_string())?
        .into_json()
        .map_err(|err| err.to_string())?;
    let items = body
        .get("items")
        .and_then(|items| items.as_array())
        .cloned()
        .unwrap_or_default();
    Ok(items.iter().filter_map(row_from).collect())
}

fn cache() -> &'static tokio::sync::Mutex<HashMap<&'static str, Cache>> {
    CACHE.get_or_init(|| tokio::sync::Mutex::new(HashMap::new()))
}

/// The page's content, from the cache or PocketBase. A PocketBase failure is a log line and the
/// static fallbacks: the page never half-fills and never errors.
pub async fn content(page: Page) -> Content {
    let now = Instant::now();
    {
        let mut guard = cache().lock().await;
        let entry = guard
            .entry(page.key())
            .or_insert_with(|| Cache::new(CACHE_TTL));
        if let Some(hit) = entry.get(now) {
            return hit;
        }
    }

    let resolved = match fetch_rows(page).await {
        Ok(rows) => merge(page, &rows),
        Err(err) => {
            tracing::warn!("content: page {} unavailable: {err}", page.key());
            merge(page, &[])
        }
    };

    cache()
        .lock()
        .await
        .entry(page.key())
        .or_insert_with(|| Cache::new(CACHE_TTL))
        .put(Instant::now(), resolved.clone());
    resolved
}

/// Drop every page's cache after a save.
pub async fn invalidate() {
    let mut guard = cache().lock().await;
    for entry in guard.values_mut() {
        entry.invalidate();
    }
    if let Ok(mut guard) = blocking_cache().lock() {
        for entry in guard.values_mut() {
            entry.invalidate();
        }
    }
}

async fn fetch_rows(page: Page) -> Result<Vec<Row>, String> {
    let base =
        std::env::var("POCKETBASE_URL").unwrap_or_else(|_| "http://127.0.0.1:8090".to_string());
    let response = reqwest::Client::new()
        .get(format!("{base}/api/collections/page_content/records"))
        .query(&[
            ("filter", format!("page='{}'", page.key())),
            ("perPage", "200".to_string()),
            ("skipTotal", "1".to_string()),
        ])
        .send()
        .await
        .map_err(|err| err.to_string())?;
    if !response.status().is_success() {
        return Err(format!("pocketbase answered {}", response.status()));
    }
    let body: serde_json::Value = response.json().await.map_err(|err| err.to_string())?;
    let items = body
        .get("items")
        .and_then(|items| items.as_array())
        .cloned()
        .unwrap_or_default();
    Ok(items.iter().filter_map(row_from).collect())
}

fn row_from(item: &serde_json::Value) -> Option<Row> {
    Some(Row {
        key: item.get("key")?.as_str()?.to_string(),
        value: item
            .get("value")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_string(),
        asset: item
            .get("asset")
            .and_then(|asset| asset.as_str())
            .unwrap_or_default()
            .to_string(),
        updated: item
            .get("updated")
            .and_then(|updated| updated.as_str())
            .unwrap_or_default()
            .to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::site::Page;
    use std::time::{Duration, Instant};

    fn row(key: &str, value: &str, asset: &str, updated: &str) -> Row {
        Row {
            key: key.to_string(),
            value: value.to_string(),
            asset: asset.to_string(),
            updated: updated.to_string(),
        }
    }

    #[test]
    fn a_missing_or_empty_row_keeps_the_static_default() {
        let empty = merge(Page::Home, &[]);
        assert_eq!(
            empty.image("card.image"),
            "/static/soultek/card-the-dancer.png"
        );
        assert!(empty.is_default("hero.title"));

        let blank = merge(Page::Home, &[row("hero.title", "   ", "", "")]);
        assert_eq!(
            blank.text("hero.title"),
            shared::site::default_for("hero.title").unwrap()
        );
        assert!(blank.is_default("hero.title"));
    }

    #[test]
    fn a_saved_row_overrides_the_default() {
        let content = merge(
            Page::Home,
            &[row(
                "hero.title",
                "ImMoRtAL MemORIES (live)",
                "",
                "2026-11-17 10:00:00.000Z",
            )],
        );
        assert_eq!(content.text("hero.title"), "ImMoRtAL MemORIES (live)");
        assert!(!content.is_default("hero.title"));
        // The trimmed value is what the page renders.
        let padded = merge(Page::Home, &[row("hero.title", "  Live  ", "", "")]);
        assert_eq!(padded.text("hero.title"), "Live");
    }

    #[test]
    fn an_image_row_becomes_a_versioned_media_url() {
        let content = merge(
            Page::Home,
            &[row(
                "card.image",
                "",
                "card-the-dancer-abc.png",
                "2026-11-17 10:00:00.000Z",
            )],
        );
        assert_eq!(
            content.image("card.image"),
            "/content/media/home/card.image?v=cardthedancerabcpng"
        );
    }

    #[test]
    fn a_background_row_resolves_its_mode_and_image_url() {
        let shader = merge(
            Page::Home,
            &[row("hero.background", " shader:sand ", "", "")],
        );
        assert_eq!(shader.text("hero.background"), "shader:sand");
        assert!(!shader.is_default("hero.background"));

        let colour = merge(
            Page::Home,
            &[row("hero.background", "color:surface", "", "")],
        );
        assert_eq!(colour.text("hero.background"), "color:surface");

        let image = merge(
            Page::Home,
            &[row(
                "hero.background",
                "image",
                "bg-abc.webp",
                "2026-11-29 10:00:00.000Z",
            )],
        );
        assert_eq!(
            image.text("hero.background"),
            "image:/content/media/home/hero.background?v=bgabcwebp"
        );

        // An image without an upload, and a value that is no longer an option, keep the default.
        for rows in [
            vec![row("hero.background", "image", "", "")],
            vec![row("hero.background", "shader:gone", "", "")],
        ] {
            let content = merge(Page::Home, &rows);
            assert_eq!(
                content.text("hero.background"),
                shared::site::default_for("hero.background").unwrap()
            );
            assert!(content.is_default("hero.background"));
        }
    }

    #[test]
    fn unknown_keys_are_ignored() {
        let content = merge(
            Page::Home,
            &[
                row("nope", "x", "", ""),
                row("hero.title", "ok", "", ""),
                row("card.alt", "", "", ""),
            ],
        );
        assert_eq!(content.text("hero.title"), "ok");
        assert_eq!(content.text("nope"), "");
        assert_eq!(
            content.text("card.alt"),
            shared::site::default_for("card.alt").unwrap()
        );
    }

    #[test]
    fn the_cache_expires_and_invalidates() {
        let mut cache = Cache::new(Duration::from_secs(30));
        let t0 = Instant::now();
        assert!(cache.get(t0).is_none());

        cache.put(t0, merge(Page::Home, &[row("hero.title", "Live", "", "")]));
        let hit = cache.get(t0 + Duration::from_secs(29)).expect("within ttl");
        assert_eq!(hit.text("hero.title"), "Live");
        assert!(cache.get(t0 + Duration::from_secs(30)).is_none());

        cache.put(t0, merge(Page::Home, &[row("hero.title", "Live", "", "")]));
        cache.invalidate();
        assert!(cache.get(t0).is_none());
    }
}
