use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: String,
    pub username: String,
    pub email: String,
}

/// Which set of runtime features the server exposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppMode {
    Preview,
    Prod,
}

impl AppMode {
    pub const DEFAULT: AppMode = AppMode::Prod;
    /// Modes the caller's build can run in; the server crate declares `preview`.
    pub const fn compiled_in(preview: bool) -> &'static [AppMode] {
        if preview {
            &[AppMode::Preview, AppMode::Prod]
        } else {
            &[AppMode::Prod]
        }
    }

    pub fn parse(value: &str) -> Result<AppMode, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "preview" => Ok(AppMode::Preview),
            "prod" | "production" => Ok(AppMode::Prod),
            other => Err(format!(
                "unknown APP_MODE `{other}`, expected `preview` or `prod`"
            )),
        }
    }

    /// Refuses preview in a binary built without the `preview` feature.
    pub fn for_binary(value: &str, preview: bool) -> Result<AppMode, String> {
        let mode = AppMode::parse(value)?;
        if Self::compiled_in(preview).contains(&mode) {
            Ok(mode)
        } else {
            Err(format!(
                "APP_MODE `{value}` needs a build with --features preview"
            ))
        }
    }

    pub fn from_env(preview: bool) -> Result<AppMode, String> {
        match std::env::var("APP_MODE") {
            Ok(value) => AppMode::for_binary(&value, preview),
            Err(_) => Ok(AppMode::DEFAULT),
        }
    }
}

/// Review-comment statuses. Keys are what PocketBase stores (no dashes in 0.40 select keys);
/// `label` is what a human sees.
pub const COMMENT_STATUSES: [(&str, &str); 7] = [
    ("open", "Open"),
    ("in_progress", "In progress"),
    ("prototype_ready", "Prototype ready"),
    ("implemented", "Implemented"),
    ("validated", "Validated"),
    ("wontfix", "Won't fix"),
    // Handled: hidden from every sidebar scope; the record stays with its run key, read from
    // SPEC/archive by that run's ticket.
    ("archived", "Archived"),
];

/// Review runs, oldest first. A run is one implementation pass; comments carry its key and the
/// sidebar only shows the current one. Bump the last entry and add a migration-free record
/// range when a new pass starts (`scripts/dev-stack.sh` does not touch records).
pub const REVIEW_RUNS: [(&str, &str); 1] = [("r001", "First run")];

/// The run the sidebar shows.
pub fn current_run() -> &'static str {
    REVIEW_RUNS[REVIEW_RUNS.len() - 1].0
}

pub fn run_label(key: &str) -> &str {
    REVIEW_RUNS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, label)| *label)
        .unwrap_or(key)
}

pub fn comment_status_label(key: &str) -> &str {
    COMMENT_STATUSES
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, label)| *label)
        .unwrap_or(key)
}

/// A film shown on the home page. `slug` is the film's stable key: it names its poster in
/// `SPEC/assets/posters/` and stays the same if the title changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilmSummary {
    pub slug: String,
    pub title: String,
    pub poster: String,
    pub alt: String,
    pub status: FilmStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FilmStatus {
    Released,
    InProduction,
    PostProduction,
    Premiere,
}

impl FilmStatus {
    /// Label shown over coming-soon posters.
    pub fn label(self) -> &'static str {
        match self {
            FilmStatus::Released => "Released",
            FilmStatus::InProduction => "In production",
            FilmStatus::PostProduction => "Post-production",
            FilmStatus::Premiere => "Premiere autumn 2026",
        }
    }
}

pub fn latest_films() -> Vec<FilmSummary> {
    [
        (
            "meet-meat",
            "Meet Meat",
            "A cow looking at camera on a pale ground",
        ),
        ("pray-for-peace", "Pray for Peace", "Pray for Peace poster"),
        ("a-star-is-gone", "A Star Is Gone", "A Star Is Gone poster"),
        ("the-new-wetoo", "The New #wetoo", "The New #wetoo poster"),
        (
            "when-in-doubt",
            "When in Doubt",
            "An aerial view of abandoned cars",
        ),
        (
            "they-are-watching",
            "They Are Watching You",
            "A surveillance camera on a wall",
        ),
    ]
    .into_iter()
    .map(|(slug, title, alt)| FilmSummary {
        slug: slug.to_string(),
        title: title.to_string(),
        poster: format!("posters/{slug}.png"),
        alt: alt.to_string(),
        status: FilmStatus::Released,
    })
    .collect()
}

pub fn coming_soon_films() -> Vec<FilmSummary> {
    [
        (
            "we-are-here",
            "We Are Here",
            "A child with open arms under a blue sky",
            FilmStatus::Premiere,
        ),
        (
            "love-story",
            "Bilingual Love Story",
            "Bilingual Love Story poster",
            FilmStatus::PostProduction,
        ),
        (
            "the-after-life",
            "The After Life",
            "An empty football goal in a pale field",
            FilmStatus::InProduction,
        ),
    ]
    .into_iter()
    .map(|(slug, title, alt, status)| FilmSummary {
        slug: slug.to_string(),
        title: title.to_string(),
        poster: format!("posters/{slug}.png"),
        alt: alt.to_string(),
        status,
    })
    .collect()
}

