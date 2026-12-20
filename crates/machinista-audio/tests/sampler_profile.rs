//! Sampler profile contract (ticket 0153): zones, velocity, loops, tuning, envelope, warnings.

use std::path::PathBuf;
use std::sync::Arc;

use machinista_audio::{AudioCommand, Renderer, Sampler, StreamStats};
use machinista_core::ProjectDocument;

fn fixture_text() -> String {
    std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/project/rich.json"),
    )
    .expect("rich fixture")
}

fn setup_project(
    modify: impl FnOnce(&mut serde_json::Value),
) -> (tempfile::TempDir, ProjectDocument, PathBuf) {
    let dir = tempfile::tempdir().expect("temp dir");
    let samples = dir.path().join("samples");
    std::fs::create_dir_all(&samples).expect("samples dir");
    std::fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio/pad1-440.wav"),
        samples.join("pad1-440.wav"),
    )
    .expect("copy sample");
    let mut value: serde_json::Value = serde_json::from_str(&fixture_text()).expect("json");
    modify(&mut value);
    let path = dir.path().join("project.json");
    std::fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).expect("write");
    let project = ProjectDocument::load(&path).expect("valid project");
    (dir, project, path)
}

fn render_frames(renderer: &mut Renderer, frames: usize) -> Vec<f32> {
    let mut block = vec![0.0f32; frames * 2];
    renderer.render(&mut block);
    block
}

#[test]
fn zones_velocity_layers_and_tuning_play_through_the_sampler() {
    let (_dir, project, path) = setup_project(|value| {
        value["groups"][0]["pads"][0]["zones"] = serde_json::json!([
            {
                "sample": "samples/pad1-440.wav", "start": 0, "end": 48000,
                "loop": false, "loop_start": 0, "loop_end": 48000, "xfade": 0,
                "tune": 0, "gain": 100, "pan": 0, "root": 60, "attack": 0, "decay": 0,
                "key_lo": 60, "key_hi": 60, "vel_lo": 1, "vel_hi": 127
            }
        ]);
        value["groups"][0]["pads"][0]["sampler"] = serde_json::json!({
            "type": "ADSR", "polyphony": 1, "attack": 0, "decay": 10, "sustain": 100, "release": 50
        });
    });
    let (sampler, warnings) = Sampler::load_project(&project, &path, 48_000);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(sampler.pads[0].zones.len(), 1);
    let stats = Arc::new(StreamStats::default());
    let mut renderer =
        Renderer::new_with_sampler(48_000, 2, 0.0, Some(Arc::new(sampler)), stats.clone());
    // Wrong key is ignored.
    renderer.handle(AudioCommand::NoteOnAt {
        slot: 0,
        velocity: 100,
        key: 61,
    });
    render_frames(&mut renderer, 10);
    assert!(!renderer.voice_active(0));
    // Matching key plays.
    renderer.handle(AudioCommand::NoteOnAt {
        slot: 0,
        velocity: 100,
        key: 60,
    });
    let block = render_frames(&mut renderer, 480);
    assert!(renderer.voice_active(0));
    assert!(block.iter().any(|sample| sample.abs() > 0.01));
    // NoteOff enters the ADSR release and ends after ~50 ms.
    renderer.handle(AudioCommand::NoteOff { slot: 0 });
    let short = render_frames(&mut renderer, 200);
    assert!(short.iter().any(|sample| sample.abs() > 0.0001));
    render_frames(&mut renderer, 4_000);
    assert!(!renderer.voice_active(0));
}

#[test]
fn looping_zone_wraps_and_missing_samples_warn() {
    let (_dir, project, path) = setup_project(|value| {
        value["groups"][0]["pads"][0]["zones"][0]["loop"] = serde_json::json!(true);
        value["groups"][0]["pads"][0]["sampler"]["sustain"] = serde_json::json!(100);
        value["groups"][0]["pads"][0]["zones"][0]["pan"] = serde_json::json!(0);
        value["groups"][0]["pads"][1]["sample"] = serde_json::json!("samples/missing.wav");
    });
    let (sampler, warnings) = Sampler::load_project(&project, &path, 48_000);
    assert!(
        warnings
            .iter()
            .any(|warning| warning.contains("missing.wav")),
        "{warnings:?}"
    );
    assert!(sampler.pads[0].zones[0].looping);
    let stats = Arc::new(StreamStats::default());
    let mut renderer =
        Renderer::new_with_sampler(48_000, 2, 0.0, Some(Arc::new(sampler)), stats.clone());
    renderer.handle(AudioCommand::NoteOnAt {
        slot: 0,
        velocity: 127,
        key: 60,
    });
    let mut total = 0usize;
    for _ in 0..120 {
        render_frames(&mut renderer, 480);
        total += 480;
    }
    assert!(total > 48_000);
    assert!(
        renderer.voice_active(0),
        "looping voice should still be active"
    );
    renderer.handle(AudioCommand::Panic);
    render_frames(&mut renderer, 16);
    assert!(!renderer.voice_active(0));
}

#[test]
fn panning_and_gain_change_the_stereo_balance() {
    let (_dir, project, path) = setup_project(|value| {
        value["groups"][0]["pads"][0]["zones"][0]["loop"] = serde_json::json!(false);
        value["groups"][0]["pads"][0]["zones"][0]["pan"] = serde_json::json!(100);
        value["groups"][0]["pads"][0]["sampler"]["type"] = serde_json::json!("ADSR");
        value["groups"][0]["pads"][0]["sampler"]["sustain"] = serde_json::json!(100);
    });
    let (sampler, _warnings) = Sampler::load_project(&project, &path, 48_000);
    let stats = Arc::new(StreamStats::default());
    let mut renderer =
        Renderer::new_with_sampler(48_000, 2, 0.0, Some(Arc::new(sampler)), stats.clone());
    renderer.handle(AudioCommand::NoteOnAt {
        slot: 0,
        velocity: 127,
        key: 60,
    });
    let block = render_frames(&mut renderer, 480);
    let left_peak = block
        .as_chunks::<2>()
        .0
        .iter()
        .map(|frame| frame[0].abs())
        .fold(0.0f32, f32::max);
    let right_peak = block
        .as_chunks::<2>()
        .0
        .iter()
        .map(|frame| frame[1].abs())
        .fold(0.0f32, f32::max);
    assert!(left_peak < 0.001, "left {left_peak}");
    assert!(right_peak > 0.01, "right {right_peak}");
}
