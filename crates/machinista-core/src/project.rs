//! Lossless typed `schema_version: 1` project documents.
//!
//! Milestone 2 models the song fields playback and the library need (groups, pads, patterns,
//! events, scenes, song, timing, groove, clip arrangement, automation, presets' project shape)
//! while preserving every unknown field at every depth. Validation mirrors the original
//! `app/model.py` validators; absence of an optional JSON field is preserved (optional fields are
//! `Option` and skipped when absent).

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value};
use thiserror::Error;

/// The only schema this milestone reads and writes.
pub const SCHEMA_VERSION: u32 = 1;
/// Internal ticks per quarter note (`app/timing.py`).
pub const PPQ: u32 = 96;
/// Ticks per 16th step (four per quarter note).
pub const STEP_BASE: u32 = 24;
/// Maximum groups accepted by the original model (`app/layout.py::MAX_GROUPS`); this milestone
/// keeps the 8-16 project bank limit from FEATURE.md section 8.
pub const MAX_GROUPS: usize = 16;
/// Maximum pattern steps (4096 sixteenths).
pub const MAX_PATTERN_STEPS: usize = 4096;
/// Maximum clip timeline ticks (`app/clip_arranger.py::MAX_TICKS`).
pub const MAX_CLIP_TICKS: i64 = 384 * 1024;
/// Maximum clip count (`app/clip_arranger.py::MAX_CLIPS`).
pub const MAX_CLIPS: usize = 512;

/// A project document with typed song fields and a flattened catch-all of unknown top-level keys.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectDocument {
    /// The format version; must be 1.
    pub schema_version: u32,
    /// The project name, 1-32 characters.
    pub name: String,
    /// Tempo in beats per minute, 40-240; the JSON number form is preserved.
    pub tempo: Number,
    /// The pad banks.
    #[serde(default)]
    pub groups: Vec<Group>,
    /// Scene grid: one nullable pattern index per group.
    #[serde(default)]
    pub scenes: Vec<Vec<Option<usize>>>,
    /// Ordered scene indices for the song, if present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub song: Option<Vec<usize>>,
    /// Pattern/transport timing settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timing: Option<TimingSettings>,
    /// Project-level groove.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groove: Option<GrooveSettings>,
    /// Master gain when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gain: Option<Number>,
    /// Master routing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routing: Option<RoutingSettings>,
    /// Bus layout version (defaults to 2 in the original validation).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bus_layout: Option<u32>,
    /// Scene creation metadata, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_created: Option<Value>,
    /// Recorded scene lengths, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_lengths: Option<Value>,
    /// Arpeggiator settings, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arp: Option<Value>,
    /// Repeat presets, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat_presets: Option<Value>,
    /// Sampling capture settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sampling: Option<SamplingSettings>,
    /// Master automation lanes keyed `pattern:bus:kind:slot:key`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master_automation: Option<BTreeMap<String, AutomationLane>>,
    /// Arrangement automation lanes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrangement_automation: Option<BTreeMap<String, AutomationLane>>,
    /// Clip arrangement state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrangement: Option<Arrangement>,
    /// Optional stable project file id (`PROJECT-0001`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_id: Option<String>,
    /// Unknown top-level fields, preserved verbatim.
    #[serde(flatten)]
    extra: Map<String, Value>,
}

/// One of the 8-16 pad banks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Group {
    /// Exactly 16 pads.
    #[serde(default)]
    pub pads: Vec<Pad>,
    /// 16-1024 patterns, each 16 boolean lanes of equal length.
    #[serde(default)]
    pub patterns: Vec<Pattern>,
    /// Per-pattern step count overrides, keyed by decimal pattern index.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern_lengths: Option<BTreeMap<String, usize>>,
    /// Pattern creation markers, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern_created: Option<Value>,
    /// Step-quantized note properties keyed `pattern:pad:step`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub events: Option<BTreeMap<String, NoteEvent>>,
    /// Fine-position events keyed `pattern:pad:tick` (tick not on a 24-tick step).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_events: Option<BTreeMap<String, NoteEvent>>,
    /// Per-pad automation lanes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub automation: Option<BTreeMap<String, AutomationLane>>,
    /// Group groove.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groove: Option<GrooveSettings>,
    /// Group mute/solo flags used by playback when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mute: Option<bool>,
    /// Group solo flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solo: Option<bool>,
    /// Group performance data, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance: Option<Value>,
    /// Group plug-ins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugins: Option<Vec<PluginRef>>,
    /// Group macros, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macros: Option<Map<String, Value>>,
    /// Group routing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routing: Option<RoutingSettings>,
    /// Unknown group fields, preserved verbatim.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One pattern: 16 lanes of booleans, one per pad.
pub type Pattern = Vec<Vec<bool>>;

/// One sampler pad/track.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pad {
    /// `null` or a sample path; `Option<Value>` distinguishes absent from JSON null.
    #[serde(
        default,
        deserialize_with = "deserialize_present_value",
        skip_serializing_if = "Option::is_none"
    )]
    pub sample: Option<Value>,
    /// Trim start frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<Number>,
    /// Trim end frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<Number>,
    /// Pad gain 0-100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gain: Option<Number>,
    /// Mute flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mute: Option<bool>,
    /// Solo flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solo: Option<bool>,
    /// Display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `SAMPLE` or `MIDI`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// MIDI note 0-127 (default 36 + slot).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<Number>,
    /// MIDI channel 1-16.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<Number>,
    /// Layered sampler zones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zones: Option<Vec<Zone>>,
    /// Sampler voice parameters for this pad (typed map validated against the original bounds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sampler: Option<SamplerSettings>,
    /// Audio-loop configuration, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_loop: Option<Map<String, Value>>,
    /// Pad routing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routing: Option<RoutingSettings>,
    /// Pad plug-in references.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugins: Option<Vec<PluginRef>>,
    /// Pad macros, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub macros: Option<Map<String, Value>>,
    /// Slice ranges, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slices: Option<Vec<Vec<i64>>>,
    /// Slice source, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slice_source: Option<Map<String, Value>>,
    /// Slice mode, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slice_mode: Option<String>,
    /// Slice options, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slice_options: Option<Map<String, Value>>,
    /// Pad groove.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groove: Option<GrooveSettings>,
    /// Unknown pad fields, preserved verbatim.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Pad {
    /// The stored sample path, if the field is a string.
    pub fn sample_path(&self) -> Option<&str> {
        self.sample.as_ref().and_then(Value::as_str)
    }
    /// Trim start (default 0).
    pub fn start_frame(&self) -> u64 {
        self.start.as_ref().and_then(Number::as_u64).unwrap_or(0)
    }
    /// Trim end (default 0 meaning the whole sample).
    pub fn end_frame(&self) -> u64 {
        self.end.as_ref().and_then(Number::as_u64).unwrap_or(0)
    }
    /// Pad gain 0-100 (default 80).
    pub fn gain_percent(&self) -> f64 {
        self.gain.as_ref().and_then(Number::as_f64).unwrap_or(80.0)
    }
    /// Mute flag (default false).
    pub fn muted(&self) -> bool {
        self.mute.unwrap_or(false)
    }
    /// Solo flag (default false).
    pub fn soloed(&self) -> bool {
        self.solo.unwrap_or(false)
    }
    /// Pad source (`SAMPLE` default).
    pub fn source_kind(&self) -> &str {
        self.source.as_deref().unwrap_or("SAMPLE")
    }
    /// Pad MIDI note (default 36 + slot when slot is known by the caller).
    pub fn midi_note(&self) -> Option<u8> {
        self.note
            .as_ref()
            .and_then(Number::as_u64)
            .map(|value| value as u8)
    }
    /// Pad MIDI channel (default 1).
    pub fn midi_channel(&self) -> u8 {
        self.channel.as_ref().and_then(Number::as_u64).unwrap_or(1) as u8
    }
}

