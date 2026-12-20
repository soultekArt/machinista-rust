//! The real-time renderer: a tone, the 16-pad sampler, the sequencer and a peak meter.
//!
//! The render function is a pure function of the renderer state and the incoming commands. It
//! allocates nothing, takes no locks, performs no I/O and does not log; the host runs it in the
//! `cpal` callback. Offline tests drive the same function.

use std::f32::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU32, AtomicU64, Ordering};

use machinista_seq::SequencePlan;

use crate::sampler::{EnvMode, MAX_VOICES, PadParams, Sampler};
use crate::wav::SampleBuffer;

/// The sample rate the tone generator uses as its default.
pub const TONE_HZ: f32 = 440.0;
/// Pending event capacity in the audio-side sequence clock (preallocated, no allocation).
pub const MAX_PENDING: usize = 4096;

/// One MIDI note emitted by the sequencer to the control thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MidiNote {
    /// MIDI channel 1-16.
    pub channel: u8,
    /// MIDI note 0-127.
    pub note: u8,
    /// Velocity 0-127.
    pub velocity: u8,
    /// True for note-on, false for note-off.
    pub on: bool,
}

/// One control-thread command, carried over an SPSC ring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AudioCommand {
    /// Start the test tone for `seconds` (clamped to at least one frame).
    ToneStart { seconds: f32 },
    /// Stop the test tone.
    ToneStop,
    /// Start a voice on `slot`; velocity is raw controller pressure (0-4095).
    NoteOn { slot: u8, velocity: u16 },
    /// Start a voice on `slot` with MIDI velocity (0-127) and a key for zone mapping.
    NoteOnAt { slot: u8, velocity: u16, key: u8 },
    /// Stop the voices on `slot`.
    NoteOff { slot: u8 },
    /// Stop every voice and the tone.
    Panic,
    /// Set the master gain in dB, clamped to the documented -60..0 range.
    SetGain(f32),
    /// Start/resume transport from the current tick.
    Play,
    /// Start transport with the plan's count-in bars before tick zero.
    PlayWithCountIn,
    /// Pause transport and release sequence gates.
    Stop,
    /// Reset the transport to tick zero and play.
    Restart,
    /// Seek to a timeline tick and reschedule.
    Seek(f64),
    /// Set the transport tempo in BPM.
    SetTempo(f64),
    /// Enable or disable the metronome.
    SetMetronome(bool),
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
    seq_tick: AtomicU64,
    seq_playing: AtomicU8,
    seq_count_in: AtomicU8,
    seq_overflow: AtomicU64,
    seq_emitted: AtomicU64,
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

