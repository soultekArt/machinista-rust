//! The MK2/MIDI playback surface for `machinista run --project` (ticket 0157).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use machinista_audio::{AudioCommand, MidiNote};
use machinista_controller::ControlEvent;
use machinista_controller::mk2::input::button_name;
use machinista_core::{Config, Library, MidiClockMode, ProjectDocument, Xdg};
use machinista_seq::compile;

use crate::session::{PlaybackSession, SessionError, load_session};

/// One parsed incoming MIDI message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawMidi {
    /// Note on with MIDI channel 1-16.
    NoteOn {
        /// Channel.
        channel: u8,
        /// Note.
        note: u8,
        /// Velocity.
        velocity: u8,
    },
    /// Note off with MIDI channel 1-16.
    NoteOff {
        /// Channel.
        channel: u8,
        /// Note.
        note: u8,
    },
    /// A realtime byte (clock/start/continue/stop).
    Realtime(u8),
    /// Anything else.
    Other,
}

/// Parse a short MIDI message.
pub fn parse_midi(message: &[u8]) -> RawMidi {
    let Some(&status) = message.first() else {
        return RawMidi::Other;
    };
    if status >= 0xF8 {
        return RawMidi::Realtime(status);
    }
    let channel = (status & 0x0f) + 1;
    match status & 0xf0 {
        0x90 if message.len() >= 3 && message[2] > 0 => RawMidi::NoteOn {
            channel,
            note: message[1] & 0x7f,
            velocity: message[2] & 0x7f,
        },
        0x80 | 0x90 if message.len() >= 3 => RawMidi::NoteOff {
            channel,
            note: message[1] & 0x7f,
        },
        _ => RawMidi::Other,
    }
}

/// Maps incoming MIDI notes to pads in the current group by pad note.
#[derive(Debug, Clone)]
pub struct MidiRouter {
    channel: u8,
    group: usize,
    notes: HashMap<u8, u8>,
    active: HashMap<u8, u8>,
}

impl MidiRouter {
    /// Build a router for `channel` and `group`; `notes` maps pad index -> MIDI note.
    pub fn new(channel: u8, group_notes: &[u8]) -> MidiRouter {
        MidiRouter::new_for_group(channel, 0, group_notes)
    }

    /// Build a router whose pad notes address `group * 16 + pad` sampler slots.
    pub fn new_for_group(channel: u8, group: usize, group_notes: &[u8]) -> MidiRouter {
        let mut notes = HashMap::new();
        let base = group.saturating_mul(16);
        for (slot, note) in group_notes.iter().enumerate().take(16) {
            let target = base + slot;
            if let Ok(target) = u8::try_from(target) {
                notes.entry(*note).or_insert(target);
            }
        }
        MidiRouter {
            channel,
            group,
            notes,
            active: HashMap::new(),
        }
    }

    /// Build from the project's current group.
    pub fn from_project(project: &ProjectDocument, channel: u8) -> MidiRouter {
        MidiRouter::from_project_group(project, channel, 0)
    }

    /// Build from a specific group, routing notes to that group's sampler slots.
    pub fn from_project_group(project: &ProjectDocument, channel: u8, group: usize) -> MidiRouter {
        let notes: Vec<u8> = project
            .groups
            .get(group)
            .map(|group| {
                group
                    .pads
                    .iter()
                    .enumerate()
                    .map(|(slot, pad)| pad.midi_note().unwrap_or(36 + slot as u8))
                    .collect()
            })
            .unwrap_or_default();
        MidiRouter::new_for_group(channel, group, &notes)
    }

    /// The group whose pads this router addresses.
    pub fn group(&self) -> usize {
        self.group
    }

    /// Handle a raw MIDI message; returns the audio command when applicable.
    pub fn handle(&mut self, message: RawMidi) -> Option<AudioCommand> {
        match message {
            RawMidi::NoteOn {
                channel,
                note,
                velocity,
            } if channel == self.channel => {
                let slot = *self.notes.get(&note)?;
                self.active.insert(note, slot);
                Some(AudioCommand::NoteOnAt {
                    slot,
                    velocity: u16::from(velocity),
                    key: note,
                })
            }
            RawMidi::NoteOff { channel, note } if channel == self.channel => {
                let slot = self.active.remove(&note)?;
                Some(AudioCommand::NoteOff { slot })
            }
            _ => None,
        }
    }

    /// Forget active notes (e.g. after a MIDI disconnect).
    pub fn clear(&mut self) -> Vec<AudioCommand> {
        let slots: std::collections::BTreeSet<u8> =
            self.active.drain().map(|(_, slot)| slot).collect();
        slots
            .into_iter()
            .map(|slot| AudioCommand::NoteOff { slot })
            .collect()
    }
}

/// Maps MK2 controller events for the `run` transport surface.
#[derive(Debug, Default)]
pub struct ControllerRouter {
    shift: bool,
    group: usize,
}

impl ControllerRouter {
    /// A router whose pads address the given group's sampler slots.
    pub fn with_group(group: usize) -> ControllerRouter {
        ControllerRouter {
            shift: false,
            group,
        }
    }

