//! The real-time renderer: a tone, later a sampler, and a peak meter.
//!
//! The render function is a pure function of the renderer state and the incoming commands. It
//! allocates nothing, takes no locks, performs no I/O and does not log; the host runs it in the
//! `cpal` callback. Offline tests drive the same function.

use std::f32::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU32, AtomicU64, Ordering};

use crate::wav::SampleBuffer;

/// The sample rate the tone generator uses as its default.
pub const TONE_HZ: f32 = 440.0;

/// One control-thread command, carried over an SPSC ring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AudioCommand {
    /// Start the test tone for `seconds` (clamped to at least one frame).
    ToneStart { seconds: f32 },
    /// Stop the test tone.
    ToneStop,
    /// Start a one-shot voice on `slot`; velocity is the raw controller pressure.
    NoteOn { slot: u8, velocity: u16 },
    /// Stop the voice on `slot`.
    NoteOff { slot: u8 },
    /// Stop every voice and the tone.
    Panic,
    /// Set the master gain in dB, clamped to the documented -60..0 range.
    SetGain(f32),
}

/// Counters the host and the renderer publish to the control thread.
#[derive(Debug, Default)]
pub struct StreamStats {
    callbacks: AtomicU64,
    frames: AtomicU64,
    xruns: AtomicU64,
    errors: AtomicU64,
    fatal: AtomicU8,
    peak: AtomicU32,
    max_peak: AtomicU32,
}

/// A copy of the counters for printing; no atomics escape the audio thread.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StatsSnapshot {
    /// Render callbacks completed.
    pub callbacks: u64,
    /// Frames rendered (all channels).
    pub frames: u64,
    /// Buffer underruns reported by the host.
    pub xruns: u64,
    /// Stream errors reported by the host (one per lost stream).
    pub errors: u64,
    /// The stream was lost and must be rebuilt.
    pub fatal: bool,
    /// The last block's peak, linear 0..1.
    pub peak: f32,
    /// The highest block peak since the stream started, linear 0..1.
    pub max_peak: f32,
}

impl StreamStats {
    /// A copy of the current counters.
    pub fn snapshot(&self) -> StatsSnapshot {
        StatsSnapshot {
            callbacks: self.callbacks.load(Ordering::Relaxed),
            frames: self.frames.load(Ordering::Relaxed),
            xruns: self.xruns.load(Ordering::Relaxed),
            errors: self.errors.load(Ordering::Relaxed),
            fatal: self.fatal.load(Ordering::Relaxed) != 0,
            peak: f32::from_bits(self.peak.load(Ordering::Relaxed)),
            max_peak: f32::from_bits(self.max_peak.load(Ordering::Relaxed)),
        }
    }

    pub(crate) fn callback(&self, frames: usize) {
        self.callbacks.fetch_add(1, Ordering::Relaxed);
        self.frames.fetch_add(frames as u64, Ordering::Relaxed);
    }

    pub(crate) fn set_peak(&self, peak: f32) {
        self.peak.store(peak.to_bits(), Ordering::Relaxed);
        self.max_peak.fetch_max(peak.to_bits(), Ordering::Relaxed);
    }

