//! Golden display frames generated from the original Fokus V2 MK2 renderer.

use std::fs;
use std::path::{Path, PathBuf};

use machinista_controller::DisplayFrame;
use machinista_controller::mk2::screens::{ScreenState, render};

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/controller")
}

fn pixels(frame: &DisplayFrame) -> Vec<u8> {
    match frame {
        DisplayFrame::Mono { pixels, .. } => pixels.clone(),
        _ => panic!("expected mono frame"),
    }
}

fn diff(left: &[u8], right: &[u8]) -> Option<(usize, usize, u8, u8)> {
    left.iter()
        .zip(right)
        .enumerate()
        .find_map(|(i, (a, b))| (a != b).then_some((i % 256, i / 256, *a, *b)))
}

#[test]
fn every_fixture_renders_exactly_like_the_original_renderer() {
    let dir = fixture_dir();
    let mut checked = 0;
    let mut failures = Vec::new();
    let mut entries: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("fixtures/controller")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    entries.sort();
    for path in entries {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        if name == "manifest" {
            continue;
        }
        let state: ScreenState =
            serde_json::from_str(&fs::read_to_string(&path).expect("state json"))
                .unwrap_or_else(|error| panic!("{name}: parse state: {error}"));
        let (left, right) = render(&state);
        let left = pixels(&left);
        let right = pixels(&right);
        let expected_left = fs::read(dir.join(format!("{name}-left.bin"))).expect("left bin");
        let expected_right = fs::read(dir.join(format!("{name}-right.bin"))).expect("right bin");
        if let Some(at) = diff(&left, &expected_left) {
            failures.push(format!(
                "{name}-left mismatch at x={} y={}: got {} want {}",
                at.0, at.1, at.2, at.3
            ));
        }
        if let Some(at) = diff(&right, &expected_right) {
            failures.push(format!(
                "{name}-right mismatch at x={} y={}: got {} want {}",
                at.0, at.1, at.2, at.3
            ));
        }
        checked += 1;
    }
    assert!(checked >= 10, "expected golden fixtures, found {checked}");
    assert!(
        failures.is_empty(),
        "golden frame mismatches:\n{}",
        failures.join("\n")
    );
}

#[test]
fn unknown_or_malformed_state_never_panics() {
    let state = ScreenState {
        page: machinista_controller::mk2::screens::Page::Unknown,
        title: "???".to_owned(),
        keys: vec!["X".to_owned()],
        ..Default::default()
    };
    let (left, right) = render(&state);
    assert_eq!(pixels(&left).len(), 256 * 64);
    assert_eq!(pixels(&right).len(), 256 * 64);
    // Deserializing an empty object gives a safe default page.
    let empty: ScreenState = serde_json::from_str("{}").expect("default state");
    let _ = render(&empty);
}

#[test]
fn malformed_edge_states_render_without_panicking() {
    let states = [
        r#"{"page":"grid_edit","grid":{"footer":"","rows":[{"caption":"","focused":true,"cells":[]}],"first":999,"last":0,"follow":true,"columns":0,"playhead":null}}"#,
        r#"{"page":"clip_arranger","clip_arranger":{"first":10,"last":10,"groups":[],"clips":[[0,0.0,0.0,"id",true]],"selected":null,"group":0,"cursor":0,"phase":null,"follow":false,"rows":[],"field":99}}"#,
        r#"{"page":"browse","browser":{"title":"","entries":[],"index":99,"prehear":true,"sample_target":"","error":"BROKEN"}}"#,
        r#"{"page":"step","steps":[],"step_bank":99,"step_cell_count":0,"step_play_cell":null}"#,
        r#"{"page":"mute","tiles":[],"pad_status":[],"group_status":[]}"#,
        r#"{"page":"pad","channel_modules":[],"keys":[]}"#,
        r#"{"page":"unknown","tempo":999999.0,"title":"???","keys":["A"],"fields":[null]}"#,
    ];
    for text in states {
        let state: ScreenState = serde_json::from_str(text).expect("malformed-but-typed state");
        let (left, right) = render(&state);
        assert_eq!(pixels(&left).len(), 256 * 64);
        assert_eq!(pixels(&right).len(), 256 * 64);
    }
}