/// One sampler zone inside a pad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    /// Zone sample path.
    pub sample: String,
    /// Trim start frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<Number>,
    /// Trim end frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<Number>,
    /// Forward loop switch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#loop: Option<bool>,
    /// Loop start frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loop_start: Option<Number>,
    /// Loop end frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loop_end: Option<Number>,
    /// Crossfade frames.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xfade: Option<Number>,
    /// Tuning in semitones, -48..48.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tune: Option<Number>,
    /// Zone gain 0..200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gain: Option<Number>,
    /// Pan -100..100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pan: Option<Number>,
    /// Root MIDI note 0..127.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<Number>,
    /// Attack ms 0..10000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack: Option<Number>,
    /// Decay ms 0..10000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decay: Option<Number>,
    /// Key range low.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_lo: Option<Number>,
    /// Key range high.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_hi: Option<Number>,
    /// Velocity range low.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vel_lo: Option<Number>,
    /// Velocity range high.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vel_hi: Option<Number>,
    /// Unknown zone fields, preserved.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Zone {
    fn int(field: &Option<Number>, default: i64) -> i64 {
        field.as_ref().and_then(Number::as_i64).unwrap_or(default)
    }
    fn float(field: &Option<Number>, default: f64) -> f64 {
        field.as_ref().and_then(Number::as_f64).unwrap_or(default)
    }
    /// Start frame (default 0).
    pub fn start_frame(&self) -> i64 {
        Self::int(&self.start, 0)
    }
    /// End frame (default 0 = sample end).
    pub fn end_frame(&self) -> i64 {
        Self::int(&self.end, 0)
    }
    /// Loop enabled.
    pub fn looping(&self) -> bool {
        self.r#loop.unwrap_or(false)
    }
    /// Loop start frame.
    pub fn loop_start_frame(&self) -> i64 {
        Self::int(&self.loop_start, self.start_frame())
    }
    /// Loop end frame.
    pub fn loop_end_frame(&self) -> i64 {
        Self::int(&self.loop_end, self.end_frame())
    }
    /// Crossfade frames.
    pub fn xfade_frames(&self) -> i64 {
        Self::int(&self.xfade, 0)
    }
    /// Tune in semitones.
    pub fn tune_semitones(&self) -> f64 {
        Self::float(&self.tune, 0.0)
    }
    /// Gain percent.
    pub fn gain_percent(&self) -> f64 {
        Self::float(&self.gain, 100.0)
    }
    /// Pan -100..100.
    pub fn pan_percent(&self) -> f64 {
        Self::float(&self.pan, 0.0)
    }
    /// Root note.
    pub fn root_note(&self) -> i64 {
        Self::int(&self.root, 60)
    }
    /// Attack milliseconds.
    pub fn attack_ms(&self) -> f64 {
        Self::float(&self.attack, 0.0)
    }
    /// Decay milliseconds.
    pub fn decay_ms(&self) -> f64 {
        Self::float(&self.decay, 0.0)
    }
    /// Key low.
    pub fn key_low(&self) -> i64 {
        Self::int(&self.key_lo, 0)
    }
    /// Key high.
    pub fn key_high(&self) -> i64 {
        Self::int(&self.key_hi, 127)
    }
    /// Velocity low.
    pub fn velocity_low(&self) -> i64 {
        Self::int(&self.vel_lo, 1)
    }
    /// Velocity high.
    pub fn velocity_high(&self) -> i64 {
        Self::int(&self.vel_hi, 127)
    }
}

/// Sampler voice parameters. Known fields are validated; unknown keys stay preserved.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SamplerSettings {
    /// Raw JSON object; use the typed getters.
    pub values: Map<String, Value>,
}

impl SamplerSettings {
    /// Look up a numeric value with a default.
    pub fn number(&self, key: &str, default: f64) -> f64 {
        self.values
            .get(key)
            .and_then(Value::as_f64)
            .unwrap_or(default)
    }
    /// Look up an integer value with a default.
    pub fn integer(&self, key: &str, default: i64) -> i64 {
        self.values
            .get(key)
            .and_then(Value::as_i64)
            .unwrap_or(default)
    }
    /// Look up a string value with a default.
    pub fn text<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.values
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or(default)
    }
    /// Look up a boolean value with a default.
    pub fn flag(&self, key: &str, default: bool) -> bool {
        self.values
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(default)
    }
}

/// A plug-in reference/state; unknown fields preserved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginRef {
    /// Plug-in URI.
    pub uri: String,
    /// Optional saved state path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Inline controls map, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controls: Option<Map<String, Value>>,
    /// Sidechain source, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sidechain: Option<String>,
    /// Remaining fields, preserved.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One note event's properties (`events` or `extra_events`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NoteEvent {
    /// MIDI-style velocity 1-127.
    pub velocity: u8,
    /// Probability 0-100.
    #[serde(default = "default_probability")]
    pub probability: u8,
    /// Gate length in ticks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<u32>,
    /// Optional note override 0-127.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<u8>,
    /// Polyphonic extra voices, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poly: Option<BTreeMap<String, Value>>,
    /// Chord notes, preserved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chord: Option<Vec<u8>>,
    /// Unknown event fields, preserved.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

fn deserialize_present_value<'de, D>(deserializer: D) -> Result<Option<Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Value::deserialize(deserializer).map(Some)
}

fn default_probability() -> u8 {
    100
}

