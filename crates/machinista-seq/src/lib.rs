//! 96-PPQ timing, groove and immutable sequence plans (ticket 0154).
//!
//! The crate is independent of audio, controller and web code: the control thread calls
//! [`compile`] and hands the immutable [`SequencePlan`] to the real-time renderer (ticket 0155).

use machinista_core::{Group, NoteEvent, Pad, ProjectDocument, STEP_BASE, TimingSettings};

/// Internal ticks per quarter note.
pub const PPQ: u32 = machinista_core::PPQ;
/// Ticks per 16th step.
pub const STEP_BASE_TICKS: u32 = STEP_BASE;
/// Ticks per bar (4/4).
pub const BAR_TICKS: u32 = PPQ * 4;

/// Timing rate table from `app/timing.py::RATES`.
pub const RATES: [(&str, u32); 11] = [
    ("1/1", 384),
    ("1/2", 192),
    ("1/4", 96),
    ("1/8", 48),
    ("1/16", 24),
    ("1/32", 12),
    ("1/64", 6),
    ("1/4T", 64),
    ("1/8T", 32),
    ("1/16T", 16),
    ("1/32T", 8),
];

/// Ticks for a rate name (`1/16` -> 24), if known.
pub fn rate_ticks(name: &str) -> Option<u32> {
    RATES
        .iter()
        .find(|(rate, _)| *rate == name)
        .map(|(_, ticks)| *ticks)
}

/// Grid ticks for the project's timing (`grid_ticks` in `app/timing.py`).
pub fn grid_ticks(project: &ProjectDocument) -> u32 {
    let timing = project.timing.as_ref();
    let grid_on = timing.and_then(|t| t.grid_on).unwrap_or(true);
    if !grid_on {
        return 1;
    }
    let grid = timing.map(TimingSettings::grid_rate).unwrap_or("1/16");
    rate_ticks(grid).unwrap_or(24)
}

/// Pattern step count, honoring `pattern_lengths` overrides.
pub fn pattern_steps(project: &ProjectDocument, group: usize, pattern: usize) -> usize {
    let Some(group_ref) = project.groups.get(group) else {
        return 0;
    };
    if let Some(length) = group_ref
        .pattern_lengths
        .as_ref()
        .and_then(|lengths| lengths.get(&pattern.to_string()))
    {
        return *length;
    }
    group_ref
        .patterns
        .get(pattern)
        .and_then(|pattern| pattern.first())
        .map(Vec::len)
        .unwrap_or(0)
}

/// Pattern length in 96-PPQ ticks.
pub fn pattern_ticks(project: &ProjectDocument, group: usize, pattern: usize) -> u32 {
    pattern_steps(project, group, pattern) as u32 * STEP_BASE_TICKS
}

/// Scene length in steps: max of the active group patterns, or the recorded `scene_lengths`.
pub fn scene_steps(project: &ProjectDocument, scene: usize) -> usize {
    if let Some(length) = project
        .scene_lengths
        .as_ref()
        .and_then(|lengths| lengths.get(scene.to_string()))
        .and_then(|value| value.as_u64())
    {
        return length as usize;
    }
    project
        .scenes
        .get(scene)
        .map(|slots| {
            slots
                .iter()
                .enumerate()
                .filter_map(|(group, pattern)| {
                    pattern.map(|pattern| pattern_steps(project, group, pattern))
                })
                .max()
                .unwrap_or(16)
        })
        .unwrap_or(16)
}

/// Scene length in 96-PPQ ticks.
pub fn scene_ticks(project: &ProjectDocument, scene: usize) -> u32 {
    scene_steps(project, scene) as u32 * STEP_BASE_TICKS
}

/// One groove setting (`app/groove.py`).
#[derive(Debug, Clone, PartialEq)]
pub struct Groove {
    /// 0-100.
    pub amount: u8,
    /// `1/1`..`1/16`.
    pub cycle: String,
    /// Invert the shuffle direction.
    pub invert: bool,
}

impl Groove {
    /// Build a groove from a project/group/pad setting with a fallback amount.
    pub fn from_setting(
        setting: Option<&machinista_core::GrooveSettings>,
        default_amount: u8,
    ) -> Groove {
        match setting {
            Some(settings) => Groove {
                amount: settings.amount.unwrap_or(default_amount),
                cycle: settings.cycle.clone().unwrap_or_else(|| "1/4".to_owned()),
                invert: settings.invert.unwrap_or(false),
            },
            None => Groove {
                amount: default_amount,
                cycle: "1/4".to_owned(),
                invert: false,
            },
        }
    }

