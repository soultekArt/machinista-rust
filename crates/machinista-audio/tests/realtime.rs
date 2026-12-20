//! The real-time guard (ticket 0143): the render path must not allocate.
//!
//! The recording flag and counter are process-global, so the tests in this binary serialize on a
//! mutex; otherwise one test's setup allocations are counted while the other test is recording.
//! The allocator is inert unless the recording flag is set, which keeps the rest of the process
//! normal.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use machinista_audio::{AudioCommand, Renderer, StreamStats, bundled_pad1};
use machinista_core::ProjectDocument;
use machinista_seq::{TransportMode, compile};

struct CountingAllocator;

static RECORDING: AtomicBool = AtomicBool::new(false);
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static TEST_LOCK: Mutex<()> = Mutex::new(());

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if RECORDING.load(Ordering::Relaxed) {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        }
        // SAFETY: the caller upholds the GlobalAlloc contract; this forwards it unchanged.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if RECORDING.load(Ordering::Relaxed) {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        }
        // SAFETY: the caller upholds the GlobalAlloc contract; this forwards it unchanged.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: the caller upholds the GlobalAlloc contract; this forwards it unchanged.
        unsafe { System.dealloc(pointer, layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if RECORDING.load(Ordering::Relaxed) {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        }
        // SAFETY: the caller upholds the GlobalAlloc contract; this forwards it unchanged.
        unsafe { System.realloc(pointer, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

#[test]
fn the_render_path_does_not_allocate() {
    let _guard = TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let sample = bundled_pad1().expect("bundled sample");
    let stats = Arc::new(StreamStats::default());
    let mut renderer = Renderer::new(48_000, 2, -6.0, Some(Arc::new(sample)), stats);
    renderer.handle(AudioCommand::ToneStart { seconds: 1.0 });
    renderer.handle(AudioCommand::NoteOn {
        slot: 0,
        velocity: 4_095,
    });
    let mut block = vec![0.0f32; 48_000 * 2];

    ALLOCATIONS.store(0, Ordering::SeqCst);
    RECORDING.store(true, Ordering::SeqCst);
    renderer.render(&mut block);
    RECORDING.store(false, Ordering::SeqCst);

    let allocations = ALLOCATIONS.load(Ordering::SeqCst);
    assert_eq!(
        allocations, 0,
        "the audio callback allocated {allocations} time(s)"
    );
}

#[test]
fn the_sequencer_render_path_does_not_allocate() {
    let _guard = TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let dir = tempfile::tempdir().expect("temp dir");
    let samples = dir.path().join("samples");
    std::fs::create_dir_all(&samples).expect("samples");
    std::fs::copy(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/audio/pad1-440.wav"),
        samples.join("pad1-440.wav"),
    )
    .expect("copy");
    let text = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/project/rich.json"),
    )
    .expect("rich");
    let path = dir.path().join("project.json");
    std::fs::write(&path, text).expect("write");
    let project = ProjectDocument::load(&path).expect("valid");
    let (sampler, _warnings) = machinista_audio::Sampler::load_project(&project, &path, 48_000);
    let plan = Arc::new(compile(&project, TransportMode::Scenes, 0).expect("plan"));
    let stats = Arc::new(StreamStats::default());
    let mut renderer = Renderer::new_with_sampler(48_000, 2, 0.0, Some(Arc::new(sampler)), stats);
    renderer.replace_plan(plan);
    renderer.handle(AudioCommand::Restart);
    let mut block = vec![0.0f32; 48_000 * 2];

    ALLOCATIONS.store(0, Ordering::SeqCst);
    RECORDING.store(true, Ordering::SeqCst);
    renderer.render(&mut block);
    RECORDING.store(false, Ordering::SeqCst);

    let allocations = ALLOCATIONS.load(Ordering::SeqCst);
    assert_eq!(
        allocations, 0,
        "the sequencer callback allocated {allocations} time(s)"
    );
    assert!(renderer.sequence_status().emitted > 0);
}

#[test]
fn the_render_path_does_not_allocate_at_44_100() {
    let _guard = TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let sample = bundled_pad1().expect("bundled sample");
    let stats = Arc::new(StreamStats::default());
    let mut renderer = Renderer::new(44_100, 2, -6.0, Some(Arc::new(sample)), stats);
    renderer.handle(AudioCommand::ToneStart { seconds: 1.0 });
    renderer.handle(AudioCommand::NoteOn {
        slot: 0,
        velocity: 4_095,
    });
    let mut block = vec![0.0f32; 44_100 * 2];

    ALLOCATIONS.store(0, Ordering::SeqCst);
    RECORDING.store(true, Ordering::SeqCst);
    renderer.render(&mut block);
    RECORDING.store(false, Ordering::SeqCst);

    let allocations = ALLOCATIONS.load(Ordering::SeqCst);
    assert_eq!(
        allocations, 0,
        "the 44.1 kHz audio callback allocated {allocations} time(s)"
    );
}

#[test]
fn the_sequencer_render_path_does_not_allocate_at_44_100() {
    let _guard = TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let dir = tempfile::tempdir().expect("temp dir");
    let samples = dir.path().join("samples");
    std::fs::create_dir_all(&samples).expect("samples");
    std::fs::copy(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/audio/pad1-440.wav"),
        samples.join("pad1-440.wav"),
    )
    .expect("copy");
    let text = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/project/rich.json"),
    )
    .expect("rich");
    let path = dir.path().join("project.json");
    std::fs::write(&path, text).expect("write");
    let project = ProjectDocument::load(&path).expect("valid");
    let (sampler, _warnings) = machinista_audio::Sampler::load_project(&project, &path, 44_100);
    let plan = Arc::new(compile(&project, TransportMode::Scenes, 0).expect("plan"));
    let stats = Arc::new(StreamStats::default());
    let mut renderer = Renderer::new_with_sampler(44_100, 2, 0.0, Some(Arc::new(sampler)), stats);
    renderer.replace_plan(plan);
    renderer.handle(AudioCommand::Restart);
    let mut block = vec![0.0f32; 44_100 * 2];

    ALLOCATIONS.store(0, Ordering::SeqCst);
    RECORDING.store(true, Ordering::SeqCst);
    renderer.render(&mut block);
    RECORDING.store(false, Ordering::SeqCst);

    let allocations = ALLOCATIONS.load(Ordering::SeqCst);
    assert_eq!(
        allocations, 0,
        "the 44.1 kHz sequencer callback allocated {allocations} time(s)"
    );
    assert!(renderer.sequence_status().emitted > 0);
}

#[test]
fn swapping_a_scene_plan_in_the_callback_does_not_allocate() {
    let _guard = TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let dir = tempfile::tempdir().expect("temp dir");
    let samples = dir.path().join("samples");
    std::fs::create_dir_all(&samples).expect("samples");
    std::fs::copy(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/audio/pad1-440.wav"),
        samples.join("pad1-440.wav"),
    )
    .expect("copy");
    let text = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/project/rich.json"),
    )
    .expect("rich");
    let path = dir.path().join("project.json");
    std::fs::write(&path, text).expect("write");
    let project = ProjectDocument::load(&path).expect("valid");
    let (sampler, _warnings) = machinista_audio::Sampler::load_project(&project, &path, 48_000);
    let plan = Arc::new(compile(&project, TransportMode::Scenes, 0).expect("plan"));
    let swapped = Arc::new(compile(&project, TransportMode::Scenes, 1).expect("scene 1"));
    let stats = Arc::new(StreamStats::default());
    let mut renderer = Renderer::new_with_sampler(48_000, 2, 0.0, Some(Arc::new(sampler)), stats);
    renderer.replace_plan(plan);
    renderer.handle(AudioCommand::Restart);
    let mut block = vec![0.0f32; 512 * 2];
    renderer.render(&mut block);

    ALLOCATIONS.store(0, Ordering::SeqCst);
    RECORDING.store(true, Ordering::SeqCst);
    let retired = renderer.replace_plan(swapped);
    renderer.render(&mut block);
    RECORDING.store(false, Ordering::SeqCst);

    let allocations = ALLOCATIONS.load(Ordering::SeqCst);
    assert_eq!(
        allocations, 0,
        "the plan-swap callback allocated {allocations} time(s)"
    );
    assert!(
        retired.is_some(),
        "the old plan returns for control-thread retirement"
    );
}

#[test]
fn swapping_the_sampler_in_the_callback_does_not_allocate() {
    let _guard = TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let first = Arc::new(machinista_audio::Sampler::legacy(
        Arc::new(bundled_pad1().expect("bundled sample")),
        48_000,
    ));
    let second = Arc::new(machinista_audio::Sampler::legacy(
        Arc::new(bundled_pad1().expect("bundled sample")),
        48_000,
    ));
    let stats = Arc::new(StreamStats::default());
    let mut renderer = Renderer::new_with_sampler(48_000, 2, 0.0, Some(first), stats);
    renderer.handle(AudioCommand::NoteOn {
        slot: 0,
        velocity: 4_095,
    });
    let mut block = vec![0.0f32; 512 * 2];
    renderer.render(&mut block);

    ALLOCATIONS.store(0, Ordering::SeqCst);
    RECORDING.store(true, Ordering::SeqCst);
    let old = renderer.replace_sampler(second);
    renderer.handle(AudioCommand::NoteOn {
        slot: 0,
        velocity: 4_095,
    });
    renderer.render(&mut block);
    RECORDING.store(false, Ordering::SeqCst);

    let allocations = ALLOCATIONS.load(Ordering::SeqCst);
    assert_eq!(
        allocations, 0,
        "the sampler-swap callback allocated {allocations} time(s)"
    );
    assert!(
        old.is_some(),
        "the old sampler returns for control-thread retirement"
    );
    assert!(
        block.iter().any(|sample| sample.abs() > 0.001),
        "the swapped sampler renders audio"
    );
}