/// Timing settings; absent fields are preserved as absent.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TimingSettings {
    /// Grid rate name (`1/16`, ...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid: Option<String>,
    /// Grid on/off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid_on: Option<bool>,
    /// Nudge rate name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nudge: Option<String>,
    /// Swing amount 0-100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swing: Option<u8>,
    /// Quantize strength 0-100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strength: Option<u8>,
    /// Quantize target (`GROUP` or `SOUND`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Metronome switch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metro: Option<bool>,
    /// Metronome level 0-100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metro_level: Option<u8>,
    /// Count-in bars (1, 2 or 4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count_bars: Option<u8>,
    /// Quantize recording switch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_quantize: Option<bool>,
    /// Unknown timing fields, preserved.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl TimingSettings {
    /// Grid rate (default `1/16`).
    pub fn grid_rate(&self) -> &str {
        self.grid.as_deref().unwrap_or("1/16")
    }
    /// Metronome enabled (default false).
    pub fn metronome(&self) -> bool {
        self.metro.unwrap_or(false)
    }
    /// Metronome level 0-100 (default 35).
    pub fn metronome_level(&self) -> u8 {
        self.metro_level.unwrap_or(35)
    }
    /// Count-in bars (default 1).
    pub fn count_bars_value(&self) -> u8 {
        self.count_bars.unwrap_or(1)
    }
    /// Swing amount (default 0).
    pub fn swing_amount(&self) -> u8 {
        self.swing.unwrap_or(0)
    }
}

/// Groove settings; absent fields preserved.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GrooveSettings {
    /// Groove amount 0-100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<u8>,
    /// Groove cycle (`1/1`, `1/2`, `1/4`, `1/8`, `1/16`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycle: Option<String>,
    /// Invert direction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invert: Option<bool>,
    /// Unknown groove fields, preserved.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl GrooveSettings {
    /// Amount with a fallback.
    pub fn amount_or(&self, default: u8) -> u8 {
        self.amount.unwrap_or(default)
    }
    /// Cycle with a fallback.
    pub fn cycle_or<'a>(&'a self, default: &'a str) -> &'a str {
        self.cycle.as_deref().unwrap_or(default)
    }
    /// Invert with a fallback.
    pub fn invert_or(&self, default: bool) -> bool {
        self.invert.unwrap_or(default)
    }
}

/// A routing target's settings; absent fields preserved and validated when present.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RoutingSettings {
    /// Main destination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dest: Option<String>,
    /// Pan -100..100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pan: Option<Number>,
    /// Aux 1 destination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aux1_dest: Option<String>,
    /// Aux 1 level 0..100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aux1_level: Option<Number>,
    /// Aux 1 pre-fader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aux1_pre: Option<bool>,
    /// Aux 2 destination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aux2_dest: Option<String>,
    /// Aux 2 level 0..100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aux2_level: Option<Number>,
    /// Aux 2 pre-fader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aux2_pre: Option<bool>,
    /// MIDI send switch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub midi_send: Option<bool>,
    /// MIDI target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub midi_target: Option<String>,
    /// Input source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    /// Input gain 0..200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_gain: Option<Number>,
    /// Unknown routing fields, preserved.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Sampling capture settings; absent fields preserved.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SamplingSettings {
    /// Capture source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Capture mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Bars setting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bars: Option<Value>,
    /// Threshold -60..0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold: Option<i64>,
    /// Monitor flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monitor: Option<bool>,
    /// Input channel name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    /// Unknown sampling fields, preserved.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Clip arrangement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Arrangement {
    /// `SCENES` or `CLIPS`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Clip list; absent preserved as absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clips: Option<Vec<Clip>>,
    /// Unknown arrangement fields, preserved.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One clip placed on the arrangement timeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    /// 32 lowercase hex characters.
    pub id: String,
    /// Group index.
    pub group: i64,
    /// Pattern index.
    pub pattern: i64,
    /// Start tick.
    pub start: i64,
    /// Length in ticks.
    pub length: i64,
    /// Source offset in ticks.
    pub offset: i64,
    /// Unknown clip fields, preserved.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One automation lane.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutomationLane {
    /// Base value.
    pub base: Value,
    /// Point map keyed by decimal tick.
    pub points: BTreeMap<String, Value>,
    /// Optional enable flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Optional plug-in URI for plug-in lanes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
    /// Unknown lane fields, preserved.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl ProjectDocument {
    /// Parse, validate and deserialize a project document.
    pub fn from_json(text: &str, source: &str) -> Result<ProjectDocument, ProjectError> {
        let value: Value = serde_json::from_str(text).map_err(|error| ProjectError::Json {
            name: source.to_owned(),
            message: error.to_string(),
        })?;
        let document: ProjectDocument =
            serde_json::from_value(value).map_err(|error| ProjectError::Json {
                name: source.to_owned(),
                message: error.to_string(),
            })?;
        document.validate(source)?;
        Ok(document)
    }

    /// Read, validate and deserialize a project file.
    pub fn load(path: &Path) -> Result<ProjectDocument, ProjectError> {
        let text = fs::read_to_string(path).map_err(|source| ProjectError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        ProjectDocument::from_json(&text, &path.display().to_string())
    }

    /// Serialize with the original format's indentation and a trailing newline.
    pub fn to_json(&self) -> Result<String, ProjectError> {
        let mut text = serde_json::to_string_pretty(self).map_err(|error| ProjectError::Json {
            name: "the project".to_owned(),
            message: error.to_string(),
        })?;
        text.push('\n');
        Ok(text)
    }

    /// Write the document atomically (temp, fsync, rename, directory fsync).
    pub fn save(&self, path: &Path) -> Result<(), ProjectError> {
        let text = self.to_json()?;
        save_atomic(path, &text)
    }

    /// Validate the model against the original project limits.
    pub fn validate(&self, source: &str) -> Result<(), ProjectError> {
        let invalid = |field: &'static str, message: String| ProjectError::Invalid {
            name: source.to_owned(),
            field,
            message,
        };
        if self.schema_version != SCHEMA_VERSION {
            return Err(invalid(
                "schema_version",
                "only schema_version 1 is supported".to_owned(),
            ));
        }
        let Some(tempo) = self.tempo.as_f64() else {
            return Err(invalid("tempo", "must be a number".to_owned()));
        };
        if !tempo.is_finite() || !(40.0..=240.0).contains(&tempo) {
            return Err(invalid("tempo", "must be between 40 and 240".to_owned()));
        }
        if !valid_name(&self.name) {
            return Err(invalid(
                "name",
                "must be 1-32 characters of A-Z, a-z, 0-9, space, underscore or dash".to_owned(),
            ));
        }
        if !(8..=MAX_GROUPS).contains(&self.groups.len()) {
            return Err(invalid(
                "groups",
                format!("must hold 8-{MAX_GROUPS} groups"),
            ));
        }
        if !(16..=1_024).contains(&self.scenes.len()) {
            return Err(invalid("scenes", "must hold 16-1024 scenes".to_owned()));
        }
        let mut max_patterns = Vec::with_capacity(self.groups.len());
        for (index, group) in self.groups.iter().enumerate() {
            validate_group(group, index, &mut max_patterns)?;
        }
        // scenes validate against each group's pattern count
        for (index, scene) in self.scenes.iter().enumerate() {
            if scene.len() != self.groups.len() {
                return Err(invalid(
                    "scenes",
                    format!("scene {index} must hold one entry per group"),
                ));
            }
            for (group, pattern) in scene.iter().enumerate() {
                if let Some(pattern) = pattern
                    && *pattern >= max_patterns[group]
                {
                    return Err(invalid(
                        "scenes",
                        format!("scene {index} group {group} points beyond its patterns"),
                    ));
                }
            }
        }
        if let Some(song) = &self.song {
            if song.len() > 1_024 {
                return Err(invalid("song", "must hold at most 1024 scenes".to_owned()));
            }
            for (index, scene) in song.iter().enumerate() {
                if *scene >= self.scenes.len() {
                    return Err(invalid(
                        "song",
                        format!("song entry {index} points beyond the scenes"),
                    ));
                }
            }
        }
        if let Some(file_id) = &self.file_id
            && !valid_file_id(file_id)
        {
            return Err(invalid("file_id", "must look like PROJECT-0001".to_owned()));
        }
        if let Some(timing) = &self.timing {
            validate_timing(timing).map_err(|message| invalid("timing", message))?;
        }
        if let Some(groove) = &self.groove {
            validate_groove(groove).map_err(|message| invalid("groove", message))?;
        }
        validate_routing(self.routing.as_ref(), "routing").map_err(|m| invalid("routing", m))?;
        if let Some(sampling) = &self.sampling {
            validate_sampling(sampling).map_err(|m| invalid("sampling", m))?;
        }
        if let Some(arrangement) = &self.arrangement {
            validate_arrangement(self, arrangement)
                .map_err(|message| invalid("arrangement", message))?;
        }
        if let Some(lanes) = &self.master_automation {
            validate_automation(lanes, &max_patterns, true, "master_automation")
                .map_err(|message| invalid("master_automation", message))?;
        }
        if let Some(lanes) = &self.arrangement_automation {
            validate_automation(lanes, &[16_384], true, "arrangement_automation")
                .map_err(|message| invalid("arrangement_automation", message))?;
        }
        Ok(())
    }

    /// Unknown top-level fields preserved verbatim.
    pub fn extra(&self) -> &Map<String, Value> {
        &self.extra
    }

    /// How many top-level fields are preserved unmodelled.
    pub fn preserved_fields(&self) -> usize {
        self.extra.len()
    }

    /// The groups array.
    pub fn groups(&self) -> Option<&Vec<Group>> {
        Some(&self.groups)
    }

    /// The scenes array.
    pub fn scenes(&self) -> Option<&Vec<Vec<Option<usize>>>> {
        Some(&self.scenes)
    }

    /// The song array.
    pub fn song(&self) -> Option<&Vec<usize>> {
        self.song.as_ref()
    }
}

