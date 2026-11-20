use serde::{Deserialize, Serialize};

pub mod content;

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
pub const REVIEW_RUNS: [(&str, &str); 3] = [
    ("r001", "First run"),
    ("r002", "Second run"),
    ("r003", "Third run"),
];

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

/// The author's identity, in one place: hero, header, title, copyright and the footer contact all
/// read these (review ticket 0026). Change the author by editing this block, nothing else.
pub const AUTHOR_NAME: &str = "Soultek";
pub const PRODUCT_NAME: &str = AUTHOR_NAME;
/// The work's title, exactly as the artist writes it; the page's only `h1`.
pub const PRODUCT_TAGLINE: &str = "ImMoRtAL MemORIES";
/// Footer contact. Display/href pairs: the phone is written the way it is dialled and the way it is
/// read (`tel:` takes digits only).
pub const CONTACT_EMAIL: &str = "booking@soultek.art";
pub const CONTACT_PHONE_DISPLAY: &str = "+33 6 12 34 56 78";
pub const CONTACT_PHONE_HREF: &str = "+33612345678";

/// What the web app manifest says about the installed app. Fixed copy, not demo content: rename the
/// product here and the installed name follows (`SPEC/assets/manifest.webmanifest` is the prototype's
/// copy and is checked against this by the server tests).
pub const PWA_DESCRIPTION: &str =
    "Soultek: the music, the tarot world of Le voyage de Soulcito, and where to listen.";
pub const PWA_SHORT_NAME: &str = "Soultek";

/// Social profiles: the author's own accounts, not the demo's (review ticket 0026).
pub const SOCIAL_LINKS: [(&str, &str); 5] = [
    ("facebook.", "https://facebook.com/robertbanziziki"),
    ("youtube.", "https://youtube.com/@robertbanziziki"),
    ("vimeo.", "https://vimeo.com/robertbanziziki"),
    ("instagram.", "https://instagram.com/robertbanziziki"),
    ("twitter.", "https://twitter.com/robertbanziziki"),
];

/// Where to listen: label, destination, and the brand mark in `SPEC/assets/soultek/`.
pub const LISTEN_LINKS: [(&str, &str, &str); 4] = [
    (
        "Spotify",
        "https://open.spotify.com/album/3BJ4t4KMdyO02ddTeLma8D",
        "icon-spotify",
    ),
    (
        "YouTube Music",
        "https://music.youtube.com/playlist?list=OLAK5uy_m5vxU-YpyLbuTazGk4KpoDxz_lH4BTD7s",
        "icon-youtube",
    ),
    (
        "Apple Music",
        "https://music.apple.com/nl/album/1800081440",
        "icon-apple-music",
    ),
    (
        "Instagram",
        "https://www.instagram.com/soul.tek",
        "icon-instagram",
    ),
];

/// Nav entries as (label, path). One page, one way to reach the artist.
pub const NAV: [(&str, &str); 1] = [("Get in touch", "mailto:booking@soultek.art")];

/// Paths a page can be, so a handler and its nav entry cannot drift apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PagePath {
    Home,
}

impl PagePath {
    pub const fn as_str(self) -> &'static str {
        match self {
            PagePath::Home => "/",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(current_run(), "r003");
        assert_eq!(run_label("r001"), "First run");
        assert_eq!(run_label("r003"), "Third run");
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
    fn the_nav_is_the_booking_link() {
        assert_eq!(NAV.map(|(label, _)| label), ["Get in touch"]);
        assert!(NAV[0].1.starts_with("mailto:"));
    }

    #[test]
    fn the_four_listening_links_have_a_brand_icon_each() {
        assert_eq!(LISTEN_LINKS.len(), 4);
        for (label, href, icon) in LISTEN_LINKS {
            assert!(!label.is_empty() && href.starts_with("https://"), "{label}");
            assert!(icon.starts_with("icon-"), "{label}");
        }
    }

    #[test]
    fn product_name_shared_with_the_prototype_title() {
        assert_eq!(super::PRODUCT_NAME, super::AUTHOR_NAME);
    }

    /// 0025: the demo film catalogue is gone; identity and vocabulary are what remains.
    #[test]
    fn the_pwa_copy_is_the_products_identity() {
        assert_eq!(PWA_SHORT_NAME, PRODUCT_NAME);
        assert!(PWA_DESCRIPTION.contains("Soultek"));
    }
}
