//! The 16-pad sampler model, sample preload and voice parameters (ticket 0153).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use machinista_core::{Pad, ProjectDocument, resolve_project_asset};

use crate::wav::{SampleBuffer, load as load_wav};

/// Maximum simultaneous sampler voices in the renderer.
pub const MAX_VOICES: usize = 256;

/// Envelope mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvMode {
    /// One-shot: full level until the sample ends (or note off stops it).
    OneShot,
    /// Attack-hold-decay to zero.
    Ahd,
    /// Attack-decay-sustain-release.
    Adsr,
}

/// Per-pad voice parameters derived from the pad `sampler` map.
#[derive(Debug, Clone, PartialEq)]
pub struct PadParams {
    pub mode: EnvMode,
    pub attack: f64,
    pub hold: f64,
    pub decay: f64,
    pub sustain: f32,
    pub release: f64,
    pub polyphony: usize,
    pub tune: f64,
    pub gain: f32,
    pub pan: f32,
}

impl Default for PadParams {
    fn default() -> Self {
        PadParams {
            mode: EnvMode::OneShot,
            attack: 0.0,
            hold: 0.0,
            decay: 0.25,
            sustain: 1.0,
            release: 0.1,
            polyphony: 8,
            tune: 0.0,
            gain: 1.0,
            pan: 0.0,
        }
    }
}

/// A preloaded zone ready for the audio callback.
#[derive(Debug, Clone)]
pub struct LoadedZone {
    pub sample: Arc<SampleBuffer>,
    pub start: f64,
    pub end: f64,
    pub looping: bool,
    pub loop_start: f64,
    pub loop_end: f64,
    pub xfade: f64,
    pub tune: f64,
    pub root: i64,
    pub gain: f32,
    pub pan: f32,
    pub attack: f64,
    pub decay: f64,
    pub key_lo: i64,
    pub key_hi: i64,
    pub vel_lo: i64,
    pub vel_hi: i64,
}

/// One pad's loaded zones and parameters.
#[derive(Debug, Clone, Default)]
pub struct PadSampler {
    pub zones: Vec<LoadedZone>,
    pub params: PadParams,
    pub pad_gain: f32,
    pub pad_pan: f32,
    pub note: u8,
    pub source_midi: bool,
    pub midi_channel: u8,
    pub midi_send: bool,
}

impl PadSampler {
    /// The pad note used when a controller/C4 hit does not name one.
    pub fn note(&self) -> u8 {
        self.note
    }
}

/// All loaded pads for a project, indexed `group * 16 + pad` (up to 256 slots).
#[derive(Debug, Clone, Default)]
pub struct Sampler {
    /// All pad slots, indexed `group * 16 + pad`.
    pub pads: Vec<PadSampler>,
}

impl Sampler {
    /// A legacy single-pad sampler for the bundled Milestone 1 sample (slot 0).
    pub fn legacy(sample: Arc<SampleBuffer>, target_rate: u32) -> Sampler {
        let sample = match sample.resample_to(target_rate) {
            Ok(sample) => sample,
            Err(_) => (*sample).clone(),
        };
        let frames = sample.frames() as f64;
        let zone = LoadedZone {
            sample: Arc::new(sample),
            start: 0.0,
            end: frames,
            looping: false,
            loop_start: 0.0,
            loop_end: frames,
            xfade: 0.0,
            tune: 0.0,
            root: 60,
            gain: 1.0,
            pan: 0.0,
            attack: 0.0,
            decay: 0.0,
            key_lo: 0,
            key_hi: 127,
            vel_lo: 1,
            vel_hi: 127,
        };
        let pad = PadSampler {
            zones: vec![zone],
            params: PadParams::default(),
            pad_gain: 1.0,
            pad_pan: 0.0,
            note: 60,
            source_midi: false,
            midi_channel: 1,
            midi_send: false,
        };
        Sampler { pads: vec![pad] }
    }