fn validate_group(
    group: &Group,
    index: usize,
    max_patterns: &mut Vec<usize>,
) -> Result<(), ProjectError> {
    let invalid = |field: &'static str, message: String| ProjectError::Invalid {
        name: "the project".to_owned(),
        field,
        message,
    };
    if group.pads.len() != 16 {
        return Err(invalid(
            "groups",
            format!("group {index} must have 16 pads"),
        ));
    }
    if !(16..=1_024).contains(&group.patterns.len()) {
        return Err(invalid(
            "groups",
            format!("group {index} must have 16-1024 patterns"),
        ));
    }
    let mut steps = None;
    for (pattern_index, pattern) in group.patterns.iter().enumerate() {
        if pattern.len() != 16 {
            return Err(invalid(
                "patterns",
                format!("group {index} pattern {pattern_index} must have 16 lanes"),
            ));
        }
        let length = pattern[0].len();
        if !(1..=MAX_PATTERN_STEPS).contains(&length) {
            return Err(invalid(
                "patterns",
                format!("group {index} pattern {pattern_index} must have 1-4096 steps"),
            ));
        }
        for lane in pattern {
            if lane.len() != length {
                return Err(invalid(
                    "patterns",
                    format!("group {index} pattern {pattern_index} lanes differ in length"),
                ));
            }
        }
        if group.pattern_lengths.as_ref().is_some_and(|_| true) {
            // checked below together with index bounds
        }
        steps = Some(length);
    }
    let _ = steps;
    if let Some(lengths) = &group.pattern_lengths {
        for (key, value) in lengths {
            let Ok(pattern) = key.parse::<usize>() else {
                return Err(invalid(
                    "pattern_lengths",
                    format!("group {index} key {key} is not a pattern index"),
                ));
            };
            let Some(pattern_ref) = group.patterns.get(pattern) else {
                return Err(invalid(
                    "pattern_lengths",
                    format!("group {index} pattern_lengths key {key} is out of range"),
                ));
            };
            let max = pattern_ref[0].len();
            if !(1..=max).contains(value) {
                return Err(invalid(
                    "pattern_lengths",
                    format!("group {index} pattern_lengths {key}={value} is outside 1..={max}"),
                ));
            }
        }
    }
    if let Some(created) = &group.pattern_created {
        let Some(list) = created.as_array() else {
            return Err(invalid(
                "pattern_created",
                format!("group {index} pattern_created must be an array"),
            ));
        };
        for value in list {
            let Some(value) = value.as_u64() else {
                return Err(invalid(
                    "pattern_created",
                    format!("group {index} pattern_created entries must be integers"),
                ));
            };
            if value as usize >= group.patterns.len() {
                return Err(invalid(
                    "pattern_created",
                    format!("group {index} pattern_created index out of range"),
                ));
            }
        }
    }
    if let Some(groove) = &group.groove {
        validate_groove(groove).map_err(|m| invalid("groove", format!("group {index}: {m}")))?;
    }
    if let Some(plugins) = &group.plugins {
        validate_plugins(plugins, &format!("group {index}"))?;
    }
    if let Some(routing) = &group.routing {
        validate_routing(Some(routing), "routing")
            .map_err(|m| invalid("routing", format!("group {index}: {m}")))?;
    }
    if let Some(events) = &group.events {
        for (key, event) in events {
            let parts: Vec<&str> = key.split(':').collect();
            if parts.len() != 3 {
                return Err(invalid(
                    "events",
                    format!("group {index} event key {key} is not pattern:pad:step"),
                ));
            }
            let (pat, pad, step) = (
                parts[0].parse::<usize>().ok(),
                parts[1].parse::<usize>().ok(),
                parts[2].parse::<usize>().ok(),
            );
            let (Some(pat), Some(pad), Some(step)) = (pat, pad, step) else {
                return Err(invalid(
                    "events",
                    format!("group {index} event key {key} is not numeric"),
                ));
            };
            let Some(pattern) = group.patterns.get(pat) else {
                return Err(invalid(
                    "events",
                    format!("group {index} event key {key} pattern out of range"),
                ));
            };
            if pad >= 16 || step >= pattern[0].len() {
                return Err(invalid(
                    "events",
                    format!("group {index} event key {key} outside pattern"),
                ));
            }
            validate_event(event, &format!("group {index} event {key}"))?;
        }
    }
    if let Some(events) = &group.extra_events {
        for (key, event) in events {
            let parts: Vec<&str> = key.split(':').collect();
            if parts.len() != 3 {
                return Err(invalid(
                    "extra_events",
                    format!("group {index} extra event key {key} is not pattern:pad:tick"),
                ));
            }
            let (pat, pad, tick) = (
                parts[0].parse::<usize>().ok(),
                parts[1].parse::<usize>().ok(),
                parts[2].parse::<u32>().ok(),
            );
            let (Some(pat), Some(pad), Some(tick)) = (pat, pad, tick) else {
                return Err(invalid(
                    "extra_events",
                    format!("group {index} extra event key {key} is not numeric"),
                ));
            };
            let Some(pattern) = group.patterns.get(pat) else {
                return Err(invalid(
                    "extra_events",
                    format!("group {index} extra event key {key} pattern out of range"),
                ));
            };
            if pad >= 16 || tick >= (pattern[0].len() as u32) * STEP_BASE || tick % STEP_BASE == 0 {
                return Err(invalid(
                    "extra_events",
                    format!("group {index} extra event key {key} outside pattern"),
                ));
            }
            validate_event(event, &format!("group {index} extra event {key}"))?;
        }
    }
    if let Some(lanes) = &group.automation {
        let pattern_steps: Vec<usize> = group
            .patterns
            .iter()
            .map(|pattern| pattern[0].len())
            .collect();
        validate_automation(lanes, &pattern_steps, false, "automation")
            .map_err(|m| invalid("automation", format!("group {index}: {m}")))?;
    }
    for (slot, pad) in group.pads.iter().enumerate() {
        validate_pad(pad, index, slot)?;
    }
    max_patterns.push(group.patterns.len());
    Ok(())
}

