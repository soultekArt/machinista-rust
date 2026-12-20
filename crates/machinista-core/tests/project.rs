//! The project fixtures round-trip losslessly (ticket 0144).

use std::path::{Path, PathBuf};

use machinista_core::ProjectDocument;
use serde_json::Value;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/project")
}

#[test]
fn both_fixtures_round_trip_semantically() {
    for name in ["minimal.json", "full.json", "rich.json"] {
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
fn the_rich_fixture_models_timing_events_zones_and_clips() {
    let project = ProjectDocument::load(&fixtures().join("rich.json")).expect("load rich");
    let timing = project.timing.as_ref().expect("timing");
    assert_eq!(timing.grid_rate(), "1/16");
    assert_eq!(timing.swing_amount(), 12);
    assert!(timing.metronome());
    assert_eq!(project.song().map(Vec::len), Some(2));
    let group = &project.groups[0];
    assert_eq!(group.pattern_lengths.as_ref().expect("lengths")["0"], 4);
    let event = &group.events.as_ref().expect("events")["0:0:2"];
    assert_eq!(event.velocity, 100);
    assert_eq!(event.note, Some(60));
    let pad = &group.pads[0];
    assert_eq!(pad.sample_path(), Some("samples/pad1-440.wav"));
    let zones = pad.zones.as_ref().expect("zones");
    assert!(zones[0].looping());
    assert_eq!(zones[0].end_frame(), 48000);
    let clips = &project
        .arrangement
        .as_ref()
        .expect("arrangement")
        .clips
        .as_ref()
        .expect("clips");
    assert_eq!(clips.len(), 1);
    assert_eq!(clips[0].id, "0123456789abcdef0123456789abcdef");
    let saved: Value = serde_json::from_str(&project.to_json().expect("save")).expect("json");
    assert_eq!(saved["unknown_rich"]["kept"], true);
}

#[test]
fn invalid_nested_limits_name_the_field() {
    let rich_path = fixtures().join("rich.json");
    let original: Value =
        serde_json::from_str(&std::fs::read_to_string(rich_path).expect("read")).expect("json");
    type Mutation = Box<dyn Fn(&mut Value)>;
    let cases: Vec<(&str, Mutation)> = vec![
        (
            "pattern_lengths",
            Box::new(|v| v["groups"][0]["pattern_lengths"] = serde_json::json!({"0": 999})),
        ),
        (
            "events",
            Box::new(|v| v["groups"][0]["events"]["0:0:2"]["velocity"] = serde_json::json!(0)),
        ),
        (
            "extra_events",
            Box::new(|v| {
                v["groups"][0]["extra_events"]["0:0:24"] =
                    serde_json::json!({"velocity": 80, "probability": 100})
            }),
        ),
        (
            "arrangement",
            Box::new(|v| v["arrangement"]["clips"][0]["length"] = serde_json::json!(0)),
        ),
        (
            "arrangement",
            Box::new(|v| {
                let mut clip = v["arrangement"]["clips"][0].clone();
                clip["id"] = serde_json::json!("fedcba9876543210fedcba9876543210");
                clip["start"] = serde_json::json!(48);
                clip["length"] = serde_json::json!(96);
                v["arrangement"]["clips"].as_array_mut().unwrap().push(clip);
            }),
        ),
        (
            "automation",
            Box::new(|v| {
                v["groups"][0]["automation"]["0:0:value:-1:gain"]["points"]["96"] =
                    serde_json::json!(90)
            }),
        ),
        (
            "timing",
            Box::new(|v| v["timing"]["count_bars"] = serde_json::json!(3)),
        ),
        (
            "groove",
            Box::new(|v| v["groove"]["cycle"] = serde_json::json!("1/128")),
        ),
        (
            "scenes",
            Box::new(|v| v["scenes"][0][0] = serde_json::json!(99)),
        ),
        (
            "pads",
            Box::new(|v| v["groups"][0]["pads"][0]["zones"][0]["key_lo"] = serde_json::json!(200)),
        ),
    ];
    for (field, mutate) in cases {
        let mut value = original.clone();
        mutate(&mut value);
        let error = ProjectDocument::from_json(&value.to_string(), "test").expect_err("invalid");
        assert!(error.to_string().contains(field), "{field}: {error}");
    }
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