    /// The pad at `slot` (`group * 16 + pad`).
    pub fn pad(&self, slot: usize) -> Option<&PadSampler> {
        self.pads.get(slot)
    }

    /// Number of pad slots.
    pub fn pad_count(&self) -> usize {
        self.pads.len()
    }

    /// Load every pad/zone of a project for `target_rate`, decoding and resampling on this
    /// (control) thread. Returns the sampler and any missing/invalid sample warnings.
    pub fn load_project(
        project: &ProjectDocument,
        project_path: &Path,
        target_rate: u32,
    ) -> (Sampler, Vec<String>) {
        let base = project_path.parent().unwrap_or_else(|| Path::new("."));
        let mut cache: HashMap<std::path::PathBuf, Option<Arc<SampleBuffer>>> = HashMap::new();
        let mut warnings = Vec::new();
        let mut pads = Vec::with_capacity(project.groups.len() * 16);
        for (group_index, group) in project.groups.iter().enumerate() {
            for (pad_index, pad) in group.pads.iter().enumerate() {
                let params = PadParams::from_pad(pad);
                let pad_gain = (pad.gain_percent() as f32 / 100.0).clamp(0.0, 1.0);
                let pad_pan = pad
                    .routing
                    .as_ref()
                    .and_then(|r| r.pan.as_ref())
                    .and_then(|n| n.as_f64())
                    .unwrap_or(0.0) as f32
                    / 100.0;
                let note = pad.midi_note().unwrap_or(36 + pad_index as u8);
                let mut zones = Vec::new();
                if let Some(declared) = pad.zones.as_ref().filter(|zones| !zones.is_empty()) {
                    for (zone_index, zone) in declared.iter().enumerate() {
                        match load_zone(
                            &zone.sample,
                            base,
                            target_rate,
                            &mut cache,
                            |sample, frames| LoadedZone {
                                sample,
                                start: zone.start_frame().clamp(0, frames as i64) as f64,
                                end: if zone.end_frame() <= 0 {
                                    frames as f64
                                } else {
                                    zone.end_frame().min(frames as i64) as f64
                                },
                                looping: zone.looping(),
                                loop_start: zone.loop_start_frame().clamp(0, frames as i64) as f64,
                                loop_end: if zone.loop_end_frame() <= 0 {
                                    frames as f64
                                } else {
                                    zone.loop_end_frame().min(frames as i64) as f64
                                },
                                xfade: zone.xfade_frames().max(0) as f64,
                                tune: zone.tune_semitones(),
                                root: zone.root_note(),
                                gain: (zone.gain_percent() / 100.0) as f32,
                                pan: (zone.pan_percent() / 100.0) as f32,
                                attack: zone.attack_ms() / 1000.0,
                                decay: zone.decay_ms() / 1000.0,
                                key_lo: zone.key_low(),
                                key_hi: zone.key_high(),
                                vel_lo: zone.velocity_low(),
                                vel_hi: zone.velocity_high(),
                            },
                        ) {
                            Ok(zone) if zone.end > zone.start && zone.loop_end > zone.loop_start => {
                                zones.push(zone)
                            }
                            Ok(_) => warnings.push(format!(
                                "sample zone is empty: group {group_index} pad {} zone {zone_index}",
                                pad_index + 1
                            )),
                            Err(warning) => warnings.push(format!(
                                "group {group_index} pad {} zone {zone_index}: {warning}",
                                pad_index + 1
                            )),
                        }
                    }
                } else if let Some(sample_path) = pad.sample_path() {
                    let start = pad.start_frame();
                    let end = pad.end_frame();
                    match load_zone(
                        sample_path,
                        base,
                        target_rate,
                        &mut cache,
                        |sample, frames| {
                            let end_frame = if end == 0 {
                                frames as i64
                            } else {
                                end.min(frames as u64) as i64
                            };
                            LoadedZone {
                                sample,
                                start: start.min(end_frame as u64) as f64,
                                end: end_frame as f64,
                                looping: false,
                                loop_start: start as f64,
                                loop_end: end_frame as f64,
                                xfade: 0.0,
                                tune: 0.0,
                                root: note as i64,
                                gain: 1.0,
                                pan: 0.0,
                                attack: 0.0,
                                decay: 0.0,
                                key_lo: 0,
                                key_hi: 127,
                                vel_lo: 1,
                                vel_hi: 127,
                            }
                        },
                    ) {
                        Ok(zone) if zone.end > zone.start => zones.push(zone),
                        Ok(_) => warnings.push(format!(
                            "group {group_index} pad {} has an empty trim",
                            pad_index + 1
                        )),
                        Err(warning) => warnings.push(format!(
                            "group {group_index} pad {}: {warning}",
                            pad_index + 1
                        )),
                    }
                }
                pads.push(PadSampler {
                    zones,
                    params,
                    pad_gain,
                    pad_pan,
                    note,
                    source_midi: pad.source_kind() == "MIDI",
                    midi_channel: pad.midi_channel(),
                    midi_send: pad
                        .routing
                        .as_ref()
                        .and_then(|routing| routing.midi_send)
                        .unwrap_or(false),
                });
            }
        }
        (Sampler { pads }, warnings)
    }
}