fn validate_event(event: &NoteEvent, label: &str) -> Result<(), ProjectError> {
    if !(1..=127).contains(&event.velocity) {
        return Err(ProjectError::Invalid {
            name: "the project".to_owned(),
            field: "events",
            message: format!("{label}: velocity must be 1-127"),
        });
    }
    if event.probability > 100 {
        return Err(ProjectError::Invalid {
            name: "the project".to_owned(),
            field: "events",
            message: format!("{label}: probability must be 0-100"),
        });
    }
    if let Some(length) = event.length
        && !(1..=98_304).contains(&length)
    {
        return Err(ProjectError::Invalid {
            name: "the project".to_owned(),
            field: "events",
            message: format!("{label}: length must be 1-98304"),
        });
    }
    if let Some(note) = event.note
        && note > 127
    {
        return Err(ProjectError::Invalid {
            name: "the project".to_owned(),
            field: "events",
            message: format!("{label}: note must be 0-127"),
        });
    }
    Ok(())
}

fn validate_pad(pad: &Pad, group: usize, slot: usize) -> Result<(), ProjectError> {
    let invalid = |message: String| ProjectError::Invalid {
        name: "the project".to_owned(),
        field: "pads",
        message: format!("group {group} pad {slot}: {message}"),
    };
    if let Some(sample) = &pad.sample
        && !sample.is_null()
        && !sample.is_string()
    {
        return Err(invalid("sample must be a string or null".to_owned()));
    }
    let start = pad.start.as_ref().and_then(Number::as_i64).unwrap_or(0);
    let end = pad.end.as_ref().and_then(Number::as_i64).unwrap_or(0);
    if start < 0 || end < 0 || start > end {
        return Err(invalid("start/end trim is invalid".to_owned()));
    }
    let gain = pad.gain.as_ref().and_then(Number::as_f64).unwrap_or(80.0);
    if !(0.0..=100.0).contains(&gain) {
        return Err(invalid("gain must be 0-100".to_owned()));
    }
    if let Some(source) = &pad.source
        && !matches!(source.as_str(), "SAMPLE" | "MIDI")
    {
        return Err(invalid("source must be SAMPLE or MIDI".to_owned()));
    }
    if let Some(note) = pad.note.as_ref().and_then(Number::as_i64)
        && !(0..=127).contains(&note)
    {
        return Err(invalid("note must be 0-127".to_owned()));
    }
    if let Some(channel) = pad.channel.as_ref().and_then(Number::as_i64)
        && !(1..=16).contains(&channel)
    {
        return Err(invalid("channel must be 1-16".to_owned()));
    }
    if let Some(sampler) = &pad.sampler {
        validate_sampler_map(sampler).map_err(invalid)?;
    }
    if let Some(routing) = &pad.routing {
        validate_routing(Some(routing), "routing").map_err(invalid)?;
    }
    if let Some(plugins) = &pad.plugins {
        validate_plugins(plugins, &format!("group {group} pad {slot}"))?;
    }
    if let Some(groove) = &pad.groove {
        validate_groove(groove).map_err(invalid)?;
    }
    if let Some(zones) = &pad.zones {
        if zones.len() > 128 {
            return Err(invalid("more than 128 zones".to_owned()));
        }
        for (zindex, zone) in zones.iter().enumerate() {
            validate_zone(zone).map_err(|m| invalid(format!("zone {zindex}: {m}")))?;
        }
    }
    if let Some(slices) = &pad.slices {
        if slices.len() > 128 {
            return Err(invalid("more than 128 slices".to_owned()));
        }
        for slice in slices {
            if slice.len() != 2 || slice[0] < 0 || slice[0] >= slice[1] {
                return Err(invalid("invalid slice range".to_owned()));
            }
        }
    }
    if let Some(mode) = &pad.slice_mode
        && !matches!(mode.as_str(), "MANUAL" | "SPLIT" | "GRID" | "DETECT")
    {
        return Err(invalid("invalid slice mode".to_owned()));
    }
    Ok(())
}

