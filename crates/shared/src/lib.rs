use serde::{Deserialize, Serialize};

pub mod content;
pub mod site;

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
pub const REVIEW_RUNS: [(&str, &str); 4] = [
    ("r001", "First run"),
    ("r002", "Second run"),
    ("r003", "Third run"),
    ("r004", "Fourth run"),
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
        assert_eq!(current_run(), "r004");
        assert_eq!(run_label("r001"), "First run");
        assert_eq!(run_label("r003"), "Third run");
        assert_eq!(run_label("r004"), "Fourth run");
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
}