fn load_zone(
    stored: &str,
    base: &Path,
    target_rate: u32,
    cache: &mut HashMap<std::path::PathBuf, Option<Arc<SampleBuffer>>>,
    build: impl FnOnce(Arc<SampleBuffer>, usize) -> LoadedZone,
) -> Result<LoadedZone, String> {
    let resolved = resolve_project_asset(base, stored);
    let entry = cache.entry(resolved.clone()).or_insert_with(|| {
        if !resolved.is_file() {
            return None;
        }
        match load_wav(&resolved) {
            Ok(sample) => match sample.resample_to(target_rate) {
                Ok(resampled) => Some(Arc::new(resampled)),
                Err(error) => {
                    let _ = error;
                    None
                }
            },
            Err(_) => None,
        }
    });
    let Some(sample) = entry.as_ref() else {
        return Err(format!(
            "missing or unreadable sample {}",
            resolved.display()
        ));
    };
    let frames = sample.frames();
    Ok(build(sample.clone(), frames))
}

impl PadParams {
    fn from_pad(pad: &Pad) -> PadParams {
        let values = pad.sampler.as_ref();
        let number = |key: &str, default: f64| {
            values
                .and_then(|settings| settings.values.get(key))
                .and_then(|value| value.as_f64())
                .unwrap_or(default)
        };
        let text = |key: &str, default: &str| -> String {
            values
                .and_then(|settings| settings.values.get(key))
                .and_then(|value| value.as_str())
                .unwrap_or(default)
                .to_owned()
        };
        let polyphony = match values.and_then(|settings| settings.values.get("polyphony")) {
            Some(serde_json::Value::String(kind)) if kind == "LEGATO" => 1,
            Some(serde_json::Value::Number(number)) => {
                number.as_u64().unwrap_or(8).clamp(1, 64) as usize
            }
            _ => 8,
        };
        PadParams {
            mode: match text("type", "ONESHOT").as_str() {
                "AHD" => EnvMode::Ahd,
                "ADSR" => EnvMode::Adsr,
                _ => EnvMode::OneShot,
            },
            attack: number("attack", 0.0) / 1000.0,
            hold: number("hold", 0.0) / 1000.0,
            decay: number("decay", 250.0) / 1000.0,
            sustain: (number("sustain", 100.0) / 100.0).clamp(0.0, 1.0) as f32,
            release: number("release", 100.0) / 1000.0,
            polyphony,
            tune: number("tune", 0.0),
            gain: (number("gain", 100.0) / 100.0).clamp(0.0, 2.0) as f32,
            pan: (number("pan", 0.0) / 100.0).clamp(-1.0, 1.0) as f32,
        }
    }
}