fn validate_zone(zone: &Zone) -> Result<(), String> {
    let start = zone.start_frame();
    let end = zone.end_frame();
    if start < 0 || end < 0 || start >= end {
        return Err("invalid trim".to_owned());
    }
    let loop_start = zone.loop_start_frame();
    let loop_end = zone.loop_end_frame();
    if start < 0 || loop_start < start || loop_end <= loop_start || loop_end > end {
        return Err("invalid loop".to_owned());
    }
    let key_lo = zone.key_low();
    let key_hi = zone.key_high();
    let vel_lo = zone.velocity_low();
    let vel_hi = zone.velocity_high();
    if !(0..=127).contains(&key_lo)
        || !(0..=127).contains(&key_hi)
        || key_lo > key_hi
        || !(0..=127).contains(&zone.root_note())
    {
        return Err("invalid zone key map".to_owned());
    }
    if !(1..=127).contains(&vel_lo) || !(1..=127).contains(&vel_hi) || vel_lo > vel_hi {
        return Err("invalid zone velocity map".to_owned());
    }
    let xfade = zone.xfade_frames();
    if !(0..=end - start).contains(&xfade) {
        return Err("invalid zone crossfade".to_owned());
    }
    let gain = zone.gain_percent();
    let pan = zone.pan_percent();
    let tune = zone.tune_semitones();
    let attack = zone.attack_ms();
    let decay = zone.decay_ms();
    if !(0.0..=200.0).contains(&gain)
        || !(-100.0..=100.0).contains(&pan)
        || !(-48.0..=48.0).contains(&tune)
        || !(0.0..=10_000.0).contains(&attack)
        || !(0.0..=10_000.0).contains(&decay)
    {
        return Err("invalid zone parameter".to_owned());
    }
    Ok(())
}

fn validate_sampler_map(sampler: &SamplerSettings) -> Result<(), String> {
    const INT_BOUNDS: &[(&str, i64, i64)] = &[
        ("glide", 0, 2_000),
        ("bend", 0, 24),
        ("tune", -48, 48),
        ("attack", 0, 10_000),
        ("hold", 0, 10_000),
        ("decay", 1, 10_000),
        ("sustain", 0, 100),
        ("release", 1, 10_000),
        ("comp", 0, 100),
        ("drive", 0, 100),
        ("sr", 1, 100),
        ("bits", 4, 16),
        ("cutoff", 20, 20_000),
        ("resonance", 0, 95),
        ("eq_gain", -24, 24),
        ("mod_attack", 0, 10_000),
        ("mod_decay", 1, 10_000),
        ("mod_pitch", -24, 24),
        ("mod_cutoff", -100, 100),
        ("mod_pan", -100, 100),
        ("lfo_phase", 0, 360),
        ("lfo_pitch", 0, 24),
        ("lfo_cutoff", 0, 100),
        ("lfo_pan", 0, 100),
        ("vel_volume", 0, 100),
        ("vel_cutoff", -100, 100),
        ("vel_start", 0, 100),
        ("pan", -100, 100),
        ("wheel_pitch", -24, 24),
        ("wheel_cutoff", -100, 100),
        ("wheel_pan", -100, 100),
    ];
    for (key, low, high) in INT_BOUNDS {
        let Some(value) = sampler.values.get(*key) else {
            continue;
        };
        let Some(number) = value.as_f64() else {
            return Err(format!("sampler {key} must be numeric"));
        };
        if !number.is_finite() || number < *low as f64 || number > *high as f64 {
            return Err(format!("sampler {key} is out of range"));
        }
    }
    if let Some(value) = sampler.values.get("lfo_rate") {
        let number = value
            .as_f64()
            .ok_or_else(|| "sampler lfo_rate must be numeric".to_owned())?;
        if !number.is_finite() || !(0.1..=30.0).contains(&number) {
            return Err("sampler lfo_rate is out of range".to_owned());
        }
    }
    if let Some(polyphony) = sampler.values.get("polyphony") {
        let valid = match polyphony {
            Value::String(value) => value == "LEGATO",
            Value::Number(number) => number
                .as_u64()
                .is_some_and(|value| matches!(value, 1 | 2 | 4 | 8 | 16 | 32 | 64)),
            _ => false,
        };
        if !valid {
            return Err("sampler polyphony is invalid".to_owned());
        }
    }
    if let Some(kind) = sampler.values.get("type")
        && !matches!(kind.as_str(), Some("ONESHOT" | "AHD" | "ADSR"))
    {
        return Err("sampler type is invalid".to_owned());
    }
    if let Some(filter) = sampler.values.get("filter")
        && !matches!(filter.as_str(), Some("OFF" | "LP2" | "BP2" | "HP2" | "EQ"))
    {
        return Err("sampler filter is invalid".to_owned());
    }
    if let Some(shape) = sampler.values.get("lfo_shape")
        && !matches!(
            shape.as_str(),
            Some("SINE" | "TRI" | "RECT" | "SAW" | "RANDOM")
        )
    {
        return Err("sampler lfo_shape is invalid".to_owned());
    }
    if let Some(sync) = sampler.values.get("lfo_sync")
        && !matches!(
            sync.as_str(),
            Some("FREE" | "1/1" | "1/2" | "1/4" | "1/8" | "1/16" | "1/32" | "1/8T" | "1/16T")
        )
    {
        return Err("sampler lfo_sync is invalid".to_owned());
    }
    if let Some(reverse) = sampler.values.get("reverse")
        && !reverse.is_boolean()
    {
        return Err("sampler reverse must be boolean".to_owned());
    }
    Ok(())
}

fn validate_plugins(plugins: &[PluginRef], label: &str) -> Result<(), ProjectError> {
    for (index, plugin) in plugins.iter().enumerate() {
        if plugin.uri.is_empty() {
            return Err(ProjectError::Invalid {
                name: "the project".to_owned(),
                field: "plugins",
                message: format!("{label} plugin {index} has an empty uri"),
            });
        }
    }
    Ok(())
}

fn validate_routing(routing: Option<&RoutingSettings>, field: &'static str) -> Result<(), String> {
    let Some(routing) = routing else {
        return Ok(());
    };
    for (key, value) in [
        ("pan", routing.pan.as_ref()),
        ("aux1_level", routing.aux1_level.as_ref()),
        ("aux2_level", routing.aux2_level.as_ref()),
        ("input_gain", routing.input_gain.as_ref()),
    ] {
        if let Some(value) = value {
            let Some(number) = value.as_f64() else {
                return Err(format!("{field} {key} must be numeric"));
            };
            let (low, high) = match key {
                "pan" => (-100.0, 100.0),
                "input_gain" => (0.0, 200.0),
                _ => (0.0, 100.0),
            };
            if !(low..=high).contains(&number) {
                return Err(format!("{field} {key} is out of range"));
            }
        }
    }
    if let Some(input) = &routing.input
        && !matches!(
            input.as_str(),
            "NONE" | "EXT STEREO" | "EXT LEFT" | "EXT RIGHT"
        )
    {
        let _ = input;
    }
    Ok(())
}

