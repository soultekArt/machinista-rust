//! Sample-accurate sequencer and transport contract (ticket 0155).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use machinista_audio::{AudioCommand, Renderer, Sampler, StreamStats};
use machinista_core::ProjectDocument;
use machinista_seq::{TransportMode, compile};

fn project_setup() -> (tempfile::TempDir, ProjectDocument, PathBuf) {
    let dir = tempfile::tempdir().expect("temp dir");
    let samples = dir.path().join("samples");
    std::fs::create_dir_all(&samples).expect("samples");
    std::fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio/pad1-440.wav"),
        samples.join("pad1-440.wav"),
    )
    .expect("copy");
    let text = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/project/rich.json"),
    )
    .expect("rich");
    let mut value: serde_json::Value = serde_json::from_str(&text).expect("json");
    // One clear, non-grooved event for exact frame assertions.
    value["timing"] = serde_json::json!({"metro": false, "swing": 0, "count_bars": 1});
    value["groove"] = serde_json::json!({"amount": 0, "cycle": "1/4", "invert": false});
    value["groups"][0]["groove"] =
        serde_json::json!({"amount": 0, "cycle": "1/4", "invert": false});
    value["groups"][0]["pads"][0]["groove"] =
        serde_json::json!({"amount": 0, "cycle": "1/4", "invert": false});
    value["groups"][0]["extra_events"] = serde_json::json!({});
    let path = dir.path().join("project.json");
    std::fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).expect("write");
    let project = ProjectDocument::load(&path).expect("valid");
    (dir, project, path)
}

fn renderer_for(project: &ProjectDocument, path: &Path, rate: u32) -> (Renderer, Arc<StreamStats>) {
    let (sampler, warnings) = Sampler::load_project(project, path, rate);
    assert!(warnings.is_empty(), "{warnings:?}");
    let stats = Arc::new(StreamStats::default());
    let renderer = Renderer::new_with_sampler(rate, 2, 0.0, Some(Arc::new(sampler)), stats.clone());
    (renderer, stats)
}

#[test]
fn events_fire_on_the_expected_frame_at_48k_and_44k1() {
    let (_dir, project, path) = project_setup();
    let plan = Arc::new(compile(&project, TransportMode::Scenes, 0).expect("plan"));
    let lane = plan
        .lanes
        .iter()
        .find(|lane| lane.group == 0)
        .expect("group 0");
    let event_tick = f64::from(lane.events[0].tick);
    for rate in [48_000u32, 44_100] {
        let (mut renderer, stats) = renderer_for(&project, &path, rate);
        renderer.replace_plan(plan.clone());
        renderer.handle(AudioCommand::Play);
        let increment = plan.tempo * 96.0 / (60.0 * f64::from(rate));
        let expected = (event_tick / increment).ceil() as usize;
        let mut block = vec![0.0f32; 2];
        let mut frame = 0usize;
        let mut first_seen = None;
        while frame < expected + 64 {
            renderer.render(&mut block);
            frame += 1;
            if stats.seq_snapshot().emitted > 0 {
                first_seen = Some(frame);
                break;
            }
        }
        let first_seen = first_seen.expect("event emitted");
        assert!(
            (first_seen as i64 - expected as i64).abs() <= 2,
            "rate {rate}: first frame {first_seen}, expected {expected} (tick {event_tick})"
        );
        renderer.handle(AudioCommand::Stop);
        renderer.render(&mut block);
        assert!(!renderer.sequence_status().playing);
    }
}

#[test]
fn stop_releases_gates_restart_resets_and_seek_moves() {
    let (_dir, project, path) = project_setup();
    let plan = Arc::new(compile(&project, TransportMode::Scenes, 0).expect("plan"));
    let (mut renderer, _stats) = renderer_for(&project, &path, 48_000);
    renderer.replace_plan(plan.clone());
    renderer.handle(AudioCommand::Restart);
    let mut block = vec![0.0f32; 24_000 * 2];
    renderer.render(&mut block);
    let status = renderer.sequence_status();
    assert!(status.playing);
    assert!(status.tick > 96.0 && status.tick < 110.0, "{}", status.tick);
    assert!(status.emitted > 0);
    let mut short = vec![0.0f32; 512 * 2];
    renderer.handle(AudioCommand::Stop);
    renderer.render(&mut short);
    let stopped_tick = renderer.sequence_status().tick;
    assert!(!renderer.sequence_status().playing);
    renderer.handle(AudioCommand::Play);
    renderer.render(&mut short);
    assert!(renderer.sequence_status().tick > stopped_tick);
    renderer.handle(AudioCommand::Seek(192.0));
    renderer.render(&mut short);
    let tick = renderer.sequence_status().tick;
    assert!((192.0..210.0).contains(&tick), "{tick}");
    renderer.handle(AudioCommand::Restart);
    renderer.render(&mut short);
    assert!(renderer.sequence_status().tick < 192.0);
}

#[test]
fn count_in_clicks_and_then_starts_the_pattern() {
    let (_dir, mut project, path) = project_setup();
    project.timing.as_mut().expect("timing").metro = Some(true);
    project.timing.as_mut().expect("timing").count_bars = Some(1);
    let plan = Arc::new(compile(&project, TransportMode::Scenes, 0).expect("plan"));
    let (mut renderer, _stats) = renderer_for(&project, &path, 48_000);
    renderer.replace_plan(plan.clone());
    renderer.handle(AudioCommand::PlayWithCountIn);
    let mut block = vec![0.0f32; 480 * 2];
    renderer.render(&mut block);
    let status = renderer.sequence_status();
    assert!(status.count_in, "tick {}", status.tick);
    assert_eq!(status.emitted, 0);
    assert!(
        block
            .as_chunks::<2>()
            .0
            .iter()
            .any(|frame| frame[0].abs() > 0.001),
        "count-in click should be audible"
    );
    // Render past one count-in bar (2 s at 128 BPM = 96000 frames).
    let mut silence_or_events = vec![0.0f32; 48_000 * 2];
    for _ in 0..3 {
        renderer.render(&mut silence_or_events);
    }
    let status = renderer.sequence_status();
    assert!(!status.count_in, "tick {}", status.tick);
    assert!(status.emitted > 0);
}

#[test]
fn replacing_a_plan_returns_the_old_one_and_keeps_running() {
    let (_dir, project, path) = project_setup();
    let first = Arc::new(compile(&project, TransportMode::Scenes, 0).expect("plan"));
    let second = Arc::new(compile(&project, TransportMode::Clips, 0).expect("clips"));
    let (mut renderer, _stats) = renderer_for(&project, &path, 48_000);
    assert!(renderer.replace_plan(first.clone()).is_none());
    renderer.handle(AudioCommand::Restart);
    let mut block = vec![0.0f32; 512 * 2];
    renderer.render(&mut block);
    let old = renderer.replace_plan(second.clone()).expect("old plan");
    assert_eq!(old, first);
    renderer.render(&mut block);
    assert!(renderer.sequence_status().playing);
}