    /// Shift one tick within `length` exactly like `app/groove.py::shifted`.
    pub fn shifted(&self, tick: i64, length: i64) -> i64 {
        if self.amount == 0 || length <= 1 {
            return tick.clamp(0, (length - 1).max(0));
        }
        let span = match self.cycle.as_str() {
            "1/1" => 384.0,
            "1/2" => 192.0,
            "1/4" => 96.0,
            "1/8" => 48.0,
            "1/16" => 24.0,
            _ => 96.0,
        };
        let half = span / 2.0;
        let tick = tick as f64;
        let block = (tick / span).floor();
        let phase = tick - block * span;
        let delay =
            span / 4.0 * f64::from(self.amount) / 100.0 * if self.invert { -1.0 } else { 1.0 };
        let value = if phase < half {
            phase * (half + delay) / half
        } else {
            half + delay + (phase - half) * (half - delay) / half
        };
        let shifted = round_half_even(block * span + value);
        shifted.clamp(0, length - 1)
    }
}

fn round_half_even(value: f64) -> i64 {
    let floor = value.floor();
    let fraction = value - floor;
    if (fraction - 0.5).abs() < 1e-9 {
        let floor_int = floor as i64;
        if floor_int % 2 == 0 {
            floor_int
        } else {
            floor_int + 1
        }
    } else {
        value.round() as i64
    }
}

/// Apply project (timing swing), group and pad groove in that order.
pub fn groove_position(
    project: &ProjectDocument,
    group: usize,
    pad: usize,
    tick: i64,
    length: i64,
) -> i64 {
    let swing = project
        .timing
        .as_ref()
        .map(TimingSettings::swing_amount)
        .unwrap_or(0);
    let project_groove = Groove::from_setting(project.groove.as_ref(), swing);
    let mut position = project_groove.shifted(tick, length);
    if let Some(group_ref) = project.groups.get(group) {
        let group_groove = Groove::from_setting(group_ref.groove.as_ref(), 0);
        position = group_groove.shifted(position, length);
        if let Some(pad_ref) = group_ref.pads.get(pad) {
            let pad_groove = Groove::from_setting(pad_ref.groove.as_ref(), 0);
            position = pad_groove.shifted(position, length);
        }
    }
    position
}

/// How a sequence plan is expanded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportMode {
    /// One scene's active group patterns, looping.
    Scenes,
    /// Expand the project's `song` scene list on a finite timeline.
    Song,
    /// Expand the project's clip arrangement on a finite timeline.
    Clips,
}

/// One hit inside a planned event (slot is `group * 16 + pad`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
    /// Sampler slot `group * 16 + pad`.
    pub slot: u8,
    /// MIDI key (note override or pad note).
    pub key: u8,
    /// MIDI velocity 1-127.
    pub velocity: u8,
}

/// One scheduled event on a lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedEvent {
    /// Tick within the lane (already groove-shifted).
    pub tick: u32,
    /// Gate length in ticks.
    pub length: u32,
    /// Probability 0-100.
    pub probability: u8,
    /// The notes triggered by this event.
    pub hits: Vec<Hit>,
}

/// One repeating pattern lane (or a finite window for song/clip sections).
#[derive(Debug, Clone, PartialEq)]
pub struct Lane {
    /// Pattern length in ticks.
    pub length: f64,
    /// Events sorted by tick.
    pub events: Vec<PlannedEvent>,
    /// Window start tick (0 for looping scenes).
    pub start: f64,
    /// Window end tick (`f64::INFINITY` for looping scenes).
    pub end: f64,
    /// Phase offset into the pattern.
    pub offset: f64,
    /// Stable lane identity for live edits.
    pub identity: u64,
    /// Source group.
    pub group: usize,
    /// Source pattern.
    pub pattern: usize,
}

/// An immutable plan handed to the audio callback.
#[derive(Debug, Clone, PartialEq)]
pub struct SequencePlan {
    /// Tempo in BPM.
    pub tempo: f64,
    /// Expansion mode.
    pub mode: TransportMode,
    /// Lanes to schedule.
    pub lanes: Vec<Lane>,
    /// Metronome switch.
    pub metronome: bool,
    /// Metronome level 0-100.
    pub metronome_level: u8,
    /// Count-in bars from timing settings.
    pub count_bars: u8,
    /// Finite timeline length for Song/Clips (None for looping Scenes).
    pub total_ticks: Option<f64>,
}