fn validate_sampling(sampling: &SamplingSettings) -> Result<(), String> {
    if let Some(source) = &sampling.source
        && !matches!(
            source.as_str(),
            "EXT STEREO" | "EXT MONO" | "INTERNAL" | "EXT LEFT" | "EXT RIGHT" | "GROUP" | "MASTER"
        )
    {
        return Err("sampling source is invalid".to_owned());
    }
    if let Some(mode) = &sampling.mode
        && !matches!(mode.as_str(), "MANUAL" | "DETECT" | "SYNC" | "LOOP")
    {
        return Err("sampling mode is invalid".to_owned());
    }
    if let Some(bars) = &sampling.bars {
        let valid = bars
            .as_u64()
            .is_some_and(|value| matches!(value, 1 | 2 | 4 | 8 | 16 | 32 | 64))
            || bars.as_str() == Some("FREE");
        if !valid {
            return Err("sampling bars is invalid".to_owned());
        }
    }
    if let Some(threshold) = sampling.threshold
        && !(-60..=0).contains(&threshold)
    {
        return Err("sampling threshold is out of range".to_owned());
    }
    Ok(())
}

fn validate_timing(timing: &TimingSettings) -> Result<(), String> {
    const RATES: &[&str] = &[
        "1/1", "1/2", "1/4", "1/8", "1/16", "1/32", "1/64", "1/4T", "1/8T", "1/16T", "1/32T",
    ];
    if let Some(grid) = &timing.grid
        && !RATES.contains(&grid.as_str())
    {
        return Err("invalid grid".to_owned());
    }
    if let Some(nudge) = &timing.nudge
        && !RATES.contains(&nudge.as_str())
    {
        return Err("invalid nudge rate".to_owned());
    }
    for (key, value) in [
        ("swing", timing.swing),
        ("strength", timing.strength),
        ("metro_level", timing.metro_level),
    ] {
        if value.is_some_and(|value| value > 100) {
            return Err(format!("{key} must be 0-100"));
        }
    }
    if let Some(target) = &timing.target
        && !matches!(target.as_str(), "GROUP" | "SOUND")
    {
        return Err("invalid timing target".to_owned());
    }
    if let Some(bars) = timing.count_bars
        && !matches!(bars, 1 | 2 | 4)
    {
        return Err("invalid count_bars".to_owned());
    }
    Ok(())
}

fn validate_groove(groove: &GrooveSettings) -> Result<(), String> {
    if let Some(amount) = groove.amount
        && amount > 100
    {
        return Err("groove amount must be 0-100".to_owned());
    }
    if let Some(cycle) = &groove.cycle
        && !matches!(cycle.as_str(), "1/1" | "1/2" | "1/4" | "1/8" | "1/16")
    {
        return Err("groove cycle is invalid".to_owned());
    }
    Ok(())
}

fn validate_arrangement(
    project: &ProjectDocument,
    arrangement: &Arrangement,
) -> Result<(), String> {
    if let Some(mode) = &arrangement.mode
        && !matches!(mode.as_str(), "SCENES" | "CLIPS")
    {
        return Err("invalid clip arrangement mode".to_owned());
    }
    let Some(clips) = &arrangement.clips else {
        return Ok(());
    };
    if clips.len() > MAX_CLIPS {
        return Err("clip limit exceeded".to_owned());
    }
    let mut ids = std::collections::BTreeSet::new();
    for clip in clips {
        if clip.id.len() != 32
            || !clip
                .id
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return Err("invalid clip identity".to_owned());
        }
        if !ids.insert(clip.id.clone()) {
            return Err("duplicate clip identity".to_owned());
        }
        if clip.group < 0
            || clip.group as usize >= project.groups.len()
            || clip.pattern < 0
            || clip.pattern as usize >= project.groups[clip.group as usize].patterns.len()
        {
            return Err("invalid clip pattern".to_owned());
        }
        if clip.start < 0
            || clip.length < 1
            || clip.start + clip.length > MAX_CLIP_TICKS
            || !(0..98_304).contains(&clip.offset)
        {
            return Err("clip outside timeline".to_owned());
        }
    }
    let mut ends: std::collections::BTreeMap<i64, i64> = std::collections::BTreeMap::new();
    let mut sorted = clips.clone();
    sorted.sort_by_key(|clip| (clip.group, clip.start));
    for clip in sorted {
        if clip.start < *ends.get(&clip.group).unwrap_or(&0) {
            return Err("clips overlap".to_owned());
        }
        ends.insert(clip.group, clip.start + clip.length);
    }
    Ok(())
}

fn validate_automation(
    lanes: &BTreeMap<String, AutomationLane>,
    pattern_lengths: &[usize],
    master: bool,
    field: &'static str,
) -> Result<(), String> {
    if lanes.len() > 2_048 {
        return Err(format!("{field} has more than 2048 lanes"));
    }
    for (name, lane) in lanes {
        let parts: Vec<&str> = name.splitn(5, ':').collect();
        if parts.len() != 5 {
            return Err(format!(
                "{field} lane `{name}` is not pattern:bus:kind:slot:key"
            ));
        }
        let Ok(pattern) = parts[0].parse::<usize>() else {
            return Err(format!("{field} lane `{name}` has an invalid pattern"));
        };
        let Ok(_bus) = parts[1].parse::<usize>() else {
            return Err(format!("{field} lane `{name}` has an invalid bus"));
        };
        if !matches!(parts[2], "sampler" | "routing" | "value" | "plugin" | "fx") {
            return Err(format!("{field} lane `{name}` has an invalid kind"));
        }
        if parts[3].parse::<i64>().is_err() || parts[4].is_empty() {
            return Err(format!("{field} lane `{name}` has an invalid slot/key"));
        }
        if pattern >= pattern_lengths.len() {
            return Err(format!("{field} lane `{name}` pattern out of range"));
        }
        if master && parts[2] == "fx" && parts[3] != "-1" && parts[4] != "state" {
            return Err(format!("{field} lane `{name}` is not a valid fx lane"));
        }
        if lane.points.len() > 98_304 {
            return Err(format!("{field} lane `{name}` has too many points"));
        }
        let max_ticks = if field == "arrangement_automation" {
            393_216
        } else {
            pattern_lengths[pattern] as i64 * STEP_BASE as i64
        };
        for (tick, value) in &lane.points {
            let Ok(tick) = tick.parse::<i64>() else {
                return Err(format!("{field} lane `{name}` has a non-numeric tick"));
            };
            if tick < 0 || tick >= max_ticks {
                return Err(format!("{field} lane `{name}` point tick out of range"));
            }
            if value.is_array() || value.is_object() || value.is_null() {
                return Err(format!("{field} lane `{name}` point value is invalid"));
            }
        }
    }
    Ok(())
}

