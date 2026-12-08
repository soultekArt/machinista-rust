//! Fixtures, replay helpers and golden-frame comparisons.
//!
//! Milestone 0 writes the fixtures in ticket 0125; the helpers here keep the paths in one place so
//! the controller and app tests never guess where the captured bytes live.

use std::path::{Path, PathBuf};

/// The repository's `fixtures/` directory, from any test in this workspace.
pub fn fixtures_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("fixtures")
}

/// One fixture path below `fixtures/`; the caller keeps the extension.
pub fn fixture(name: &str) -> PathBuf {
    fixtures_root().join(name)
}

/// One fixture parsed as JSON. Panics with the path when it is missing or malformed.
pub fn fixture_json(name: &str) -> serde_json::Value {
    let path = fixture(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
}

/// Decode a hex string (upper or lower case) into bytes.
pub fn hex(text: &str) -> Vec<u8> {
    assert!(text.len().is_multiple_of(2), "odd hex length: {text}");
    (0..text.len())
        .step_by(2)
        .map(|index| {
            u8::from_str_radix(&text[index..index + 2], 16)
                .unwrap_or_else(|error| panic!("bad hex `{}`: {error}", &text[index..index + 2]))
        })
        .collect()
}