    /// Change the selected group.
    pub fn set_group(&mut self, group: usize) {
        self.group = group;
    }

    /// The selected group.
    pub fn group(&self) -> usize {
        self.group
    }

    fn pad_slot(&self, pad: u8) -> Option<u8> {
        if pad >= 16 {
            return None;
        }
        u8::try_from(self.group.checked_mul(16)?.checked_add(usize::from(pad))?).ok()
    }

    /// Handle one control event given current transport state.
    pub fn handle(&mut self, event: ControlEvent, playing: bool) -> Vec<AudioCommand> {
        match event {
            ControlEvent::PadOn { slot, pressure } if slot < 16 => self
                .pad_slot(slot)
                .map(|slot| {
                    vec![AudioCommand::NoteOn {
                        slot,
                        velocity: pressure,
                    }]
                })
                .unwrap_or_default(),
            ControlEvent::PadOff { slot, .. } if slot < 16 => self
                .pad_slot(slot)
                .map(|slot| vec![AudioCommand::NoteOff { slot }])
                .unwrap_or_default(),
            ControlEvent::Button { control, pressed } => match button_name(control) {
                "SHIFT" => {
                    self.shift = pressed;
                    Vec::new()
                }
                "MUTE" if pressed && self.shift => vec![AudioCommand::Panic],
                "PLAY" if pressed => {
                    if playing {
                        vec![AudioCommand::Stop]
                    } else {
                        vec![AudioCommand::Play]
                    }
                }
                "STOP" if pressed => vec![AudioCommand::Stop],
                "RESTART" if pressed => vec![AudioCommand::Restart],
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    }
}

/// Encode a sequencer MIDI note for a midir output connection.
pub fn midi_note_bytes(note: MidiNote) -> [u8; 3] {
    crate::midi_clock::note_bytes(note.channel, note.note, note.velocity, note.on)
}

/// Build the empty `new_project()` document in memory.
pub fn empty_project() -> Result<ProjectDocument, SessionError> {
    use serde_json::json;
    let pads: Vec<serde_json::Value> = (0..16)
        .map(|slot| {
            json!({
                "sample": null, "start": 0, "end": 0, "gain": 80,
                "mute": false, "solo": false, "source": "SAMPLE",
                "note": 36 + slot, "channel": 1
            })
        })
        .collect();
    let patterns: Vec<serde_json::Value> = (0..16)
        .map(|_| {
            serde_json::Value::Array(
                (0..16)
                    .map(|_| serde_json::Value::Array(vec![serde_json::Value::Bool(false); 16]))
                    .collect(),
            )
        })
        .collect();
    let groups: Vec<serde_json::Value> = (0..8)
        .map(|_| json!({"pads": pads, "patterns": patterns}))
        .collect();
    let mut scenes = vec![json!([0, 0, 0, 0, 0, 0, 0, 0])];
    for _ in 1..16 {
        scenes.push(json!([null, null, null, null, null, null, null, null]));
    }
    let value = json!({
        "schema_version": 1, "name": "UNTITLED", "tempo": 120,
        "groups": groups, "scenes": scenes, "song": []
    });
    Ok(ProjectDocument::from_json(
        &value.to_string(),
        "new project",
    )?)
}

/// Resolve the project for `run` from `--project` or the library current project.
pub fn load_run_session(
    config: &Config,
    xdg: &Xdg,
    root: Option<&Path>,
    project: Option<&Path>,
    rate: u32,
) -> Result<PlaybackSession, SessionError> {
    if let Some(path) = project {
        return load_session(path, None, 0, rate);
    }
    let library = Library::resolve(xdg, config, root);
    let path = library.current_project();
    if path.is_file() {
        return load_session(&path, None, 0, rate);
    }
    let loaded = empty_project()?;
    let (project, recovered) = match crate::controller::persist::recover_project(&path, &loaded) {
        Some(candidate) => (candidate, true),
        None => (loaded, false),
    };
    let mode = crate::session::default_mode(&project);
    let plan = Arc::new(compile(&project, mode, 0)?);
    let (sampler, warnings) = machinista_audio::Sampler::load_project(&project, &path, rate);
    Ok(PlaybackSession {
        project,
        path,
        sampler: Arc::new(sampler),
        plan,
        warnings,
        recovered,
        new_project: !recovered,
    })
}

/// Parse configured MIDI clock mode.
pub fn clock_mode(config: &Config) -> MidiClockMode {
    config.midi.clock
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midi_notes_map_to_pads_by_note_and_channel() {
        let mut router = MidiRouter::new(1, &[36, 37, 38]);
        assert_eq!(
            router.handle(RawMidi::NoteOn {
                channel: 1,
                note: 37,
                velocity: 90
            }),
            Some(AudioCommand::NoteOnAt {
                slot: 1,
                velocity: 90,
                key: 37
            })
        );
        assert_eq!(
            router.handle(RawMidi::NoteOff {
                channel: 1,
                note: 37
            }),
            Some(AudioCommand::NoteOff { slot: 1 })
        );
        assert_eq!(
            router.handle(RawMidi::NoteOn {
                channel: 2,
                note: 37,
                velocity: 90
            }),
            None
        );
        assert_eq!(
            router.handle(RawMidi::NoteOn {
                channel: 1,
                note: 99,
                velocity: 90
            }),
            None
        );
    }

    #[test]
    fn raw_midi_parses_note_messages_and_realtime() {
        assert_eq!(
            parse_midi(&[0x93, 60, 100]),
            RawMidi::NoteOn {
                channel: 4,
                note: 60,
                velocity: 100
            }
        );
        assert_eq!(
            parse_midi(&[0x83, 60, 0]),
            RawMidi::NoteOff {
                channel: 4,
                note: 60
            }
        );
        assert_eq!(parse_midi(&[0xFA]), RawMidi::Realtime(0xFA));
        assert_eq!(
            parse_midi(&[0x90, 60, 0]),
            RawMidi::NoteOff {
                channel: 1,
                note: 60
            }
        );
        assert_eq!(parse_midi(&[0xB0, 7, 100]), RawMidi::Other);
    }

    #[test]
    fn controller_pads_transport_and_panic_map() {
        let mut router = ControllerRouter::default();
        let pad_event = ControlEvent::PadOn {
            slot: 5,
            pressure: 900,
        };
        assert_eq!(
            router.handle(pad_event, false),
            vec![AudioCommand::NoteOn {
                slot: 5,
                velocity: 900
            }]
        );
        assert_eq!(
            router.handle(ControlEvent::PadOff { slot: 5, peak: 0 }, false),
            vec![AudioCommand::NoteOff { slot: 5 }]
        );
        // Button control ids are the raw bit indexes from the MK2 protocol:
        // RESTART 32, PLAY 36, SHIFT 39, MUTE 47.
        assert_eq!(
            router.handle(
                ControlEvent::Button {
                    control: 36,
                    pressed: true
                },
                false
            ),
            vec![AudioCommand::Play]
        );
        assert_eq!(
            router.handle(
                ControlEvent::Button {
                    control: 36,
                    pressed: true
                },
                true
            ),
            vec![AudioCommand::Stop]
        );
        assert_eq!(
            router.handle(
                ControlEvent::Button {
                    control: 32,
                    pressed: true
                },
                true
            ),
            vec![AudioCommand::Restart]
        );
        assert!(
            router
                .handle(
                    ControlEvent::Button {
                        control: 39,
                        pressed: true
                    },
                    false
                )
                .is_empty()
        );
        assert_eq!(
            router.handle(
                ControlEvent::Button {
                    control: 47,
                    pressed: true
                },
                false
            ),
            vec![AudioCommand::Panic]
        );
    }

    #[test]
    fn midi_and_controller_routers_use_group_offset_slots() {
        let mut midi = MidiRouter::new_for_group(1, 2, &[36, 37, 38]);
        assert_eq!(midi.group(), 2);
        assert_eq!(
            midi.handle(RawMidi::NoteOn {
                channel: 1,
                note: 37,
                velocity: 90
            }),
            Some(AudioCommand::NoteOnAt {
                slot: 33,
                velocity: 90,
                key: 37
            })
        );
        assert_eq!(
            midi.handle(RawMidi::NoteOff {
                channel: 1,
                note: 37
            }),
            Some(AudioCommand::NoteOff { slot: 33 })
        );
        let mut controller = ControllerRouter::with_group(1);
        assert_eq!(controller.group(), 1);
        assert_eq!(
            controller.handle(
                ControlEvent::PadOn {
                    slot: 5,
                    pressure: 700
                },
                false
            ),
            vec![AudioCommand::NoteOn {
                slot: 21,
                velocity: 700
            }]
        );
        assert_eq!(
            controller.handle(ControlEvent::PadOff { slot: 5, peak: 700 }, false),
            vec![AudioCommand::NoteOff { slot: 21 }]
        );
        controller.set_group(15);
        assert_eq!(
            controller.handle(
                ControlEvent::PadOn {
                    slot: 15,
                    pressure: 4095
                },
                false
            ),
            vec![AudioCommand::NoteOn {
                slot: 255,
                velocity: 4095
            }]
        );
    }

    #[test]
    fn empty_project_is_valid() {
        let project = empty_project().expect("empty project");
        assert_eq!(project.name, "UNTITLED");
        assert_eq!(project.groups.len(), 8);
        assert_eq!(project.scenes.len(), 16);
    }

    #[test]
    fn midi_note_bytes_encode_channels() {
        let bytes = midi_note_bytes(MidiNote {
            channel: 2,
            note: 64,
            velocity: 80,
            on: true,
        });
        assert_eq!(bytes, [0x91, 64, 80]);
        let bytes = midi_note_bytes(MidiNote {
            channel: 2,
            note: 64,
            velocity: 0,
            on: false,
        });
        assert_eq!(bytes, [0x81, 64, 0]);
    }
}