    pub(crate) fn xrun(&self) {
        self.xruns.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn error(&self) {
        // The first loss is the diagnostic; the host may repeat the error in a tight loop, so
        // never count or latch it more than once.
        if self.fatal.swap(1, Ordering::Relaxed) == 0 {
            self.errors.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Has the stream been lost?
    pub fn fatal(&self) -> bool {
        self.fatal.load(Ordering::Relaxed) != 0
    }
}

#[derive(Debug, Clone, Copy)]
struct Tone {
    phase: f32,
    remaining: u64,
}

impl Tone {
    fn new(sample_rate: u32, seconds: f32) -> Tone {
        let frames = (seconds.max(0.0) * sample_rate as f32).round() as u64;
        Tone {
            phase: 0.0,
            remaining: frames.max(1),
        }
    }

    fn next(&mut self, sample_rate: u32) -> f32 {
        if self.remaining == 0 {
            return 0.0;
        }
        self.remaining -= 1;
        let sample = self.phase.sin();
        self.phase += TAU * TONE_HZ / sample_rate as f32;
        if self.phase >= TAU {
            self.phase -= TAU;
        }
        sample
    }
}

#[derive(Debug, Clone, Copy)]
struct Voice {
    position: usize,
    gain: f32,
}

/// The render graph: the test tone, one preloaded sample on pad 1 and the master gain.
pub struct Renderer {
    sample_rate: u32,
    channels: usize,
    gain: f32,
    tone: Option<Tone>,
    sample: Option<Arc<SampleBuffer>>,
    voices: [Option<Voice>; 16],
    stats: Arc<StreamStats>,
}

impl Renderer {
    /// A renderer at `sample_rate`, writing `channels` interleaved samples.
    pub fn new(
        sample_rate: u32,
        channels: u16,
        gain_db: f32,
        sample: Option<Arc<SampleBuffer>>,
        stats: Arc<StreamStats>,
    ) -> Renderer {
        Renderer {
            sample_rate,
            channels: usize::from(channels.max(1)),
            gain: db_to_linear(gain_db),
            tone: None,
            sample,
            voices: [None; 16],
            stats,
        }
    }

    /// Apply one command. Called before the next block is rendered.
    pub fn handle(&mut self, command: AudioCommand) {
        match command {
            AudioCommand::ToneStart { seconds } => {
                self.tone = Some(Tone::new(self.sample_rate, seconds));
            }
            AudioCommand::ToneStop => self.tone = None,
            AudioCommand::NoteOn { slot, velocity } => {
                if slot == 0 && self.sample.is_some() {
                    self.voices[0] = Some(Voice {
                        position: 0,
                        gain: voice_gain(velocity),
                    });
                }
            }
            AudioCommand::NoteOff { slot } => {
                if slot == 0 {
                    self.voices[0] = None;
                }
            }
            AudioCommand::Panic => {
                self.tone = None;
                self.voices.fill(None);
            }
            AudioCommand::SetGain(gain_db) => self.gain = db_to_linear(gain_db),
        }
    }

    /// Render one interleaved block. No allocation, lock, I/O or logging.
    pub fn render(&mut self, data: &mut [f32]) {
        let Renderer {
            sample_rate,
            channels,
            gain,
            tone,
            sample,
            voices,
            stats,
        } = self;
        let channels = *channels;
        let mut peak = 0.0f32;
        for frame in data.chunks_exact_mut(channels) {
            let mut mixed = match tone.as_mut() {
                Some(tone) => tone.next(*sample_rate),
                None => 0.0,
            };
            if let Some(sample) = sample.as_ref() {
                for voice in voices.iter_mut() {
                    let Some(active) = voice.as_mut() else {
                        continue;
                    };
                    if active.position >= sample.frames() {
                        *voice = None;
                        continue;
                    }
                    mixed += sample.sample_at(active.position) * active.gain;
                    active.position += 1;
                }
            }
            mixed = (mixed * *gain).clamp(-1.0, 1.0);
            let magnitude = mixed.abs();
            if magnitude > peak {
                peak = magnitude;
            }
            for output in frame.iter_mut() {
                *output = mixed;
            }
        }
        // A trailing partial frame cannot happen with cpal, but never leave it uninitialised.
        if !data.len().is_multiple_of(channels) {
            let remainder = data.len() % channels;
            let start = data.len() - remainder;
            for output in &mut data[start..] {
                *output = 0.0;
            }
        }
        stats.set_peak(peak);
    }

    /// The number of output channels this renderer writes.
    pub fn channels(&self) -> usize {
        self.channels
    }

    /// The sample rate this renderer was built for.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Is the test tone currently running?
    pub fn tone_running(&self) -> bool {
        self.tone.is_some_and(|tone| tone.remaining > 0)
    }

    /// Is the pad voice on `slot` running?
    pub fn voice_active(&self, slot: usize) -> bool {
        self.voices.get(slot).is_some_and(Option::is_some)
    }
}

fn db_to_linear(db: f32) -> f32 {
    10f32.powf(db.clamp(-60.0, 0.0) / 20.0)
}

fn voice_gain(velocity: u16) -> f32 {
    // Pad pressure is analog (0-4095); a square-root curve makes a normal hit audible without
    // making a light touch silent.
    (f32::from(velocity) / 4_095.0).clamp(0.0, 1.0).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn renderer(rate: u32, stats: Arc<StreamStats>) -> Renderer {
        Renderer::new(rate, 2, 0.0, None, stats)
    }

    /// Goertzel power at `frequency` for a block of mono samples.
    fn power(samples: &[f32], rate: u32, frequency: f32) -> f32 {
        let omega = std::f32::consts::TAU * frequency / rate as f32;
        let coeff = 2.0 * omega.cos();
        let (mut s1, mut s2) = (0.0f32, 0.0f32);
        for sample in samples {
            let s0 = sample + coeff * s1 - s2;
            s2 = s1;
            s1 = s0;
        }
        s1 * s1 + s2 * s2 - coeff * s1 * s2
    }

    fn tone(rate: u32, seconds: f32) -> Vec<f32> {
        let stats = Arc::new(StreamStats::default());
        let mut renderer = renderer(rate, stats);
        renderer.handle(AudioCommand::ToneStart { seconds });
        let frames = (rate as f32 * seconds) as usize;
        let mut block = vec![0.0f32; frames * 2];
        renderer.render(&mut block);
        block
            .as_chunks::<2>()
            .0
            .iter()
            .map(|frame| frame[0])
            .collect()
    }

    #[test]
    fn the_tone_is_440_hz_at_48_khz() {
        let samples = tone(48_000, 2.0);
        let at_tone = power(&samples, 48_000, 440.0);
        let elsewhere = power(&samples, 48_000, 1_000.0);
        assert!(at_tone > elsewhere * 1000.0, "{at_tone} vs {elsewhere}");
    }

    #[test]
    fn the_tone_is_440_hz_at_44_1_khz() {
        let samples = tone(44_100, 1.0);
        let at_tone = power(&samples, 44_100, 440.0);
        let elsewhere = power(&samples, 44_100, 300.0);
        assert!(at_tone > elsewhere * 1000.0, "{at_tone} vs {elsewhere}");
    }

    #[test]
    fn the_tone_stops_after_its_duration() {
        let samples = tone(48_000, 1.0);
        assert_eq!(samples.len(), 48_000);
        assert_eq!(samples[0], 0.0);
        assert!(samples[100].abs() > 0.0);
    }

    #[test]
    fn gain_scales_the_tone_and_peak() {
        let stats = Arc::new(StreamStats::default());
        let mut renderer = Renderer::new(48_000, 2, -6.0, None, stats.clone());
        renderer.handle(AudioCommand::ToneStart { seconds: 0.1 });
        let mut block = vec![0.0f32; 4_800 * 2];
        renderer.render(&mut block);
        let peak = block
            .iter()
            .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
        assert!((peak - db_to_linear(-6.0)).abs() < 0.01, "peak {peak}");
        assert!((stats.snapshot().peak - peak).abs() < 0.001);
        assert!((stats.snapshot().max_peak - peak).abs() < 0.001);
    }

    #[test]
    fn stop_and_panic_leave_silence() {
        for command in [AudioCommand::ToneStop, AudioCommand::Panic] {
            let stats = Arc::new(StreamStats::default());
            let mut renderer = renderer(48_000, stats);
            renderer.handle(AudioCommand::ToneStart { seconds: 1.0 });
            renderer.handle(command);
            let mut block = vec![1.0f32; 512];
            renderer.render(&mut block);
            assert!(block.iter().all(|sample| *sample == 0.0));
            assert!(!renderer.tone_running());
        }
    }

    fn sampled_renderer() -> (Renderer, Arc<StreamStats>) {
        let sample = crate::wav::bundled_pad1().expect("bundled sample");
        let stats = Arc::new(StreamStats::default());
        (
            Renderer::new(48_000, 2, 0.0, Some(Arc::new(sample)), stats.clone()),
            stats,
        )
    }

    #[test]
    fn pad_1_plays_the_preloaded_sample_and_stops() {
        let (mut renderer, stats) = sampled_renderer();
        renderer.handle(AudioCommand::NoteOn {
            slot: 0,
            velocity: 4_095,
        });
        let mut block = vec![0.0f32; 480 * 2];
        renderer.render(&mut block);
        assert!(renderer.voice_active(0));
        assert!(
            block
                .as_chunks::<2>()
                .0
                .iter()
                .any(|frame| frame[0].abs() > 0.01),
            "the sample is audible"
        );
        assert!(stats.snapshot().max_peak > 0.01);
        renderer.handle(AudioCommand::NoteOff { slot: 0 });
        let mut silent = vec![1.0f32; 480 * 2];
        renderer.render(&mut silent);
        assert!(!renderer.voice_active(0));
        assert!(silent.iter().all(|sample| *sample == 0.0));
    }

    #[test]
    fn panic_stops_the_pad() {
        let (mut renderer, _) = sampled_renderer();
        renderer.handle(AudioCommand::NoteOn {
            slot: 0,
            velocity: 4_095,
        });
        renderer.handle(AudioCommand::Panic);
        let mut silent = vec![1.0f32; 480 * 2];
        renderer.render(&mut silent);
        assert!(!renderer.voice_active(0));
        assert!(silent.iter().all(|sample| *sample == 0.0));
    }

    #[test]
    fn a_velocity_of_zero_is_silent() {
        let (mut renderer, _) = sampled_renderer();
        renderer.handle(AudioCommand::NoteOn {
            slot: 0,
            velocity: 0,
        });
        let mut block = vec![1.0f32; 480 * 2];
        renderer.render(&mut block);
        assert!(block.iter().all(|sample| *sample == 0.0));
    }

    #[test]
    fn pad_pressure_uses_a_playable_curve() {
        assert_eq!(voice_gain(0), 0.0);
        assert_eq!(voice_gain(4_095), 1.0);
        assert!(voice_gain(900) > 0.4, "{}", voice_gain(900));
    }

    #[test]
    fn a_lost_stream_is_counted_once() {
        let stats = StreamStats::default();
        stats.error();
        stats.error();
        let snapshot = stats.snapshot();
        assert_eq!(snapshot.errors, 1);
        assert!(snapshot.fatal);
        assert!(stats.fatal());
    }

    #[test]
    fn xruns_are_separate_from_a_lost_stream() {
        let stats = StreamStats::default();
        stats.xrun();
        stats.xrun();
        let snapshot = stats.snapshot();
        assert_eq!(snapshot.xruns, 2);
        assert_eq!(snapshot.errors, 0);
        assert!(!snapshot.fatal);
    }

    #[test]
    fn the_gain_is_clamped() {
        assert!((db_to_linear(6.0) - 1.0).abs() < f32::EPSILON);
        assert!(db_to_linear(-120.0) < 0.01);
    }
}