/// Why a project could not be read, validated or written.
#[derive(Debug, Error)]
pub enum ProjectError {
    /// The file could not be read.
    #[error("cannot read {path}: {source}")]
    Read {
        /// The file that failed.
        path: PathBuf,
        /// The OS error.
        #[source]
        source: std::io::Error,
    },
    /// The file could not be written.
    #[error("cannot write {path}: {source}")]
    Write {
        /// The file that failed.
        path: PathBuf,
        /// The OS error.
        #[source]
        source: std::io::Error,
    },
    /// The text is not valid JSON or not the documented shape.
    #[error("{name} is not a project document: {message}")]
    Json {
        /// The file name or label.
        name: String,
        /// Serde's message.
        message: String,
    },
    /// A value is outside the documented limits.
    #[error("{name}: {field} {message}")]
    Invalid {
        /// The file name or label.
        name: String,
        /// The field that failed.
        field: &'static str,
        /// What the value should be.
        message: String,
    },
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, ' ' | '_' | '-')
        })
}

fn valid_file_id(file_id: &str) -> bool {
    file_id.strip_prefix("PROJECT-").is_some_and(|digits| {
        digits.len() == 4 && digits.chars().all(|digit| digit.is_ascii_digit())
    })
}

pub(crate) fn save_atomic(path: &Path, text: &str) -> Result<(), ProjectError> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    if let Some(parent) = parent {
        fs::create_dir_all(parent).map_err(|source| ProjectError::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    let file_name = path.file_name().ok_or_else(|| ProjectError::Write {
        path: path.to_path_buf(),
        source: std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "the output path has no file name",
        ),
    })?;
    let temporary = path.with_file_name(format!("{}.tmp", file_name.to_string_lossy()));
    let result = (|| -> Result<(), std::io::Error> {
        let mut file = File::create(&temporary)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)?;
        if let Some(parent) = parent
            && let Ok(directory) = File::open(parent)
        {
            directory.sync_all()?;
        }
        Ok(())
    })();
    if let Err(source) = result {
        let _ = fs::remove_file(&temporary);
        return Err(ProjectError::Write {
            path: path.to_path_buf(),
            source,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn minimal() -> Value {
        let pads: Vec<Value> = (0..16)
            .map(|_| {
                serde_json::json!({
                    "sample": null, "start": 0, "end": 0, "gain": 80,
                    "mute": false, "solo": false
                })
            })
            .collect();
        let patterns: Vec<Value> = (0..16)
            .map(|_| {
                Value::Array(
                    (0..16)
                        .map(|_| Value::Array(vec![Value::Bool(false)]))
                        .collect(),
                )
            })
            .collect();
        let groups: Vec<Value> = (0..8)
            .map(|_| serde_json::json!({ "pads": pads, "patterns": patterns }))
            .collect();
        let scenes: Vec<Value> = (0..16)
            .map(|_| Value::Array(vec![Value::Null; 8]))
            .collect();
        serde_json::json!({
            "schema_version": 1, "name": "UNTITLED", "tempo": 120.0,
            "groups": groups, "scenes": scenes, "song": []
        })
    }

    #[test]
    fn a_minimal_document_round_trips() {
        let value = minimal();
        let document = ProjectDocument::from_json(&value.to_string(), "test").expect("valid");
        assert_eq!(document.schema_version, 1);
        assert_eq!(document.name, "UNTITLED");
        assert_eq!(document.tempo.as_f64(), Some(120.0));
        let saved: Value = serde_json::from_str(&document.to_json().expect("save")).expect("json");
        assert_eq!(value, saved);
    }

    #[test]
    fn unknown_fields_are_preserved() {
        let mut value = minimal();
        value["unknown_top"] = json!({ "nested": [1, 2, 3] });
        value["groups"][0]["unknown_group"] = json!("keep me");
        value["groups"][0]["pads"][0]["unknown_pad"] = json!(42);
        let document = ProjectDocument::from_json(&value.to_string(), "test").expect("valid");
        let saved: Value = serde_json::from_str(&document.to_json().expect("save")).expect("json");
        assert_eq!(saved["unknown_top"], value["unknown_top"]);
        assert_eq!(saved["groups"][0]["unknown_group"], "keep me");
        assert_eq!(saved["groups"][0]["pads"][0]["unknown_pad"], 42);
        assert_eq!(document.preserved_fields(), 1);
    }

    #[test]
    fn an_integer_tempo_stays_an_integer() {
        let mut value = minimal();
        value["tempo"] = json!(120);
        let document = ProjectDocument::from_json(&value.to_string(), "test").expect("valid");
        let saved: Value = serde_json::from_str(&document.to_json().expect("save")).expect("json");
        assert!(saved["tempo"].is_i64(), "{}", saved["tempo"]);
        assert_eq!(saved["tempo"], 120);
    }

    #[test]
    fn invalid_top_level_values_name_the_field() {
        for (mutate, field) in [
            (
                Box::new(|value: &mut Value| value["schema_version"] = json!(2))
                    as Box<dyn Fn(&mut Value)>,
                "schema_version",
            ),
            (
                Box::new(|value: &mut Value| value["tempo"] = json!(300)),
                "tempo",
            ),
            (
                Box::new(|value: &mut Value| value["name"] = json!("")),
                "name",
            ),
            (
                Box::new(|value: &mut Value| value["song"] = json!([99])),
                "song",
            ),
        ] {
            let mut value = minimal();
            mutate(&mut value);
            let error =
                ProjectDocument::from_json(&value.to_string(), "test").expect_err("invalid");
            assert!(error.to_string().contains(field), "{error}");
        }
    }

    #[test]
    fn a_save_is_atomic_and_leaves_no_temp_file() {
        let directory = tempfile::tempdir().expect("temp dir");
        let path = directory.path().join("project.json");
        let document = ProjectDocument::from_json(&minimal().to_string(), "test").expect("valid");
        document.save(&path).expect("save");
        assert!(path.is_file());
        assert!(!directory.path().join("project.json.tmp").exists());
        let reloaded = ProjectDocument::load(&path).expect("load");
        assert_eq!(document, reloaded);
    }

    #[test]
    fn a_missing_file_names_the_path() {
        let error = ProjectDocument::load(Path::new("/definitely/not/a/project.json"))
            .expect_err("missing");
        assert!(error.to_string().contains("/definitely/not/a/project.json"));
    }

    #[test]
    fn the_name_and_file_id_limits_match_the_oracle() {
        assert!(valid_name("UNTITLED"));
        assert!(valid_name("My Song_2"));
        assert!(!valid_name(""));
        assert!(!valid_name(&"x".repeat(33)));
        assert!(!valid_name("slash/name"));
        assert!(valid_file_id("PROJECT-0001"));
        assert!(!valid_file_id("PROJECT-1"));
        assert!(!valid_file_id("project-0001"));
    }
}