/// The author's identity, in one place: hero, header, title, copyright and the footer contact all
/// read these (review ticket 0026). Change the author by editing this block, nothing else.
pub const AUTHOR_NAME: &str = "Robert Banziziki";
pub const PRODUCT_NAME: &str = AUTHOR_NAME;
pub const PRODUCT_TAGLINE: &str = "Documentary Filmmaker";
/// Footer contact. Display/href pairs: the phone is written the way it is dialled and the way it is
/// read (`tel:` takes digits only).
pub const CONTACT_EMAIL: &str = "soul.tek.music@gmail.com";
pub const CONTACT_PHONE_DISPLAY: &str = "+33 6 12 34 56 78";
pub const CONTACT_PHONE_HREF: &str = "+33612345678";

/// Social profiles: the author's own accounts, not the demo's (review ticket 0026).
pub const SOCIAL_LINKS: [(&str, &str); 5] = [
    ("facebook.", "https://facebook.com/robertbanziziki"),
    ("youtube.", "https://youtube.com/@robertbanziziki"),
    ("vimeo.", "https://vimeo.com/robertbanziziki"),
    ("instagram.", "https://instagram.com/robertbanziziki"),
    ("twitter.", "https://twitter.com/robertbanziziki"),
];

/// Nav entries as (label, path).
pub const NAV: [(&str, &str); 2] = [("Home", "/"), ("About", "/about")];

/// Paths a page can be, so a handler and its nav entry cannot drift apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PagePath {
    Home,
    About,
}

impl PagePath {
    pub const fn as_str(self) -> &'static str {
        match self {
            PagePath::Home => "/",
            PagePath::About => "/about",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_collections_match_the_prototype() {
        let latest: Vec<_> = latest_films().into_iter().map(|f| f.slug).collect();
        assert_eq!(latest.len(), 6);
        assert_eq!(latest[2], "a-star-is-gone");
        let soon: Vec<_> = coming_soon_films().into_iter().map(|f| f.status).collect();
        assert_eq!(
            soon,
            vec![
                FilmStatus::Premiere,
                FilmStatus::PostProduction,
                FilmStatus::InProduction
            ]
        );
    }

    #[test]
    fn poster_paths_are_relative_to_the_assets_dir() {
        assert!(latest_films()
            .iter()
            .all(|f| f.poster.starts_with("posters/") && f.poster.ends_with(".png")));
    }

    #[test]
    fn app_mode_parses_and_rejects_unknown_values() {
        assert_eq!(AppMode::parse("preview"), Ok(AppMode::Preview));
        assert_eq!(AppMode::parse(" PROD "), Ok(AppMode::Prod));
        assert!(AppMode::parse("staging").is_err());
    }

    #[test]
    fn preview_is_refused_without_the_feature() {
        assert_eq!(AppMode::for_binary("preview", true), Ok(AppMode::Preview));
        assert!(AppMode::for_binary("preview", false).is_err());
        assert_eq!(AppMode::for_binary("prod", false), Ok(AppMode::Prod));
    }

    #[test]
    fn archived_is_a_status() {
        assert_eq!(comment_status_label("archived"), "Archived");
    }

    #[test]
    fn the_current_run_is_the_last_declared_run() {
        assert_eq!(current_run(), "r001");
        assert_eq!(run_label("r001"), "First run");
        assert_eq!(run_label("r999"), "r999");
    }

    #[test]
    fn comment_status_keys_have_no_dashes_and_every_key_has_a_label() {
        assert_eq!(COMMENT_STATUSES.len(), 7);
        for (key, label) in COMMENT_STATUSES {
            assert!(!key.contains('-'), "{key}");
            assert!(!label.is_empty(), "{key}");
        }
        assert_eq!(comment_status_label("prototype_ready"), "Prototype ready");
        assert_eq!(comment_status_label("unknown"), "unknown");
    }

    #[test]
    fn nav_has_home_and_about_only() {
        assert_eq!(NAV.map(|(label, _)| label), ["Home", "About"]);
        // Every nav entry names a page the app can answer.
        assert_eq!(
            NAV.map(|(_, href)| href),
            [PagePath::Home.as_str(), PagePath::About.as_str()]
        );
    }

    #[test]
    fn product_name_shared_with_the_prototype_title() {
        assert_eq!(super::PRODUCT_NAME, super::AUTHOR_NAME);
    }

    #[test]
    fn status_labels_are_sentence_case() {
        assert_eq!(FilmStatus::Released.label(), "Released");
        assert_eq!(FilmStatus::PostProduction.label(), "Post-production");
    }
}
