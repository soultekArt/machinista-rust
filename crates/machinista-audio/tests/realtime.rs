//! The real-time guard (ticket 0143): the render path must not allocate.
//!
//! This integration test binary has one test, so the global counter only sees this thread. The
//! allocator is inert unless the recording flag is set, which keeps the rest of the process normal.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use machinista_audio::{AudioCommand, Renderer, StreamStats, bundled_pad1};

struct CountingAllocator;

static RECORDING: AtomicBool = AtomicBool::new(false);
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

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
