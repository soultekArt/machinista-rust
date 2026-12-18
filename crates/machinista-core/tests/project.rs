//! The project fixtures round-trip losslessly (ticket 0144).

use std::path::{Path, PathBuf};

use machinista_core::ProjectDocument;
use serde_json::Value;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/project")
}

#[test]
fn both_fixtures_round_trip_semantically() {
    for name in ["minimal.json", "full.json"] {
        let path = fixtures().join(name);
        let original: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).expect("read fixture"))
                .expect("fixture json");
        let project = ProjectDocument::load(&path).expect("load fixture");
        let directory = tempfile::tempdir().expect("temp dir");
        let saved_path = directory.path().join("saved.json");
        project.save(&saved_path).expect("save");
        let saved: Value =
            serde_json::from_str(&std::fs::read_to_string(&saved_path).expect("read saved"))
                .expect("saved json");
        assert_eq!(original, saved, "{name} lost data");

        let reloaded = ProjectDocument::load(&saved_path).expect("reload");
        assert_eq!(project, reloaded, "{name} did not reload");
        assert_eq!(project.groups().map(Vec::len), Some(8));
        assert_eq!(project.scenes().map(Vec::len), Some(16));
    }
}

#[test]
fn the_full_fixture_preserves_unknown_fields() {
    let project = ProjectDocument::load(&fixtures().join("full.json")).expect("load full");
    assert!(project.extra().contains_key("unknown_top"));
    let text = project.to_json().expect("serialize");
    let value: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(value["unknown_top"]["keep"], "me");
    assert_eq!(value["groups"][0]["unknown_group"]["index"], 0);
    assert_eq!(value["groups"][0]["pads"][0]["unknown_pad"]["keep"], true);
}

#[test]
fn an_invalid_project_names_the_field() {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join("bad.json");
    std::fs::write(
        &path,
        r#"{"schema_version":1,"name":"BAD","tempo":300,"groups":[],"scenes":[]}"#,
    )
    .expect("write");
    let error = ProjectDocument::load(&path).expect_err("invalid");
    assert!(error.to_string().contains("tempo"), "{error}");
}