/// Why a plan could not be compiled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeqError {
    /// Invalid group/pattern/scene/clip index.
    Invalid(String),
}

impl std::fmt::Display for SeqError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SeqError::Invalid(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for SeqError {}

/// Compile a project into an immutable [`SequencePlan`].
///
/// `scene` selects the active scene for [`TransportMode::Scenes`] (ignored for Song/Clips).
pub fn compile(
    project: &ProjectDocument,
    mode: TransportMode,
    scene: usize,
) -> Result<SequencePlan, SeqError> {
    let timing = project.timing.as_ref();
    let metronome = timing.is_some_and(TimingSettings::metronome);
    let metronome_level = timing.map(TimingSettings::metronome_level).unwrap_or(35);
    let count_bars = timing.map(TimingSettings::count_bars_value).unwrap_or(1);
    let mut lanes = Vec::new();
    let mut total_ticks: Option<f64> = None;
    match mode {
        TransportMode::Scenes => {
            let Some(scene_slots) = project.scenes.get(scene) else {
                return Err(SeqError::Invalid(format!("scene {scene} does not exist")));
            };
            for (group, slot) in scene_slots.iter().enumerate() {
                let Some(pattern) = slot else {
                    continue;
                };
                let Some(group_ref) = project.groups.get(group) else {
                    continue;
                };
                if let Some(lane) = build_lane(
                    project,
                    group,
                    *pattern,
                    0.0,
                    f64::INFINITY,
                    0.0,
                    identity(group, *pattern, scene as u64),
                )? {
                    let _ = group_ref;
                    lanes.push(lane);
                }
            }
        }
        TransportMode::Song => {
            let song = project.song.as_deref().unwrap_or(&[]);
            if song.is_empty() {
                return compile(project, TransportMode::Scenes, scene);
            }
            let mut cursor = 0.0f64;
            for (entry, &scene_index) in song.iter().enumerate() {
                let Some(slots) = project.scenes.get(scene_index) else {
                    return Err(SeqError::Invalid(format!(
                        "song entry {entry} points beyond the scenes"
                    )));
                };
                let span = f64::from(scene_ticks(project, scene_index));
                for (group, slot) in slots.iter().enumerate() {
                    let Some(pattern) = slot else {
                        continue;
                    };
                    if let Some(lane) = build_lane(
                        project,
                        group,
                        *pattern,
                        cursor,
                        cursor + span,
                        0.0,
                        identity(group, *pattern, scene_index as u64 + 1000 * entry as u64),
                    )? {
                        lanes.push(lane);
                    }
                }
                cursor += span;
            }
            total_ticks = Some(cursor);
        }
        TransportMode::Clips => {
            let Some(arrangement) = &project.arrangement else {
                return Err(SeqError::Invalid("no clip arrangement".to_owned()));
            };
            let clips = arrangement.clips.as_deref().unwrap_or(&[]);
            if clips.is_empty() {
                return Err(SeqError::Invalid("clip arrangement is empty".to_owned()));
            }
            let mut end = 0.0f64;
            for clip in clips {
                let group = clip.group as usize;
                let pattern = clip.pattern as usize;
                let lane = build_lane(
                    project,
                    group,
                    pattern,
                    clip.start as f64,
                    (clip.start + clip.length) as f64,
                    clip.offset as f64,
                    hash_str(&clip.id),
                )?
                .ok_or_else(|| SeqError::Invalid("empty clip lane".to_owned()))?;
                end = end.max((clip.start + clip.length) as f64);
                lanes.push(lane);
            }
            total_ticks = Some(end);
        }
    }
    lanes.sort_by_key(|lane| (lane.start as i64, lane.identity));
    Ok(SequencePlan {
        tempo: project.tempo.as_f64().unwrap_or(120.0),
        mode,
        lanes,
        metronome,
        metronome_level,
        count_bars,
        total_ticks,
    })
}

fn build_lane(
    project: &ProjectDocument,
    group_index: usize,
    pattern: usize,
    start: f64,
    end: f64,
    offset: f64,
    identity: u64,
) -> Result<Option<Lane>, SeqError> {
    let Some(group_ref) = project.groups.get(group_index) else {
        return Err(SeqError::Invalid(format!(
            "group {group_index} does not exist"
        )));
    };
    let Some(pattern_ref) = group_ref.patterns.get(pattern) else {
        return Err(SeqError::Invalid(format!(
            "group {group_index} pattern {pattern} does not exist"
        )));
    };
    let length = pattern_ticks(project, group_index, pattern);
    if length == 0 {
        return Ok(None);
    }
    let mut events = collect_events(project, group_ref, group_index, pattern, pattern_ref)?;
    if events.is_empty() {
        return Ok(Some(Lane {
            length: f64::from(length),
            events,
            start,
            end,
            offset,
            identity,
            group: group_index,
            pattern,
        }));
    }
    events.sort_by_key(|event| (event.tick, event.hits.first().map(|hit| hit.slot)));
    Ok(Some(Lane {
        length: f64::from(length),
        events,
        start,
        end,
        offset,
        identity,
        group: group_index,
        pattern,
    }))
}

fn collect_events(
    project: &ProjectDocument,
    group: &Group,
    group_index: usize,
    pattern: usize,
    pattern_ref: &[Vec<bool>],
) -> Result<Vec<PlannedEvent>, SeqError> {
    let group_solo = project.groups.iter().any(|g| g.solo.unwrap_or(false));
    let group_muted = group.mute.unwrap_or(false) || (group_solo && !group.solo.unwrap_or(false));
    let pad_solo_any = group.pads.iter().any(Pad::soloed);
    let length = f64::from(pattern_ticks(project, group_index, pattern));
    let grid = grid_ticks(project);
    let mut events = Vec::new();
    let expected_len = pattern_ref.first().map(Vec::len).unwrap_or(0);
    for pad_index in 0..16 {
        let Some(pad) = group.pads.get(pad_index) else {
            continue;
        };
        let pad_muted = group_muted || pad.muted() || (pad_solo_any && !pad.soloed());
        if pad_muted {
            continue;
        }
        let pad_note = pad.midi_note().unwrap_or(36 + pad_index as u8).min(127);
        // Step-quantized pattern notes.
        let lane = pattern_ref.get(pad_index);
        if let Some(lane) = lane {
            for (step, on) in lane.iter().enumerate().take(expected_len) {
                if !*on {
                    continue;
                }
                let key = format!("{pattern}:{pad_index}:{step}");
                let event = group.events.as_ref().and_then(|events| events.get(&key));
                // Insert into the local list using a helper below.
                append_voice_events(
                    &mut events,
                    project,
                    group_index,
                    pad_index,
                    pad_note,
                    step as u32 * STEP_BASE_TICKS,
                    event,
                    grid,
                    length,
                );
            }
        }
        // Fine-position extra events.
        if let Some(extra) = &group.extra_events {
            for (key, event) in extra {
                let parts: Vec<&str> = key.split(':').collect();
                if parts.len() != 3 {
                    continue;
                }
                let (Ok(pat), Ok(pad_key), Ok(tick)) = (
                    parts[0].parse::<usize>(),
                    parts[1].parse::<usize>(),
                    parts[2].parse::<u32>(),
                ) else {
                    continue;
                };
                if pat != pattern || pad_key != pad_index {
                    continue;
                }
                append_voice_events(
                    &mut events,
                    project,
                    group_index,
                    pad_index,
                    pad_note,
                    tick,
                    Some(event),
                    grid,
                    length,
                );
            }
        }
    }
    Ok(events)
}

#[allow(clippy::too_many_arguments)]
fn append_voice_events(
    out: &mut Vec<PlannedEvent>,
    project: &ProjectDocument,
    group_index: usize,
    pad_index: usize,
    pad_note: u8,
    raw_tick: u32,
    event: Option<&NoteEvent>,
    grid: u32,
    length: f64,
) {
    let tick = groove_position(
        project,
        group_index,
        pad_index,
        i64::from(raw_tick),
        length as i64,
    ) as u32;
    let slot = (group_index * 16 + pad_index) as u8;
    let Some(event) = event else {
        out.push(PlannedEvent {
            tick,
            length: grid,
            probability: 100,
            hits: vec![Hit {
                slot,
                key: pad_note,
                velocity: 100,
            }],
        });
        return;
    };
    let voice_length = event.length.unwrap_or(grid);
    let primary_key = event.note.unwrap_or(pad_note);
    if let Some(chord) = &event.chord {
        let hits = chord
            .iter()
            .map(|pitch| Hit {
                slot,
                key: *pitch,
                velocity: event.velocity,
            })
            .collect();
        out.push(PlannedEvent {
            tick,
            length: voice_length,
            probability: event.probability,
            hits,
        });
        return;
    }
    out.push(PlannedEvent {
        tick,
        length: voice_length,
        probability: event.probability,
        hits: vec![Hit {
            slot,
            key: primary_key,
            velocity: event.velocity,
        }],
    });
    if let Some(poly) = &event.poly {
        for voice in poly.values() {
            let velocity = voice
                .get("velocity")
                .and_then(|value| value.as_u64())
                .unwrap_or(u64::from(event.velocity))
                .clamp(1, 127) as u8;
            let probability = voice
                .get("probability")
                .and_then(|value| value.as_u64())
                .unwrap_or(u64::from(event.probability))
                .min(100) as u8;
            let key = voice
                .get("note")
                .and_then(|value| value.as_u64())
                .unwrap_or(u64::from(primary_key))
                .min(127) as u8;
            let length = voice
                .get("length")
                .and_then(|value| value.as_u64())
                .unwrap_or(u64::from(voice_length))
                .clamp(1, 98_304) as u32;
            out.push(PlannedEvent {
                tick,
                length,
                probability,
                hits: vec![Hit {
                    slot,
                    key,
                    velocity,
                }],
            });
        }
    }
}

fn identity(group: usize, pattern: usize, salt: u64) -> u64 {
    let mut value = 0xcbf29ce484222325u64;
    for byte in format!("{group}:{pattern}:{salt}").bytes() {
        value ^= u64::from(byte);
        value = value.wrapping_mul(0x100000001b3);
    }
    if value == 0 { 1 } else { value }
}

fn hash_str(text: &str) -> u64 {
    let mut value = 0xcbf29ce484222325u64;
    for byte in text.bytes() {
        value ^= u64::from(byte);
        value = value.wrapping_mul(0x100000001b3);
    }
    if value == 0 { 1 } else { value }
}

/// Frames between 24-PPQ MIDI clock messages at `bpm` and `sample_rate`.
pub fn midi_clock_frames(sample_rate: u32, bpm: f64) -> f64 {
    f64::from(sample_rate) * 60.0 / (bpm * 24.0)
}

/// Frames between internal 96-PPQ ticks at `bpm` and `sample_rate`.
pub fn tick_frames(sample_rate: u32, bpm: f64) -> f64 {
    midi_clock_frames(sample_rate, bpm) / 4.0
}

/// Convert external MIDI clocks (24 PPQ) to internal 96-PPQ ticks.
pub fn clock_to_internal(clocks: f64) -> f64 {
    clocks * 4.0
}

/// Convert internal 96-PPQ ticks to 24-PPQ MIDI clocks.
pub fn internal_to_clock(ticks: f64) -> f64 {
    ticks / 4.0
}

/// Derive BPM from a measured external clock interval in frames.
pub fn bpm_from_clock_frames(sample_rate: u32, frames: f64) -> f64 {
    if frames <= 0.0 {
        return 120.0;
    }
    f64::from(sample_rate) * 60.0 / (frames * 24.0)
}

/// Re-export the project's groove helper type for callers that build plans.
pub type GrooveSettings = machinista_core::GrooveSettings;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture(name: &str) -> serde_json::Value {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures")
            .join(name);
        serde_json::from_str(&std::fs::read_to_string(path).expect("read fixture"))
            .expect("fixture json")
    }

    #[test]
    fn rate_table_matches_the_oracle() {
        let data = fixture("seq/timing-groove.json");
        for (name, ticks) in RATES {
            assert_eq!(
                data["rates"][name].as_u64(),
                Some(u64::from(ticks)),
                "{name}"
            );
            assert_eq!(rate_ticks(name), Some(ticks));
        }
        assert_eq!(rate_ticks("1/128"), None);
    }

    #[test]
    fn groove_positions_match_the_oracle_fixture() {
        let data = fixture("seq/timing-groove.json");
        for (index, case) in data["cases"].as_array().expect("cases").iter().enumerate() {
            let project_value = case["project"].clone();
            let group_value = case["group"].clone();
            let pad_value = case["pad"].clone();
            let mut project: ProjectDocument =
                ProjectDocument::from_json(&fixture("project/minimal.json").to_string(), "minimal")
                    .expect("minimal");
            // Apply the case's optional groove objects via JSON merge on minimal fixture.
            let mut value: serde_json::Value =
                serde_json::from_str(&project.to_json().unwrap()).unwrap();
            if project_value.get("groove").is_some() {
                value["groove"] = project_value["groove"].clone();
            }
            if group_value.get("groove").is_some() {
                value["groups"][0]["groove"] = group_value["groove"].clone();
            }
            if pad_value.get("groove").is_some() {
                value["groups"][0]["pads"][0]["groove"] = pad_value["groove"].clone();
            }
            let swing = case["swing"].as_u64().expect("swing") as u8;
            value["timing"] = serde_json::json!({"swing": swing});
            project = ProjectDocument::from_json(&value.to_string(), "case").expect("valid case");
            let length = case["length"].as_i64().expect("length");
            let ticks = case["ticks"].as_array().expect("ticks");
            let positions = case["positions"].as_array().expect("positions");
            for (tick, expected) in ticks.iter().zip(positions) {
                let tick = tick.as_i64().expect("tick");
                let expected = expected.as_i64().expect("position");
                assert_eq!(
                    groove_position(&project, 0, 0, tick, length),
                    expected,
                    "case {index} tick {tick}"
                );
            }
        }
    }

    #[test]
    fn the_minimal_project_compiles_and_song_and_clips_expand() {
        let text = std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/project/rich.json"),
        )
        .expect("rich");
        let project = ProjectDocument::from_json(&text, "rich").expect("valid");
        let scenes = compile(&project, TransportMode::Scenes, 0).expect("scenes");
        assert_eq!(scenes.lanes.len(), 8);
        let lane = scenes
            .lanes
            .iter()
            .find(|lane| lane.group == 0)
            .expect("group 0 lane");
        assert_eq!(lane.length, 4.0 * 24.0);
        // pad 0 has step 2 in pattern 0 and a fine extra event at tick 12.
        assert_eq!(lane.events.len(), 2);
        let step_event = lane
            .events
            .iter()
            .find(|event| event.hits[0].velocity == 100)
            .expect("step event");
        assert_eq!(step_event.hits[0].slot, 0);
        assert_eq!(step_event.hits[0].key, 60);
        assert_eq!(step_event.length, 24);
        let extra = lane
            .events
            .iter()
            .find(|event| event.hits[0].velocity == 80)
            .expect("extra event");
        assert_eq!(extra.hits[0].key, 36);
        assert_eq!(extra.length, 12);
        let clips = compile(&project, TransportMode::Clips, 0).expect("clips");
        assert_eq!(clips.lanes.len(), 1);
        assert_eq!(clips.total_ticks, Some(96.0));
        assert_eq!(clips.lanes[0].start, 0.0);
        assert_eq!(clips.lanes[0].end, 96.0);
        let song = compile(&project, TransportMode::Song, 0).expect("song");
        assert_eq!(song.lanes.len(), 16);
        assert_eq!(song.total_ticks, Some(192.0));
        assert_eq!(song.lanes[0].start, 0.0);
        assert!(song.lanes.iter().any(|lane| lane.start == 96.0));

        let mut muted = project.clone();
        muted.groups[0].pads[0].mute = Some(true);
        let muted_scene = compile(&muted, TransportMode::Scenes, 0).expect("muted");
        let muted_lane = muted_scene
            .lanes
            .iter()
            .find(|lane| lane.group == 0)
            .expect("group 0");
        assert!(muted_lane.events.is_empty());
    }

    #[test]
    fn clamp_and_empty_song_fallback() {
        let text = std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/project/minimal.json"),
        )
        .expect("minimal");
        let mut project = ProjectDocument::from_json(&text, "minimal").expect("valid");
        project.song = None;
        project.scenes[0].fill(None);
        let plan = compile(&project, TransportMode::Song, 0).expect("fallback");
        assert!(plan.lanes.is_empty());
        assert!(compile(&project, TransportMode::Scenes, 99).is_err());
    }

    #[test]
    fn clock_conversion_math_holds_at_both_rates() {
        for rate in [48_000u32, 44_100] {
            let frames = midi_clock_frames(rate, 120.0);
            assert!((frames - f64::from(rate) / 48.0).abs() < 1e-6);
            let tick = tick_frames(rate, 120.0);
            assert!((tick - f64::from(rate) / 192.0).abs() < 1e-6);
            assert!((bpm_from_clock_frames(rate, frames) - 120.0).abs() < 1e-9);
            assert_eq!(clock_to_internal(6.0), 24.0);
            assert_eq!(internal_to_clock(24.0), 6.0);
        }
        let frames = midi_clock_frames(48_000, 140.0);
        assert!((bpm_from_clock_frames(48_000, frames) - 140.0).abs() < 1e-9);
    }
}