/// Sequencer status copied from the atomics for the control thread.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SeqStatus {
    /// Current timeline tick (96 PPQ; negative during count-in).
    pub tick: f64,
    /// Transport running.
    pub playing: bool,
    /// Count-in still running (tick below zero).
    pub count_in: bool,
    /// Sequence clock overflow counter.
    pub overflow: u64,
    /// Notes emitted by the sequencer.
    pub emitted: u64,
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

    /// A copy of the sequencer status.
    pub fn seq_snapshot(&self) -> SeqStatus {
        SeqStatus {
            tick: f64::from_bits(self.seq_tick.load(Ordering::Relaxed)),
            playing: self.seq_playing.load(Ordering::Relaxed) != 0,
            count_in: self.seq_count_in.load(Ordering::Relaxed) != 0,
            overflow: self.seq_overflow.load(Ordering::Relaxed),
            emitted: self.seq_emitted.load(Ordering::Relaxed),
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

    fn set_sequence(&self, tick: f64, playing: bool, count_in: bool, overflow: u64, emitted: u64) {
        self.seq_tick.store(tick.to_bits(), Ordering::Relaxed);
        self.seq_playing.store(u8::from(playing), Ordering::Relaxed);
        self.seq_count_in
            .store(u8::from(count_in), Ordering::Relaxed);
        self.seq_overflow.store(overflow, Ordering::Relaxed);
        self.seq_emitted.store(emitted, Ordering::Relaxed);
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
    active: bool,
    pad: u16,
    zone: u16,
    position: f64,
    age: f64,
    release_age: Option<f64>,
    release_level: f32,
    gain: f32,
    pan: f32,
    key: u8,
    token: u64,
}

impl Default for Voice {
    fn default() -> Voice {
        Voice {
            active: false,
            pad: 0,
            zone: 0,
            position: 0.0,
            age: 0.0,
            release_age: None,
            release_level: 0.0,
            gain: 0.0,
            pan: 0.0,
            key: 60,
            token: 0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Pending {
    tick: f64,
    lane: u32,
    event: u32,
    gate: bool,
    token: u64,
    order: u64,
    midi: Option<MidiNote>,
}

impl Default for Pending {
    fn default() -> Pending {
        Pending {
            tick: 0.0,
            lane: 0,
            event: 0,
            gate: false,
            token: 0,
            order: 0,
            midi: None,
        }
    }
}

fn pending_less(a: &Pending, b: &Pending) -> bool {
    if a.tick != b.tick {
        return a.tick < b.tick;
    }
    if a.gate != b.gate {
        return !a.gate;
    }
    if a.lane != b.lane {
        return a.lane < b.lane;
    }
    a.order < b.order
}

struct SequencePlayer {
    plan: Option<Arc<SequencePlan>>,
    pending: Vec<Pending>,
    tick: f64,
    running: bool,
    tempo: f64,
    serial: u64,
    order: u64,
    random: u32,
    overflow: u64,
    emitted: u64,
    metronome: bool,
    metronome_level: u8,
    next_click: f64,
    click_remaining: u32,
    click_phase: f32,
    click_frequency: f32,
    click_gain: f32,
    midi_out: Option<rtrb::Producer<MidiNote>>,
}

impl Default for SequencePlayer {
    fn default() -> SequencePlayer {
        SequencePlayer {
            plan: None,
            pending: Vec::with_capacity(MAX_PENDING),
            tick: 0.0,
            running: false,
            tempo: 120.0,
            serial: 0,
            order: 0,
            random: 0x8423_71ab,
            overflow: 0,
            emitted: 0,
            metronome: false,
            metronome_level: 35,
            next_click: 0.0,
            click_remaining: 0,
            click_phase: 0.0,
            click_frequency: 1_000.0,
            click_gain: 0.0,
            midi_out: None,
        }
    }
}

/// The render graph: the test tone, the sampler/wav voices, transport and the master gain.
pub struct Renderer {
    sample_rate: u32,
    channels: usize,
    gain: f32,
    tone: Option<Tone>,
    sampler: Option<Arc<Sampler>>,
    voices: [Voice; MAX_VOICES],
    sequence: SequencePlayer,
    stats: Arc<StreamStats>,
}

impl Renderer {
    /// A renderer at `sample_rate`, writing `channels` interleaved samples. `sample` is the
    /// Milestone 1 single-pad sample (kept for `probe audio`).
    pub fn new(
        sample_rate: u32,
        channels: u16,
        gain_db: f32,
        sample: Option<Arc<SampleBuffer>>,
        stats: Arc<StreamStats>,
    ) -> Renderer {
        let sampler = sample.map(|sample| Arc::new(Sampler::legacy(sample, sample_rate)));
        Renderer::new_with_sampler(sample_rate, channels, gain_db, sampler, stats)
    }

    /// A renderer with a preloaded project sampler.
    pub fn new_with_sampler(
        sample_rate: u32,
        channels: u16,
        gain_db: f32,
        sampler: Option<Arc<Sampler>>,
        stats: Arc<StreamStats>,
    ) -> Renderer {
        Renderer {
            sample_rate,
            channels: usize::from(channels.max(1)),
            gain: db_to_linear(gain_db),
            tone: None,
            sampler,
            voices: [Voice::default(); MAX_VOICES],
            sequence: SequencePlayer::default(),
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
                trigger_note(
                    self.sampler.as_deref(),
                    &mut self.voices,
                    slot,
                    velocity,
                    None,
                    true,
                    0,
                );
            }
            AudioCommand::NoteOnAt {
                slot,
                velocity,
                key,
            } => {
                trigger_note(
                    self.sampler.as_deref(),
                    &mut self.voices,
                    slot,
                    velocity,
                    Some(key),
                    false,
                    0,
                );
            }
            AudioCommand::NoteOff { slot } => {
                release_slot(self.sampler.as_deref(), &mut self.voices, slot);
            }
            AudioCommand::Panic => {
                self.tone = None;
                for voice in &mut self.voices {
                    voice.active = false;
                }
                self.sequence.pending.clear();
            }
            AudioCommand::SetGain(gain_db) => self.gain = db_to_linear(gain_db),
            AudioCommand::Play => {
                self.sequence
                    .play(self.sampler.as_deref(), &mut self.voices, false);
            }
            AudioCommand::PlayWithCountIn => {
                self.sequence
                    .play(self.sampler.as_deref(), &mut self.voices, true);
            }
            AudioCommand::Stop => {
                self.sequence
                    .stop(self.sampler.as_deref(), &mut self.voices);
            }
            AudioCommand::Restart => {
                self.sequence
                    .restart(self.sampler.as_deref(), &mut self.voices);
            }
            AudioCommand::Seek(tick) => {
                self.sequence
                    .seek(self.sampler.as_deref(), &mut self.voices, tick);
            }
            AudioCommand::SetTempo(tempo) => {
                if tempo.is_finite() && tempo > 0.0 {
                    self.sequence.tempo = tempo;
                }
            }
            AudioCommand::SetMetronome(enabled) => {
                self.sequence.metronome = enabled;
            }
        }
    }

    /// Replace the immutable sampler; returns the old sampler for the control-thread retire ring.
    ///
    /// Existing voices are stopped so a swapped pad cannot keep reading the previous buffers.
    /// No allocation, lock, I/O or logging happens here.
    pub fn replace_sampler(&mut self, sampler: Arc<Sampler>) -> Option<Arc<Sampler>> {
        for voice in &mut self.voices {
            voice.active = false;
        }
        self.sampler.replace(sampler)
    }

    /// Replace the active immutable sequence plan; returns the old plan for the retire ring.
    pub fn replace_plan(&mut self, plan: Arc<SequencePlan>) -> Option<Arc<SequencePlan>> {
        self.sequence
            .replace_plan(plan, self.sampler.as_deref(), &mut self.voices)
    }

    /// Attach the control-thread MIDI output ring.
    pub fn set_midi_out(&mut self, producer: rtrb::Producer<MidiNote>) {
        self.sequence.midi_out = Some(producer);
    }

    /// Render one interleaved block. No allocation, lock, I/O or logging.
    pub fn render(&mut self, data: &mut [f32]) {
        let Renderer {
            sample_rate,
            channels,
            gain,
            tone,
            sampler,
            voices,
            sequence,
            stats,
        } = self;
        let channels = *channels;
        let rate = *sample_rate;
        let sampler_ref = sampler.as_deref();
        let mut peak = 0.0f32;
        for frame in data.chunks_exact_mut(channels) {
            sequence.advance_frame(rate, sampler_ref, voices);
            let click = sequence.next_click_sample(rate);
            let tone_sample = match tone.as_mut() {
                Some(tone) => tone.next(rate),
                None => 0.0,
            };
            let mut left = tone_sample + click;
            let mut right = tone_sample + click;
            if let Some(sampler) = sampler_ref {
                for voice in voices.iter_mut() {
                    if !voice.active {
                        continue;
                    }
                    let Some(pad) = sampler.pads.get(voice.pad as usize) else {
                        voice.active = false;
                        continue;
                    };
                    let Some(zone) = pad.zones.get(voice.zone as usize) else {
                        voice.active = false;
                        continue;
                    };
                    // Loop wrapping / end stop.
                    if zone.looping && zone.loop_end > zone.loop_start {
                        if voice.position >= zone.loop_end {
                            let length = zone.loop_end - zone.loop_start;
                            let over = (voice.position - zone.loop_end) % length;
                            voice.position = zone.loop_start + over;
                        }
                    } else if voice.position >= zone.end {
                        voice.active = false;
                        continue;
                    }
                    if voice.position < zone.start {
                        voice.position = zone.start;
                    }
                    let i0 = voice.position.max(0.0) as usize;
                    let fraction = (voice.position - i0 as f64) as f32;
                    let max_frame = zone.sample.frames().saturating_sub(1);
                    let i1 = (i0 + 1).min(max_frame);
                    let (l0, r0) = zone.sample.frame_at(i0);
                    let (l1, r1) = zone.sample.frame_at(i1);
                    let sample_l = l0 + (l1 - l0) * fraction;
                    let sample_r = r0 + (r1 - r0) * fraction;
                    let mut env = envelope_level(
                        &pad.params,
                        voice.age,
                        voice.release_age,
                        voice.release_level,
                    );
                    if zone.attack > 0.0 {
                        env *= (voice.age / zone.attack).clamp(0.0, 1.0) as f32;
                    }
                    if zone.decay > 0.0 {
                        let remaining = (zone.end - voice.position).max(0.0);
                        let decay_frames = f64::from(rate) * zone.decay;
                        env *= (remaining / decay_frames).clamp(0.0, 1.0) as f32;
                    }
                    let gain = voice.gain * env;
                    let pan = voice.pan.clamp(-1.0, 1.0);
                    let left_gain = if pan > 0.0 { 1.0 - pan } else { 1.0 };
                    let right_gain = if pan < 0.0 { 1.0 + pan } else { 1.0 };
                    left += sample_l * gain * left_gain;
                    right += sample_r * gain * right_gain;
                    let semitones = f64::from(i32::from(voice.key) - zone.root as i32)
                        + zone.tune
                        + pad.params.tune;
                    let step = 2f64.powf(semitones / 12.0) * zone.sample.sample_rate() as f64
                        / f64::from(rate);
                    voice.position += step;
                    voice.age += 1.0 / f64::from(rate);
                    if let Some(release_age) = voice.release_age.as_mut() {
                        *release_age += 1.0 / f64::from(rate);
                    }
                    let done = match pad.params.mode {
                        EnvMode::OneShot => false,
                        EnvMode::Ahd => {
                            let end = pad.params.attack + pad.params.hold + pad.params.decay;
                            voice.age > end
                        }
                        EnvMode::Adsr => {
                            voice
                                .release_age
                                .is_some_and(|age| age >= pad.params.release)
                                || envelope_level(
                                    &pad.params,
                                    voice.age,
                                    voice.release_age,
                                    voice.release_level,
                                ) <= 0.0
                        }
                    };
                    if done {
                        voice.active = false;
                    }
                }
            }
            let master_left = (left * *gain).clamp(-1.0, 1.0);
            let master_right = (right * *gain).clamp(-1.0, 1.0);
            let magnitude = master_left.abs().max(master_right.abs());
            if magnitude > peak {
                peak = magnitude;
            }
            match channels {
                1 => frame[0] = (master_left + master_right) * 0.5,
                _ => {
                    frame[0] = master_left;
                    if channels > 1 {
                        frame[1] = master_right;
                    }
                    for output in frame.iter_mut().skip(2) {
                        *output = 0.0;
                    }
                }
            }
        }
        // A trailing partial frame cannot happen with cpal, but never leave it uninitialised.
        if !data.len().is_multiple_of(channels) {
            let remainder = data.len() % channels;
            let start = data.len() - remainder;
            for output in &mut data[start..] {
                output_value_zero(output);
            }
        }
        stats.set_peak(peak);
        stats.set_sequence(
            sequence.tick,
            sequence.running,
            sequence.tick < 0.0,
            sequence.overflow,
            sequence.emitted,
        );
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

    /// Is any voice on `slot` active?
    pub fn voice_active(&self, slot: usize) -> bool {
        self.voices
            .iter()
            .any(|voice| voice.active && usize::from(voice.pad) == slot)
    }

    /// Number of active voices across all pads (diagnostics/tests).
    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|voice| voice.active).count()
    }

    /// Sequencer status sampled from the renderer (offline tests).
    pub fn sequence_status(&self) -> SeqStatus {
        SeqStatus {
            tick: self.sequence.tick,
            playing: self.sequence.running,
            count_in: self.sequence.tick < 0.0,
            overflow: self.sequence.overflow,
            emitted: self.sequence.emitted,
        }
    }
}

fn output_value_zero(output: &mut f32) {
    *output = 0.0;
}

impl SequencePlayer {
    fn replace_plan(
        &mut self,
        plan: Arc<SequencePlan>,
        sampler: Option<&Sampler>,
        voices: &mut [Voice],
    ) -> Option<Arc<SequencePlan>> {
        self.release_all_gates(sampler, voices);
        self.pending.clear();
        let old = self.plan.replace(plan);
        self.tempo = self.plan.as_ref().map(|plan| plan.tempo).unwrap_or(120.0);
        self.metronome = self.plan.as_ref().is_some_and(|plan| plan.metronome);
        self.metronome_level = self
            .plan
            .as_ref()
            .map(|plan| plan.metronome_level)
            .unwrap_or(35);
        if self.running {
            self.schedule_from(self.tick);
        }
        old
    }

    fn play(&mut self, sampler: Option<&Sampler>, voices: &mut [Voice], count_in: bool) {
        if self.plan.is_none() || self.running {
            return;
        }
        if count_in {
            let bars = self
                .plan
                .as_ref()
                .map(|plan| f64::from(plan.count_bars))
                .unwrap_or(1.0);
            self.tick = -(bars * 384.0);
        }
        self.running = true;
        self.schedule_from(self.tick);
        self.next_click = (self.tick / 96.0).ceil() * 96.0;
        let _ = (sampler, voices);
    }

    fn stop(&mut self, sampler: Option<&Sampler>, voices: &mut [Voice]) {
        self.running = false;
        self.release_all_gates(sampler, voices);
        self.pending.clear();
        self.click_remaining = 0;
    }

    fn restart(&mut self, sampler: Option<&Sampler>, voices: &mut [Voice]) {
        self.release_all_gates(sampler, voices);
        self.pending.clear();
        self.tick = 0.0;
        self.running = self.plan.is_some();
        self.schedule_from(0.0);
        self.next_click = 0.0;
    }

    fn seek(&mut self, sampler: Option<&Sampler>, voices: &mut [Voice], tick: f64) {
        self.release_all_gates(sampler, voices);
        self.pending.clear();
        self.tick = tick.max(0.0);
        if self.running {
            self.schedule_from(self.tick);
        }
        self.next_click = (self.tick / 96.0).ceil() * 96.0;
    }

    fn release_all_gates(&mut self, sampler: Option<&Sampler>, voices: &mut [Voice]) {
        for voice in voices.iter_mut() {
            if voice.active && voice.token != 0 {
                release_voice(sampler, voice);
            }
        }
    }

    fn schedule_from(&mut self, tick: f64) {
        let Some(plan) = self.plan.clone() else {
            return;
        };
        for lane_index in 0..plan.lanes.len() {
            self.schedule_lane(&plan, lane_index, tick);
        }
    }

    fn schedule_lane(&mut self, plan: &SequencePlan, lane_index: usize, tick: f64) {
        let Some(lane) = plan.lanes.get(lane_index) else {
            return;
        };
        if lane.events.is_empty() || lane.length <= 0.0 {
            return;
        }
        let target = tick.max(lane.start);
        if target >= lane.end - 1e-8 {
            return;
        }
        let base = lane.start - lane.offset;
        let cycle = base + ((target - base) / lane.length).floor() * lane.length;
        let mut event_index = 0usize;
        while event_index < lane.events.len()
            && cycle + f64::from(lane.events[event_index].tick) < target - 1e-8
        {
            event_index += 1;
        }
        let (next_tick, index) = if event_index < lane.events.len() {
            (
                cycle + f64::from(lane.events[event_index].tick),
                event_index,
            )
        } else {
            (cycle + lane.length + f64::from(lane.events[0].tick), 0)
        };
        if next_tick < lane.end - 1e-8 {
            let pending = Pending {
                tick: next_tick,
                lane: lane_index as u32,
                event: index as u32,
                gate: false,
                token: 0,
                order: self.order,
                midi: None,
            };
            self.order = self.order.wrapping_add(1);
            self.push_pending(pending);
        }
    }

    fn push_pending(&mut self, pending: Pending) {
        if self.pending.len() >= MAX_PENDING {
            self.overflow = self.overflow.saturating_add(1);
            return;
        }
        self.pending.push(pending);
        let mut index = self.pending.len() - 1;
        while index > 0 {
            let parent = (index - 1) / 2;
            if pending_less(&self.pending[index], &self.pending[parent]) {
                self.pending.swap(index, parent);
                index = parent;
            } else {
                break;
            }
        }
    }

    fn pop_pending(&mut self) -> Option<Pending> {
        if self.pending.is_empty() {
            return None;
        }
        let last = self.pending.pop().expect("non-empty");
        if self.pending.is_empty() {
            return Some(last);
        }
        let root = std::mem::replace(&mut self.pending[0], last);
        let mut index = 0usize;
        loop {
            let left = index * 2 + 1;
            let right = left + 1;
            let mut smallest = index;
            if left < self.pending.len()
                && pending_less(&self.pending[left], &self.pending[smallest])
            {
                smallest = left;
            }
            if right < self.pending.len()
                && pending_less(&self.pending[right], &self.pending[smallest])
            {
                smallest = right;
            }
            if smallest == index {
                break;
            }
            self.pending.swap(index, smallest);
            index = smallest;
        }
        Some(root)
    }

    fn advance_frame(&mut self, rate: u32, sampler: Option<&Sampler>, voices: &mut [Voice]) {
        if self.running {
            let plan_holder = self.plan.take();
            if let Some(plan) = plan_holder.as_ref() {
                let increment =
                    self.tempo * f64::from(machinista_core::PPQ) / (60.0 * f64::from(rate));
                while self
                    .pending
                    .first()
                    .is_some_and(|next| next.tick <= self.tick + 1e-8)
                {
                    let Some(pending) = self.pop_pending() else {
                        break;
                    };
                    if pending.gate {
                        for voice in voices.iter_mut() {
                            if voice.active && voice.token == pending.token {
                                release_voice(sampler, voice);
                            }
                        }
                        if let Some(midi) = pending.midi
                            && let Some(out) = self.midi_out.as_mut()
                        {
                            let _ = out.push(midi);
                        }
                        continue;
                    }
                    let Some(lane) = plan.lanes.get(pending.lane as usize) else {
                        continue;
                    };
                    let Some(event) = lane.events.get(pending.event as usize) else {
                        continue;
                    };
                    self.random ^= self.random << 13;
                    self.random ^= self.random >> 17;
                    self.random ^= self.random << 5;
                    if self.random % 100 < u32::from(event.probability) {
                        let gate_tick = (pending.tick + f64::from(event.length)).min(lane.end);
                        let token = (self.serial | (1u64 << 63)).wrapping_add(1);
                        self.serial = self.serial.wrapping_add(1);
                        let needed = event.hits.len() + 1;
                        if self.pending.len() + needed <= MAX_PENDING {
                            for hit in &event.hits {
                                trigger_note(
                                    sampler,
                                    voices,
                                    hit.slot,
                                    u16::from(hit.velocity),
                                    Some(hit.key),
                                    false,
                                    token,
                                );
                                self.emitted = self.emitted.saturating_add(1);
                            }
                            let mut gate_midi: Option<MidiNote> = None;
                            for hit in &event.hits {
                                if let Some(pad) =
                                    sampler.and_then(|sampler| sampler.pads.get(hit.slot as usize))
                                    && (pad.source_midi || pad.midi_send)
                                {
                                    let note_on = MidiNote {
                                        channel: pad.midi_channel,
                                        note: hit.key,
                                        velocity: hit.velocity,
                                        on: true,
                                    };
                                    if let Some(out) = self.midi_out.as_mut() {
                                        let _ = out.push(note_on);
                                    }
                                    if gate_midi.is_none() {
                                        gate_midi = Some(MidiNote {
                                            on: false,
                                            ..note_on
                                        });
                                    }
                                }
                            }
                            let gate = Pending {
                                tick: gate_tick,
                                lane: pending.lane,
                                event: 0,
                                gate: true,
                                token,
                                order: self.order,
                                midi: gate_midi,
                            };
                            self.order = self.order.wrapping_add(1);
                            self.push_pending(gate);
                        } else {
                            self.overflow = self.overflow.saturating_add(1);
                        }
                    }
                    let next_index = (pending.event as usize + 1) % lane.events.len();
                    let next_tick = pending.tick - f64::from(event.tick)
                        + f64::from(lane.events[next_index].tick)
                        + if next_index == 0 { lane.length } else { 0.0 };
                    if next_tick < lane.end - 1e-8 {
                        let pending = Pending {
                            tick: next_tick,
                            lane: pending.lane,
                            event: next_index as u32,
                            gate: false,
                            token: 0,
                            order: self.order,
                            midi: None,
                        };
                        self.order = self.order.wrapping_add(1);
                        self.push_pending(pending);
                    }
                }
                // Metronome (and count-in clicks).
                if self.metronome || self.tick < 0.0 {
                    let mut guard = 0;
                    while self.next_click <= self.tick + 1e-8 && guard < 8 {
                        guard += 1;
                        let accent = (self.next_click.rem_euclid(384.0)).abs() < 1e-6;
                        self.trigger_click(accent);
                        self.next_click += 96.0;
                    }
                }
                self.tick += increment;
            }
            self.plan = plan_holder;
        }
    }

    fn trigger_click(&mut self, accent: bool) {
        let level = f32::from(self.metronome_level) / 100.0;
        self.click_remaining = 192; // about 4 ms at 48 kHz; decays quickly
        self.click_phase = 0.0;
        self.click_frequency = if accent { 1_500.0 } else { 1_000.0 };
        self.click_gain = 0.25 * level.max(0.2);
    }

    fn next_click_sample(&mut self, rate: u32) -> f32 {
        if self.click_remaining == 0 {
            return 0.0;
        }
        self.click_remaining -= 1;
        let sample = self.click_phase.sin() * self.click_gain;
        self.click_phase += TAU * self.click_frequency / rate as f32;
        if self.click_phase >= TAU {
            self.click_phase -= TAU;
        }
        let decay = self.click_remaining as f32 / 192.0;
        sample * decay
    }
}

fn trigger_note(
    sampler: Option<&Sampler>,
    voices: &mut [Voice],
    slot: u8,
    velocity: u16,
    key: Option<u8>,
    pressure: bool,
    token: u64,
) {
    let Some(sampler) = sampler else {
        return;
    };
    let pad_index = usize::from(slot);
    let Some(pad) = sampler.pads.get(pad_index) else {
        return;
    };
    if pad.zones.is_empty() {
        return;
    }
    let velocity_127 = if pressure {
        ((f32::from(velocity) / 4_095.0).clamp(0.0, 1.0).sqrt() * 127.0).round() as i64
    } else {
        i64::from(velocity.min(127))
    };
    if velocity_127 <= 0 {
        return;
    }
    let velocity_gain = if pressure {
        voice_gain(velocity)
    } else {
        velocity_gain_midi(velocity.min(127) as u8)
    };
    if velocity_gain <= 0.0 {
        return;
    }
    let key = key.unwrap_or(pad.note);
    let active = voices
        .iter()
        .filter(|voice| voice.active && voice.pad == u16::from(slot))
        .count();
    let mut to_stop = active.saturating_sub(pad.params.polyphony.saturating_sub(1));
    while to_stop > 0 {
        let oldest = voices
            .iter_mut()
            .filter(|voice| voice.active && voice.pad == u16::from(slot))
            .max_by(|a, b| a.age.total_cmp(&b.age));
        if let Some(voice) = oldest {
            voice.active = false;
        } else {
            break;
        }
        to_stop -= 1;
    }
    for (zone_index, zone) in pad.zones.iter().enumerate() {
        if i64::from(key) < zone.key_lo
            || i64::from(key) > zone.key_hi
            || velocity_127 < zone.vel_lo
            || velocity_127 > zone.vel_hi
        {
            continue;
        }
        let free = voices
            .iter()
            .position(|voice| !voice.active)
            .or_else(|| {
                voices
                    .iter()
                    .enumerate()
                    .filter(|(_, voice)| voice.active && voice.pad == u16::from(slot))
                    .max_by(|a, b| a.1.age.total_cmp(&b.1.age))
                    .map(|(index, _)| index)
            })
            .or_else(|| {
                voices
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1.age.total_cmp(&b.1.age))
                    .map(|(index, _)| index)
            });
        let Some(index) = free else {
            continue;
        };
        let pan = (zone.pan + pad.pad_pan + pad.params.pan).clamp(-1.0, 1.0);
        voices[index] = Voice {
            active: true,
            pad: u16::from(slot),
            zone: zone_index as u16,
            position: zone.start,
            age: 0.0,
            release_age: None,
            release_level: 0.0,
            gain: velocity_gain * pad.pad_gain * pad.params.gain * zone.gain,
            pan,
            key,
            token,
        };
    }
}

fn release_slot(sampler: Option<&Sampler>, voices: &mut [Voice], slot: u8) {
    for voice in voices.iter_mut() {
        if voice.active && voice.pad == u16::from(slot) {
            release_voice(sampler, voice);
        }
    }
}

fn release_voice(sampler: Option<&Sampler>, voice: &mut Voice) {
    let Some(sampler) = sampler else {
        voice.active = false;
        return;
    };
    let mode = sampler
        .pads
        .get(voice.pad as usize)
        .map(|pad| pad.params.mode)
        .unwrap_or(EnvMode::OneShot);
    if mode == EnvMode::Adsr {
        if voice.release_age.is_none() {
            let Some(pad) = sampler.pads.get(voice.pad as usize) else {
                voice.active = false;
                return;
            };
            voice.release_level = envelope_level(
                &pad.params,
                voice.age,
                voice.release_age,
                voice.release_level,
            );
            voice.release_age = Some(0.0);
        }
    } else {
        voice.active = false;
    }
}

fn envelope_level(
    params: &PadParams,
    age: f64,
    release_age: Option<f64>,
    release_level: f32,
) -> f32 {
    if params.mode == EnvMode::OneShot {
        return 1.0;
    }
    if let Some(release) = release_age {
        let span = params.release.max(0.00001);
        return release_level * (1.0 - release as f32 / span as f32).max(0.0);
    }
    if params.attack > 0.0 && age < params.attack {
        return (age / params.attack) as f32;
    }
    let t = age - params.attack;
    match params.mode {
        EnvMode::OneShot => 1.0,
        EnvMode::Ahd => {
            if t < params.hold {
                1.0
            } else {
                (1.0 - (t - params.hold) / params.decay.max(0.00001)).max(0.0) as f32
            }
        }
        EnvMode::Adsr => {
            if t < params.decay {
                1.0 - (1.0 - params.sustain) * (t / params.decay.max(0.00001)) as f32
            } else {
                params.sustain
            }
        }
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

fn velocity_gain_midi(velocity: u8) -> f32 {
    (f32::from(velocity) / 127.0).clamp(0.0, 1.0).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn renderer(rate: u32, stats: Arc<StreamStats>) -> Renderer {
        Renderer::new(rate, 2, 0.0, None, stats)
    }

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
