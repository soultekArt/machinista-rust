//! Live MK2 controller-session contract (ticket 0171): replay/fake-transport tests.
//!
//! The session is driven through its public seams (`AudioSink`, `ControllerOutput`,
//! `ControlEvent`) so the same code runs against real HID/audio in the binary.

use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;

use machinista_app::controller::ControllerState;
use machinista_app::controller::session::{AudioSink, ControllerOutput, ControllerSession};
use machinista_audio::{AudioCommand, MidiNote, Sampler, SeqStatus, StreamStats};
use machinista_controller::ControlEvent;
use machinista_controller::mk2::display::{LEFT_REPORT, RIGHT_REPORT};
use machinista_controller::mk2::input::BUTTONS;
use machinista_controller::mk2::screens::Page;
use machinista_core::ProjectDocument;
use machinista_seq::{SequencePlan, TransportMode};
use serde_json::Number;

fn fixture_project() -> (ProjectDocument, PathBuf) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/project/rich.json");
    let mut project = ProjectDocument::load(&path).expect("rich fixture");
    project.tempo = Number::from(128);
    project.timing = Some(machinista_core::TimingSettings {
        grid: Some("1/16".to_owned()),
        grid_on: Some(true),
        nudge: Some("1/16".to_owned()),
        swing: Some(0),
        strength: Some(100),
        target: Some("GROUP".to_owned()),
        metro: Some(false),
        metro_level: Some(35),
        count_bars: Some(1),
        record_quantize: Some(true),
        ..Default::default()
    });
    for (index, group) in project.groups.iter_mut().enumerate() {
        group.patterns = (0..16).map(|_| vec![vec![false; 16]; 16]).collect();
        group.pattern_lengths = None;
        if index != 0 {
            for pad in &mut group.pads {
                pad.sample = None;
            }
        }
    }
    (project, path)
}

fn button(name: &str) -> ControlEvent {
    let control = BUTTONS
        .iter()
        .position(|candidate| *candidate == name)
        .unwrap_or_else(|| panic!("unknown button {name}")) as u16;
    ControlEvent::Button {
        control,
        pressed: true,
    }
}

fn encoder(index: u8, delta: i16) -> ControlEvent {
    ControlEvent::Encoder { index, delta }
}

fn release(name: &str) -> ControlEvent {
    let control = BUTTONS
        .iter()
        .position(|candidate| *candidate == name)
        .unwrap_or_else(|| panic!("unknown button {name}")) as u16;
    ControlEvent::Button {
        control,
        pressed: false,
    }
}

struct FakeAudio {
    status: SeqStatus,
    commands: Vec<AudioCommand>,
    plans: Vec<Arc<SequencePlan>>,
    midi: VecDeque<MidiNote>,
    sample_rate: u32,
    samplers: Vec<Arc<Sampler>>,
}

impl Default for FakeAudio {
    fn default() -> FakeAudio {
        FakeAudio {
            status: SeqStatus::default(),
            commands: Vec::new(),
            plans: Vec::new(),
            midi: VecDeque::new(),
            sample_rate: 48_000,
            samplers: Vec::new(),
        }
    }
}

impl AudioSink for FakeAudio {
    fn send(&mut self, command: AudioCommand) -> Result<(), String> {
        self.commands.push(command);
        Ok(())
    }

    fn set_plan(&mut self, plan: Arc<SequencePlan>) -> Result<(), String> {
        self.plans.push(plan);
        Ok(())
    }

    fn seq_status(&self) -> SeqStatus {
        self.status
    }

    fn drain_midi(&mut self) -> Vec<MidiNote> {
        self.midi.drain(..).collect()
    }

    fn maintain(&mut self) {}

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn set_sampler(&mut self, sampler: Arc<Sampler>) -> Result<(), String> {
        self.samplers.push(sampler);
        Ok(())
    }
}

#[derive(Default)]
struct FakeOutput {
    reports: Vec<Vec<u8>>,
    fail: bool,
}

impl ControllerOutput for FakeOutput {
    fn write_report(&mut self, report: &[u8]) -> Result<(), String> {
        if self.fail {
            return Err("controller gone".to_owned());
        }
        self.reports.push(report.to_vec());
        Ok(())
    }
}

impl FakeOutput {
    fn by_id(&self, id: u8) -> Vec<&Vec<u8>> {
        self.reports
            .iter()
            .filter(|report| report.first() == Some(&id))
            .collect()
    }

    fn transport(&self, name: &str) -> u8 {
        let report = self
            .by_id(0x81)
            .into_iter()
            .last()
            .expect("transport LED report");
        let index = machinista_controller::mk2::leds::TRANSPORT
            .iter()
            .position(|candidate| *candidate == name)
            .expect("transport name");
        report[49 + index]
    }

    fn group_rgb(&self, letter: char) -> [u8; 3] {
        let report = self.by_id(0x81).into_iter().last().expect("group report");
        let index = (letter as u8 - b'A') as usize;
        [
            report[1 + index * 6],
            report[2 + index * 6],
            report[3 + index * 6],
        ]
    }

    fn pad_rgb(&self, slot: u8) -> [u8; 3] {
        let report = self.by_id(0x80).into_iter().last().expect("pad report");
        let raw = machinista_controller::mk2::pads::PAD_SLOTS
            .iter()
            .position(|candidate| *candidate == slot)
            .expect("pad slot");
        [
            report[1 + raw * 3],
            report[2 + raw * 3],
            report[3 + raw * 3],
        ]
    }

    fn button(&self, name: &str) -> u8 {
        let report = self.by_id(0x82).into_iter().last().expect("button report");
        let index = machinista_controller::mk2::leds::LED_BUTTONS
            .iter()
            .position(|candidate| *candidate == name)
            .expect("button name");
        report[1 + index]
    }
}

fn core_fixture_project() -> (ProjectDocument, PathBuf) {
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
        .map(|_| json!((0..16).map(|_| vec![false; 32]).collect::<Vec<Vec<bool>>>()))
        .collect();
    let groups: Vec<serde_json::Value> = (0..8)
        .map(|_| json!({"pads": pads, "patterns": patterns}))
        .collect();
    let mut scenes = vec![json!([0, 0, 0, 0, 0, 0, 0, 0])];
    for _ in 1..16 {
        scenes.push(json!([null, null, null, null, null, null, null, null]));
    }
    let value = json!({
        "schema_version": 1, "name": "CORE FIXTURE", "tempo": 120,
        "groups": groups, "scenes": scenes, "song": []
    });
    let path = PathBuf::from("core-fixture.json");
    let project = ProjectDocument::from_json(&value.to_string(), "core fixture").expect("valid");
    (project, path)
}

fn unpack_display(reports: &[&Vec<u8>]) -> Vec<u8> {
    assert_eq!(reports.len(), 8, "eight display reports");
    let mut packed = Vec::new();
    for report in reports {
        assert_eq!(report.len(), 265);
        packed.extend_from_slice(&report[9..]);
    }
    let mut pixels = Vec::with_capacity(256 * 64);
    for byte in packed {
        for bit in (0..8).rev() {
            if pixels.len() == 256 * 64 {
                break;
            }
            pixels.push((byte >> bit) & 1);
        }
    }
    pixels
}

#[test]
fn live_status_screen_frames_match_the_original_renderer_goldens() {
    let (project, path) = core_fixture_project();
    let state = ControllerState::new(project, path);
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();
    let mut output = FakeOutput::default();
    session
        .service(&mut audio, &mut output, 0)
        .expect("stopped frame");

    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/controller");
    let expected_left = std::fs::read(dir.join("status-stopped-left.bin")).expect("left golden");
    let expected_right = std::fs::read(dir.join("status-stopped-right.bin")).expect("right golden");
    assert_eq!(unpack_display(&output.by_id(LEFT_REPORT)), expected_left);
    assert_eq!(unpack_display(&output.by_id(RIGHT_REPORT)), expected_right);

    audio.status = SeqStatus {
        tick: 120.0,
        playing: true,
        count_in: false,
        ..SeqStatus::default()
    };
    let mut playing = FakeOutput::default();
    session
        .service(&mut audio, &mut playing, 20)
        .expect("playing frame");
    let expected_left = std::fs::read(dir.join("status-playing-left.bin")).expect("left golden");
    let expected_right = std::fs::read(dir.join("status-playing-right.bin")).expect("right golden");
    assert_eq!(unpack_display(&playing.by_id(LEFT_REPORT)), expected_left);
    // Only the left screen changed (the transport detail); the unchanged right screen is
    // skipped by the encoder and still carries the stopped golden's pixels on the device.
    let right_reports = playing.by_id(RIGHT_REPORT);
    let right_reports = if right_reports.is_empty() {
        output.by_id(RIGHT_REPORT)
    } else {
        right_reports
    };
    assert_eq!(unpack_display(&right_reports), expected_right);
}

fn session() -> ControllerSession {
    let (project, path) = fixture_project();
    session_with(project, path)
}

fn session_with(project: ProjectDocument, path: PathBuf) -> ControllerSession {
    let state = ControllerState::new(project, path);
    ControllerSession::new(state, TransportMode::Scenes).expect("session")
}

#[test]
fn live_input_updates_state_and_routes_pads_with_the_group_offset() {
    let mut session = session();
    let mut audio = FakeAudio::default();

    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 5,
                pressure: 900,
            },
            &mut audio,
        )
        .expect("pad on");
    assert_eq!(
        audio.commands.last(),
        Some(&AudioCommand::NoteOn {
            slot: 5,
            velocity: 900
        })
    );
    session
        .handle_event(ControlEvent::PadOff { slot: 5, peak: 900 }, &mut audio)
        .expect("pad off");
    assert_eq!(
        audio.commands.last(),
        Some(&AudioCommand::NoteOff { slot: 5 })
    );

    // GROUP B selects group 1; pads address group * 16 + pad.
    session
        .handle_event(button("GROUP B"), &mut audio)
        .expect("group b");
    assert_eq!(session.state().group, 1);
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 5,
                pressure: 700,
            },
            &mut audio,
        )
        .expect("grouped pad on");
    assert_eq!(
        audio.commands.last(),
        Some(&AudioCommand::NoteOn {
            slot: 21,
            velocity: 700
        })
    );

    // Switching group while a pad is held must release the original sampler slot, not
    // the new group's slot.
    session
        .handle_event(button("GROUP C"), &mut audio)
        .expect("group c");
    session
        .handle_event(ControlEvent::PadOff { slot: 5, peak: 700 }, &mut audio)
        .expect("grouped pad off");
    assert_eq!(
        audio.commands.last(),
        Some(&AudioCommand::NoteOff { slot: 21 })
    );

    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 5,
                pressure: 800,
            },
            &mut audio,
        )
        .expect("group c pad on");
    assert_eq!(
        audio.commands.last(),
        Some(&AudioCommand::NoteOn {
            slot: 37,
            velocity: 800
        })
    );
    session
        .handle_event(ControlEvent::PadOff { slot: 5, peak: 800 }, &mut audio)
        .expect("group c pad off");
    assert_eq!(
        audio.commands.last(),
        Some(&AudioCommand::NoteOff { slot: 37 })
    );

    // Transport, restart, shift and panic keep the existing behaviour.
    session
        .handle_event(button("PLAY"), &mut audio)
        .expect("play");
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Play));
    assert!(session.state().playing);
    session
        .handle_event(button("PLAY"), &mut audio)
        .expect("stop");
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Stop));
    assert!(!session.state().playing);
    session
        .handle_event(button("RESTART"), &mut audio)
        .expect("restart");
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Restart));
    session
        .handle_event(release("RESTART"), &mut audio)
        .expect("restart up");
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    assert!(session.state().shift);
    session
        .handle_event(button("MUTE"), &mut audio)
        .expect("shift+mute panic");
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Panic));
    session
        .handle_event(release("MUTE"), &mut audio)
        .expect("mute up");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    assert!(!session.state().shift);
}

#[test]
fn live_status_snapshot_carries_transport_selection_tempo_and_timing_indicators() {
    let mut session = session();
    let mut audio = FakeAudio::default();

    let snapshot = session.snapshot();
    assert_eq!(snapshot.project, "M2 RICH FIXTURE");
    assert_eq!(snapshot.tempo, 128.0);
    assert_eq!(snapshot.title, "M2 RICH FIXTURE");
    assert_eq!(snapshot.detail, "1:1:1");
    assert_eq!(snapshot.position, "1:1:1");
    assert_eq!(snapshot.transport, "STOP P01 1/1 BAR");
    assert_eq!(snapshot.group, 0);
    assert_eq!(snapshot.pad, 0);
    assert_eq!(snapshot.scene, 0);
    assert!(!snapshot.playing);
    assert!(!snapshot.recording);
    assert!(!snapshot.count_in);
    assert!(!snapshot.metronome);
    assert_eq!(snapshot.choice.as_deref(), Some("OUTPUT"));
    assert_eq!(snapshot.headings, ("AUDIO".to_owned(), String::new()));
    assert_eq!(snapshot.keys[0], "MASTER");
    assert_eq!(snapshot.active_left, vec![0]);
    assert_eq!(snapshot.active_right, vec![0]);
    assert_eq!(snapshot.fields[0].as_ref().unwrap().label, "DEST.");
    assert_eq!(snapshot.fields[0].as_ref().unwrap().value, "PARENT");
    assert_eq!(snapshot.fields[2].as_ref().unwrap().label, "LEVEL");

    audio.status = SeqStatus {
        tick: 24.0,
        playing: true,
        count_in: false,
        ..SeqStatus::default()
    };
    session.sync_status(audio.status);
    let snapshot = session.snapshot();
    assert!(snapshot.playing);
    assert_eq!(snapshot.position, "1:1:2");
    assert_eq!(snapshot.detail, "PLAY 1:1:2");
    assert_eq!(snapshot.transport, "PLAY P01 1/1 BAR");

    audio.status = SeqStatus {
        tick: -96.0,
        playing: false,
        count_in: true,
        ..SeqStatus::default()
    };
    session.sync_status(audio.status);
    let snapshot = session.snapshot();
    assert!(snapshot.count_in);
    assert_eq!(snapshot.detail, "COUNT IN 1:1:1");
    assert_eq!(snapshot.transport, "COUNT IN");

    session
        .handle_event(button("GROUP B"), &mut audio)
        .expect("group");
    let snapshot = session.snapshot();
    assert_eq!(snapshot.group, 1);
    assert_eq!(snapshot.project, "M2 RICH FIXTURE");
}

#[test]
fn display_and_led_pipeline_sends_both_screens_then_skips_unchanged_frames() {
    let mut session = session();
    let mut audio = FakeAudio::default();
    let mut output = FakeOutput::default();

    let stats = session
        .service(&mut audio, &mut output, 0)
        .expect("first service");
    let left = output.by_id(LEFT_REPORT);
    let right = output.by_id(RIGHT_REPORT);
    assert_eq!(left.len(), 8, "left display has 8 reports");
    assert_eq!(right.len(), 8, "right display has 8 reports");
    assert!(left.iter().all(|report| report.len() == 265));
    assert!(right.iter().all(|report| report.len() == 265));
    assert_eq!(stats.display_reports, 16);
    assert_eq!(stats.frames_rendered, 2);
    assert_eq!(stats.frames_skipped, 0);

    let mono = output.by_id(0x82);
    let group = output.by_id(0x81);
    let pad = output.by_id(0x80);
    assert_eq!(mono.len(), 1);
    assert_eq!(group.len(), 1);
    assert_eq!(pad.len(), 1);
    assert_eq!(mono[0].len(), 32);
    assert_eq!(group[0].len(), 57);
    assert_eq!(pad[0].len(), 49);
    assert_eq!(stats.led_reports, 3);
    assert_eq!(stats.led_updates, 1);
    assert_eq!(output.transport("PLAY"), 8, "stopped transport LED is dim");

    // Nothing changed: no display reports, no LED reports.
    let mut again = FakeOutput::default();
    let stats = session
        .service(&mut audio, &mut again, 20)
        .expect("second service");
    assert!(
        again.reports.is_empty(),
        "unchanged frame and LEDs are skipped"
    );
    assert_eq!(stats.display_reports, 0);
    assert_eq!(stats.led_reports, 0);

    // Changing tempo changes the snapshot but not the PAD pixels: the renderer runs, both
    // display frames are compared and skipped as unchanged.
    session.state_mut().project.tempo = Number::from(130);
    let mut stable = FakeOutput::default();
    let stats = session
        .service(&mut audio, &mut stable, 40)
        .expect("tempo service");
    assert_eq!(stats.frames_rendered, 2);
    assert_eq!(stats.frames_skipped, 2);
    assert_eq!(stable.by_id(LEFT_REPORT).len(), 0);
    assert_eq!(stable.by_id(RIGHT_REPORT).len(), 0);

    // The next state change that affects pixels is sent, and playing updates the transport LED.
    audio.status = SeqStatus {
        tick: 24.0,
        playing: true,
        count_in: false,
        ..SeqStatus::default()
    };
    let mut playing = FakeOutput::default();
    session
        .service(&mut audio, &mut playing, 60)
        .expect("playing service");
    assert_eq!(playing.by_id(LEFT_REPORT).len(), 8);
    assert_eq!(
        playing.by_id(RIGHT_REPORT).len(),
        0,
        "only the changed left screen is resent"
    );
    assert_eq!(playing.transport("PLAY"), 85);
    assert_eq!(playing.group_rgb('A'), [100, 25, 0]);
    // Rich fixture pad 0 has a sample, so its LED is lit in the group palette.
    assert_ne!(playing.pad_rgb(0), [0, 0, 0]);
}

#[test]
fn hotplug_disconnect_and_reconnect_recovers_without_stopping_audio() {
    let mut session = session();
    let mut audio = FakeAudio {
        status: SeqStatus {
            tick: 120.0,
            playing: true,
            count_in: false,
            ..SeqStatus::default()
        },
        ..FakeAudio::default()
    };
    let mut output = FakeOutput::default();
    session
        .service(&mut audio, &mut output, 0)
        .expect("initial service");
    let initial_reports = output.reports.clone();
    let commands_before = audio.commands.len();

    // Hold a pad, then the output fails (unplug).
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 1024,
            },
            &mut audio,
        )
        .expect("pad on");
    assert_eq!(
        audio.commands.last(),
        Some(&AudioCommand::NoteOn {
            slot: 0,
            velocity: 1024
        })
    );
    output.fail = true;
    audio.status.tick = 144.0;
    let error = session.service(&mut audio, &mut output, 20);
    assert!(
        error.is_err(),
        "write error is reported for hotplug handling"
    );

    session
        .controller_disconnected(&mut audio)
        .expect("disconnect cleanup");
    assert_eq!(
        audio.commands.last(),
        Some(&AudioCommand::NoteOff { slot: 0 }),
        "held pad is released on disconnect"
    );
    assert!(
        !audio.commands.iter().any(|command| matches!(
            command,
            AudioCommand::Stop | AudioCommand::Panic | AudioCommand::Restart | AudioCommand::Play
        )),
        "disconnect must not stop or reset audio: {:?}",
        &audio.commands[commands_before..]
    );
    assert!(
        audio.status.playing,
        "engine keeps playing during controller loss"
    );

    // Reconnect: encoder cache is cleared and the full display/LED state is resent.
    let mut reconnected = FakeOutput::default();
    session.controller_connected();
    let stats = session
        .service(&mut audio, &mut reconnected, 20)
        .expect("reconnect service");
    assert_eq!(stats.display_reports, 16);
    assert_eq!(stats.led_reports, 3);
    assert_eq!(
        reconnected.by_id(LEFT_REPORT).len(),
        8,
        "display is refreshed after reconnect"
    );
    assert_eq!(
        reconnected.by_id(RIGHT_REPORT).len(),
        8,
        "display is refreshed after reconnect"
    );
    assert_ne!(reconnected.reports, initial_reports, "position advanced");

    // Input works again after reconnect.
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 1,
                pressure: 512,
            },
            &mut audio,
        )
        .expect("pad after reconnect");
    assert_eq!(
        audio.commands.last(),
        Some(&AudioCommand::NoteOn {
            slot: 1,
            velocity: 512
        })
    );
}

#[test]
fn latest_wins_queue_keeps_only_the_newest_value() {
    use machinista_app::controller::session::LatestSlot;
    let slot: LatestSlot<u32> = LatestSlot::new();
    assert_eq!(slot.take(), None);
    assert_eq!(slot.publish(1), None);
    assert_eq!(slot.publish(2), Some(1));
    assert_eq!(slot.publish(3), Some(2));
    assert_eq!(slot.take(), Some(3));
    assert_eq!(slot.take(), None);
}

#[test]
fn every_group_and_every_pad_routes_to_group_times_sixteen_plus_pad() {
    let mut session = session();
    let mut audio = FakeAudio::default();
    for group in 0..8usize {
        let letter = (b'A' + group as u8) as char;
        session
            .handle_event(button(&format!("GROUP {letter}")), &mut audio)
            .expect("group button");
        assert_eq!(session.state().group, group);
        for pad in 0..16u8 {
            let pressure = 100 + u16::from(pad) * 100;
            session
                .handle_event(
                    ControlEvent::PadOn {
                        slot: pad,
                        pressure,
                    },
                    &mut audio,
                )
                .expect("pad on");
            assert_eq!(
                audio.commands.last(),
                Some(&AudioCommand::NoteOn {
                    slot: (group * 16 + usize::from(pad)) as u8,
                    velocity: pressure
                }),
                "group {group} pad {pad}"
            );
            session
                .handle_event(
                    ControlEvent::PadOff {
                        slot: pad,
                        peak: pressure,
                    },
                    &mut audio,
                )
                .expect("pad off");
            assert_eq!(
                audio.commands.last(),
                Some(&AudioCommand::NoteOff {
                    slot: (group * 16 + usize::from(pad)) as u8
                }),
                "group {group} pad {pad} release"
            );
        }
    }
}

#[test]
fn group_cards_display_and_group_led_mask_follow_selection() {
    let (mut project, path) = fixture_project();
    let sample = serde_json::Value::String("samples/pad1-440.wav".to_owned());
    project.groups[1].pads[0].sample = Some(sample);
    let mut session = session_with(project, path);
    let mut audio = FakeAudio::default();
    let mut output = FakeOutput::default();

    session
        .handle_named_button("GROUP", true, &mut audio)
        .expect("open group cards");
    assert_eq!(session.state().page, Page::Group);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.page, Page::Group);
    assert_eq!(snapshot.headings, ("GROUP".to_owned(), "GROUP".to_owned()));
    assert_eq!(snapshot.keys[0], "GROUP");
    let cards = snapshot.group_cards.as_ref().expect("group cards");
    assert_eq!(cards.len(), 8);
    assert_eq!(cards[0].label, "A");
    assert!(cards[0].present && cards[0].selected);
    assert!(cards[1].present && !cards[1].selected);
    assert!(!cards[2].present);

    let stats = session
        .service(&mut audio, &mut output, 0)
        .expect("group display");
    assert!(stats.display_reports > 0);
    assert_eq!(output.group_rgb('A'), [100, 25, 0]);
    assert_eq!(output.group_rgb('B'), [11, 0, 0]);
    assert_eq!(output.group_rgb('C'), [0, 0, 0]);
    assert_eq!(output.button("DISPLAY 1"), 25);
    assert_eq!(output.button("DISPLAY 4"), 0);

    session
        .handle_event(button("GROUP B"), &mut audio)
        .expect("select group b");
    assert_eq!(session.state().group, 1);
    let snapshot = session.snapshot();
    let cards = snapshot.group_cards.as_ref().expect("group cards");
    assert!(cards[1].selected);
    assert!(!cards[0].selected);

    let mut selected = FakeOutput::default();
    session
        .service(&mut audio, &mut selected, 20)
        .expect("selected group display");
    assert_eq!(selected.group_rgb('A'), [12, 3, 0]);
    assert_eq!(selected.group_rgb('B'), [95, 0, 0]);
    // On the GROUP cards the pads themselves stay dark.
    assert_eq!(selected.pad_rgb(0), [0, 0, 0]);

    session
        .handle_named_button("GROUP", false, &mut audio)
        .expect("close group cards");
    assert_eq!(session.state().page, Page::Pad);
    let mut focused = FakeOutput::default();
    session
        .service(&mut audio, &mut focused, 20)
        .expect("pad focus display");
    // Back on PAD the focused group's present pad uses the group palette.
    assert_eq!(focused.pad_rgb(0), [95, 0, 0]);
}

#[test]
fn mute_view_toggles_pads_and_groups_and_suppresses_triggering() {
    let (mut project, path) = fixture_project();
    let sample = serde_json::Value::String("samples/pad1-440.wav".to_owned());
    project.groups[0].pads[1].sample = Some(sample.clone());
    project.groups[1].pads[0].sample = Some(sample);
    let mut session = session_with(project, path);
    let mut audio = FakeAudio::default();
    let mut output = FakeOutput::default();
    session
        .service(&mut audio, &mut output, 0)
        .expect("initial");

    session
        .handle_event(button("MUTE"), &mut audio)
        .expect("mute mode");
    assert_eq!(session.state().page, Page::Mute);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.headings, ("MUTE".to_owned(), "MUTE".to_owned()));
    assert_eq!(snapshot.keys[0], "ALL ON");
    assert_eq!(snapshot.tiles.as_ref().expect("tiles").len(), 16);
    assert_eq!(snapshot.pad_status.as_ref().expect("pad status").len(), 16);

    // In the MUTE view a pad toggles its flag instead of auditioning.
    let commands = audio.commands.len();
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 1,
                pressure: 900,
            },
            &mut audio,
        )
        .expect("mute pad 1");
    assert_eq!(
        audio.commands.len(),
        commands,
        "MUTE view does not play a pad"
    );
    assert_eq!(session.state().project.groups[0].pads[1].mute, Some(true));
    assert!(session.state().dirty);
    assert!(session.snapshot().pad_status.as_ref().unwrap()[1].selected);
    session
        .handle_event(ControlEvent::PadOff { slot: 1, peak: 900 }, &mut audio)
        .expect("mute pad release");
    assert_eq!(audio.commands.len(), commands);

    // GROUP B toggles group B's mute instead of changing the selected group.
    session
        .handle_event(button("GROUP B"), &mut audio)
        .expect("mute group b");
    assert_eq!(session.state().group, 0);
    assert_eq!(session.state().project.groups[1].mute, Some(true));

    let mut muted = FakeOutput::default();
    session
        .service(&mut audio, &mut muted, 20)
        .expect("mute display/leds");
    assert_eq!(muted.button("MUTE"), 85);
    assert_eq!(muted.button("SOLO"), 8);
    // Current group pads: present but muted pad 1 is dim, audible pad 0 is full.
    assert_eq!(muted.pad_rgb(0), [100, 25, 0]);
    assert_eq!(muted.pad_rgb(1), [13, 3, 0]);
    // Muted group B is dark.
    assert_eq!(muted.group_rgb('B'), [0, 0, 0]);

    session
        .handle_event(release("MUTE"), &mut audio)
        .expect("leave mute mode");
    assert_eq!(session.state().page, Page::Pad);

    // The muted pad is silent on the PAD page, while unmuting restores the hit.
    let before = audio.commands.len();
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 1,
                pressure: 900,
            },
            &mut audio,
        )
        .expect("muted pad on pad page");
    assert_eq!(
        audio.commands.len(),
        before,
        "a muted pad does not trigger a voice"
    );
    session
        .handle_event(ControlEvent::PadOff { slot: 1, peak: 900 }, &mut audio)
        .expect("muted pad release");

    session
        .handle_event(button("MUTE"), &mut audio)
        .expect("mute mode again");
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 1,
                pressure: 900,
            },
            &mut audio,
        )
        .expect("unmute pad 1");
    assert_eq!(session.state().project.groups[0].pads[1].mute, Some(false));
    session
        .handle_event(ControlEvent::PadOff { slot: 1, peak: 900 }, &mut audio)
        .expect("unmute release");
    session
        .handle_event(release("MUTE"), &mut audio)
        .expect("leave mute mode");
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 1,
                pressure: 900,
            },
            &mut audio,
        )
        .expect("unmuted pad on pad page");
    assert_eq!(
        audio.commands.last(),
        Some(&AudioCommand::NoteOn {
            slot: 1,
            velocity: 900
        })
    );
    session
        .handle_event(ControlEvent::PadOff { slot: 1, peak: 900 }, &mut audio)
        .expect("unmuted release");
}

#[test]
fn solo_view_toggles_pads_and_suppresses_non_solo_triggering() {
    let (mut project, path) = fixture_project();
    let sample = serde_json::Value::String("samples/pad1-440.wav".to_owned());
    project.groups[0].pads[1].sample = Some(sample);
    let mut session = session_with(project, path);
    let mut audio = FakeAudio::default();

    session
        .handle_event(button("SOLO"), &mut audio)
        .expect("solo mode");
    assert_eq!(session.state().page, Page::Solo);
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 800,
            },
            &mut audio,
        )
        .expect("solo pad 0");
    assert_eq!(session.state().project.groups[0].pads[0].solo, Some(true));
    let snapshot = session.snapshot();
    let status = snapshot.pad_status.as_ref().unwrap();
    assert!(status[0].selected);
    assert!(status[0].audible);
    assert!(!status[1].audible);
    session
        .handle_event(ControlEvent::PadOff { slot: 0, peak: 800 }, &mut audio)
        .expect("solo pad release");

    // Group solo via GROUP A while SOLO is visible.
    session
        .handle_event(button("GROUP A"), &mut audio)
        .expect("solo group a");
    assert_eq!(session.state().project.groups[0].solo, Some(true));

    let mut soloed = FakeOutput::default();
    session
        .service(&mut audio, &mut soloed, 20)
        .expect("solo display");
    assert_eq!(soloed.button("SOLO"), 85);
    assert_eq!(soloed.pad_rgb(0), [100, 25, 0]);
    assert_eq!(soloed.pad_rgb(1), [13, 3, 0]);

    session
        .handle_event(release("SOLO"), &mut audio)
        .expect("leave solo");
    assert_eq!(session.state().page, Page::Pad);

    // Only the soloed pad triggers on the PAD page.
    let before = audio.commands.len();
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 1,
                pressure: 800,
            },
            &mut audio,
        )
        .expect("non-solo pad");
    assert_eq!(audio.commands.len(), before);
    session
        .handle_event(ControlEvent::PadOff { slot: 1, peak: 800 }, &mut audio)
        .expect("non-solo pad off");
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 800,
            },
            &mut audio,
        )
        .expect("soloed pad");
    assert_eq!(
        audio.commands.last(),
        Some(&AudioCommand::NoteOn {
            slot: 0,
            velocity: 800
        })
    );
    session
        .handle_event(ControlEvent::PadOff { slot: 0, peak: 800 }, &mut audio)
        .expect("soloed pad off");
}

#[test]
fn scene_selection_recompiles_and_swaps_the_plan_without_stopping_transport() {
    let (mut project, path) = fixture_project();
    project.scenes[0][0] = Some(0);
    project.scenes[1][0] = Some(1);
    project.groups[0].patterns[0][0][0] = true;
    project.groups[0].patterns[1][0][4] = true;
    let expected = machinista_seq::compile(&project, TransportMode::Scenes, 1).expect("scene 1");
    let mut session = session_with(project, path);
    let mut audio = FakeAudio {
        status: SeqStatus {
            tick: 120.0,
            playing: true,
            count_in: false,
            ..SeqStatus::default()
        },
        ..FakeAudio::default()
    };
    let mut output = FakeOutput::default();
    session
        .service(&mut audio, &mut output, 0)
        .expect("initial");

    session
        .handle_event(button("SCENE"), &mut audio)
        .expect("scene mode");
    assert_eq!(session.state().page, Page::Scene);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.headings, ("SCENE".to_owned(), "SCENE".to_owned()));
    assert_eq!(snapshot.keys[0], "ALL");
    assert_eq!(snapshot.tiles.as_ref().expect("tiles").len(), 16);
    assert!(snapshot.tiles.as_ref().unwrap()[0].selected);

    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 1,
                pressure: 700,
            },
            &mut audio,
        )
        .expect("select scene 1");
    assert_eq!(session.state().scene, 1);
    assert_eq!(session.state().pattern, 1);
    assert!(
        session.state().playing,
        "scene change keeps the transport running"
    );
    assert!(
        !audio.commands.iter().any(|command| matches!(
            command,
            AudioCommand::Stop | AudioCommand::Panic | AudioCommand::Restart
        )),
        "scene switch must not stop transport: {:?}",
        audio.commands
    );
    assert_eq!(
        audio.plans.len(),
        1,
        "new plan swapped through the plan ring"
    );
    assert_eq!(audio.plans[0].lanes, expected.lanes);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.scene, 1);
    assert!(snapshot.tiles.as_ref().unwrap()[1].selected);
    assert_eq!(
        snapshot.fields[0]
            .as_ref()
            .map(|field| field.label.as_str()),
        Some("SCENE")
    );
    assert_eq!(snapshot.fields[0].as_ref().unwrap().value, "1.0 BAR");
    session
        .handle_event(ControlEvent::PadOff { slot: 1, peak: 700 }, &mut audio)
        .expect("scene pad off");

    let mut scene_output = FakeOutput::default();
    session
        .service(&mut audio, &mut scene_output, 20)
        .expect("scene leds");
    assert_eq!(scene_output.button("SCENE"), 85);
    assert_eq!(scene_output.pad_rgb(0), [25, 6, 0]);
    assert_eq!(scene_output.pad_rgb(1), [100, 25, 0]);

    session
        .handle_event(release("SCENE"), &mut audio)
        .expect("leave scene mode");
    assert_eq!(session.state().page, Page::Pad);
    assert_eq!(session.state().scene, 1);
}

#[test]
fn transport_tempo_editing_and_leds_follow_the_engine_state() {
    let mut session = session();
    let mut audio = FakeAudio::default();
    let mut output = FakeOutput::default();

    session
        .handle_event(button("PLAY"), &mut audio)
        .expect("play");
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Play));
    assert!(session.state().playing);
    audio.status = SeqStatus {
        tick: 0.0,
        playing: true,
        count_in: false,
        ..SeqStatus::default()
    };
    session
        .service(&mut audio, &mut output, 0)
        .expect("playing leds");
    assert_eq!(output.transport("PLAY"), 85);

    session
        .handle_event(release("PLAY"), &mut audio)
        .expect("play up");
    session
        .handle_event(button("PLAY"), &mut audio)
        .expect("stop");
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Stop));
    assert!(!session.state().playing);
    audio.status.playing = false;
    let mut stopped = FakeOutput::default();
    session
        .service(&mut audio, &mut stopped, 20)
        .expect("stopped leds");
    assert_eq!(stopped.transport("PLAY"), 8);

    session
        .handle_event(release("PLAY"), &mut audio)
        .expect("play up 2");
    session
        .handle_event(button("RESTART"), &mut audio)
        .expect("restart");
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Restart));
    assert!(session.state().playing);
    assert_eq!(session.state().tick, 0.0);
    session
        .handle_event(release("RESTART"), &mut audio)
        .expect("restart up");
    session
        .handle_named_button("STOP", true, &mut audio)
        .expect("stop button");
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Stop));
    assert!(!session.state().playing);
    session
        .handle_named_button("STOP", false, &mut audio)
        .expect("stop release");

    // TEMPO opens the tempo page and the master encoder edits in 1.00 / 0.01 BPM steps.
    session
        .handle_event(button("TEMPO"), &mut audio)
        .expect("tempo key");
    assert_eq!(session.state().page, Page::Tempo);
    assert_eq!(session.state().master_mode.as_deref(), Some("TEMPO"));
    let snapshot = session.snapshot();
    assert_eq!(snapshot.tempo, 128.0);
    assert_eq!(
        snapshot.fields[0]
            .as_ref()
            .map(|field| field.value.as_str()),
        Some("128.00")
    );
    assert_eq!(
        snapshot
            .utility
            .as_ref()
            .map(|utility| utility.header.as_str()),
        Some("TEMPO  A:01")
    );

    session
        .handle_event(encoder(0, 2), &mut audio)
        .expect("tempo up");
    assert_eq!(session.state().tempo(), 130.0);
    assert_eq!(audio.commands.last(), Some(&AudioCommand::SetTempo(130.0)));
    assert_eq!(audio.plans.last().expect("plan").tempo, 130.0);
    assert_eq!(session.snapshot().tempo, 130.0);

    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(encoder(0, 1), &mut audio)
        .expect("tempo fine up");
    assert_eq!(session.state().tempo(), 130.01);
    assert_eq!(
        session.snapshot().fields[0].as_ref().unwrap().value,
        "130.01"
    );
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");

    // Out-of-range encoder deltas clamp safely.
    session
        .handle_event(encoder(0, i16::MAX), &mut audio)
        .expect("tempo clamp high");
    assert_eq!(session.state().tempo(), 240.0);
    session
        .handle_event(encoder(0, i16::MIN), &mut audio)
        .expect("tempo clamp low");
    assert_eq!(session.state().tempo(), 40.0);
    assert!((40.0..=240.0).contains(&session.state().tempo()));

    // The first encoder also edits tempo while the page is open.
    session
        .handle_event(encoder(1, 1), &mut audio)
        .expect("encoder one tempo");
    assert_eq!(session.state().tempo(), 41.0);

    session
        .handle_event(button("TEMPO"), &mut audio)
        .expect("tempo off");
    assert_eq!(session.state().page, Page::Pad);
    assert!(session.state().master_mode.is_none());
    session
        .handle_event(release("TEMPO"), &mut audio)
        .expect("tempo up");
}

#[test]
fn metronome_count_in_and_record_settings_update_project_plan_and_leds() {
    let mut session = session();
    let mut audio = FakeAudio::default();

    // SHIFT+PLAY toggles the metronome in the timing settings and live plan.
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("PLAY"), &mut audio)
        .expect("metro on");
    assert_eq!(
        session.state().project.timing.as_ref().unwrap().metro,
        Some(true)
    );
    assert!(session.state().metronome());
    assert_eq!(session.state().message, "METRONOME ON");
    assert!(audio.plans.last().expect("plan").metronome);
    assert!(session.snapshot().metronome);
    session
        .handle_event(release("PLAY"), &mut audio)
        .expect("play up");

    // SHIFT+GRID opens RECORD SETTINGS with the original softkeys/fields.
    session
        .handle_event(button("GRID"), &mut audio)
        .expect("record settings");
    assert_eq!(session.state().page, Page::RecordSettings);
    let snapshot = session.snapshot();
    assert_eq!(
        snapshot.headings,
        ("RECORD SETTINGS".to_owned(), "RECORD SETTINGS".to_owned())
    );
    assert_eq!(snapshot.keys[0], "METRO");
    assert_eq!(snapshot.keys[1], "COUNT");
    assert_eq!(snapshot.keys[2], "BACK");
    assert_eq!(snapshot.fields[0].as_ref().unwrap().label, "metro level");
    assert_eq!(snapshot.fields[3].as_ref().unwrap().label, "count bars");
    assert_eq!(
        snapshot.fields[4].as_ref().unwrap().label,
        "record quantize"
    );
    assert_eq!(snapshot.fields[4].as_ref().unwrap().value, "ON");
    session
        .handle_event(release("GRID"), &mut audio)
        .expect("grid up");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");

    // E1 edits metronome level (clamped 0..100).
    session
        .handle_event(encoder(1, 5), &mut audio)
        .expect("metro level");
    assert_eq!(session.state().metronome_level(), 40);
    assert_eq!(audio.plans.last().expect("plan").metronome_level, 40);
    session
        .handle_event(encoder(1, i16::MAX), &mut audio)
        .expect("clamp high");
    assert_eq!(session.state().metronome_level(), 100);
    session
        .handle_event(encoder(1, i16::MIN), &mut audio)
        .expect("clamp low");
    assert_eq!(session.state().metronome_level(), 0);
    assert_eq!(session.snapshot().fields[0].as_ref().unwrap().value, "0");

    // E4 cycles count-in bars 1 -> 2 -> 4 and clamps.
    session
        .handle_event(encoder(4, 1), &mut audio)
        .expect("bars 2");
    assert_eq!(session.state().count_bars(), 2);
    assert_eq!(audio.plans.last().expect("plan").count_bars, 2);
    session
        .handle_event(encoder(4, 5), &mut audio)
        .expect("bars clamp");
    assert_eq!(session.state().count_bars(), 4);
    session
        .handle_event(encoder(4, -1), &mut audio)
        .expect("bars back");
    assert_eq!(session.state().count_bars(), 2);
    assert_eq!(session.snapshot().fields[3].as_ref().unwrap().value, "2");

    // E5 toggles record quantize.
    session
        .handle_event(encoder(5, -1), &mut audio)
        .expect("quant off");
    assert!(!session.state().record_quantize());
    assert_eq!(session.snapshot().fields[4].as_ref().unwrap().value, "OFF");
    session
        .handle_event(encoder(5, 1), &mut audio)
        .expect("quant on");
    assert!(session.state().record_quantize());
    assert_eq!(session.snapshot().fields[4].as_ref().unwrap().value, "ON");

    // DISPLAY 1 is the METRO softkey on this page.
    session
        .handle_event(button("DISPLAY 1"), &mut audio)
        .expect("softkey metro");
    assert!(!session.state().metronome());
    assert_eq!(session.state().message, "METRONOME OFF");
    assert!(!audio.plans.last().expect("plan").metronome);
    session
        .handle_event(release("DISPLAY 1"), &mut audio)
        .expect("softkey up");

    // SHIFT+REC starts count-in: panic + PlayWithCountIn; state shows COUNT IN and REC blinks.
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("REC"), &mut audio)
        .expect("count in");
    session
        .handle_event(release("REC"), &mut audio)
        .expect("rec up");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    assert_eq!(audio.commands.last(), Some(&AudioCommand::PlayWithCountIn));
    assert!(audio.commands.contains(&AudioCommand::Panic));
    assert!(session.state().count_in);
    assert!(session.state().count_in_recording);
    assert!(!session.state().recording);
    assert_eq!(session.state().message, "COUNT IN");
    session
        .handle_event(release("REC"), &mut audio)
        .expect("rec up");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");

    audio.status = SeqStatus {
        tick: -768.0,
        playing: false,
        count_in: true,
        ..SeqStatus::default()
    };
    let mut count_in = FakeOutput::default();
    session
        .service(&mut audio, &mut count_in, 0)
        .expect("count-in service");
    let snapshot = session.snapshot();
    assert!(snapshot.count_in);
    assert_eq!(snapshot.transport, "COUNT IN");
    assert_eq!(snapshot.detail, "COUNT IN 1:1:1");
    assert_eq!(count_in.transport("REC"), 85);
    assert_eq!(count_in.transport("PLAY"), 8);

    let mut blink = FakeOutput::default();
    session
        .service(&mut audio, &mut blink, 250)
        .expect("blink service");
    assert_eq!(blink.transport("REC"), 0, "REC blinks during count-in");
    assert_eq!(blink.transport("PLAY"), 8);

    // Count-in completes: engine starts playing and the recording is live.
    audio.status = SeqStatus {
        tick: 0.0,
        playing: true,
        count_in: false,
        ..SeqStatus::default()
    };
    let mut recording = FakeOutput::default();
    session
        .service(&mut audio, &mut recording, 500)
        .expect("record service");
    let snapshot = session.snapshot();
    assert!(!snapshot.count_in);
    assert!(snapshot.recording);
    assert!(snapshot.playing);
    assert_eq!(snapshot.detail, "REC 1:1:1");
    assert_eq!(recording.transport("REC"), 85);
    assert_eq!(recording.transport("PLAY"), 85);

    // PLAY cancels a running count-in instead of starting transport.
    audio.status = SeqStatus {
        tick: 0.0,
        playing: false,
        count_in: false,
        ..SeqStatus::default()
    };
    session
        .service(&mut audio, &mut FakeOutput::default(), 520)
        .expect("stopped");
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("REC"), &mut audio)
        .expect("count in 2");
    assert!(session.state().count_in);
    session
        .handle_event(release("REC"), &mut audio)
        .expect("rec up");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    let before_cancel = audio.commands.len();
    session
        .handle_event(button("PLAY"), &mut audio)
        .expect("cancel count in");
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Stop));
    assert_eq!(audio.commands.len(), before_cancel + 1);
    assert!(!session.state().count_in);
    assert!(!session.state().playing);
    assert!(!session.state().recording);
    assert_eq!(session.state().message, "COUNT CANCELLED");
    session
        .handle_event(release("PLAY"), &mut audio)
        .expect("play up");

    // BACK (DISPLAY 3) returns to the control home.
    session
        .handle_named_button("CONTROL", true, &mut audio)
        .expect("control");
    session
        .handle_named_button("CONTROL", false, &mut audio)
        .expect("control up");
    assert_eq!(session.state().page, Page::Pad);
}

fn copy_bundled_wav(path: &std::path::Path) {
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio/pad1-440.wav");
    std::fs::copy(source, path).expect("copy wav");
}

fn select_browser_entry(session: &mut ControllerSession, name: &str, audio: &mut FakeAudio) {
    let snapshot = session.snapshot();
    let browser = snapshot.browser.as_ref().expect("browser view");
    let target = browser
        .entries
        .iter()
        .position(|entry| entry.label == name)
        .unwrap_or_else(|| panic!("entry {name} in {:?}", browser.entries));
    let current = browser.index;
    session
        .handle_event(encoder(0, (target as i32 - current as i32) as i16), audio)
        .expect("browser select");
}

#[test]
fn browser_navigates_assigns_a_sample_and_swaps_the_sampler_at_both_rates() {
    for rate in [48_000u32, 44_100] {
        let temp = tempfile::tempdir().expect("temp library");
        let root = temp.path();
        let kick = root.join("samples/Drums/Kick.wav");
        copy_bundled_wav(&kick);
        std::fs::create_dir_all(root.join("samples/Drums/Sub")).expect("sub folder");
        let bytes_before = std::fs::read(&kick).expect("source bytes");

        let (mut project, project_path) = core_fixture_project();
        project.groups[0].pads[0].extra.insert(
            "user_note".to_owned(),
            serde_json::Value::String("keep".to_owned()),
        );
        let state = ControllerState::new(project, project_path)
            .with_library(machinista_core::Library::new(root));
        let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
        let mut audio = FakeAudio {
            sample_rate: rate,
            ..FakeAudio::default()
        };

        session
            .handle_event(button("BROWSE"), &mut audio)
            .expect("open browse");
        assert_eq!(session.state().page, Page::Browse);
        let snapshot = session.snapshot();
        let browser = snapshot.browser.as_ref().expect("browser view");
        assert_eq!(browser.title, "SD CARD");
        assert_eq!(browser.sample_target, "A:01");
        assert_eq!(snapshot.keys[0], "BACK");
        assert_eq!(snapshot.keys[3], "PREHEAR");
        assert_eq!(snapshot.keys[7], "LOAD");
        assert_eq!(
            snapshot.headings,
            ("FOLDERS".to_owned(), "FILES".to_owned())
        );
        assert_eq!(browser.entries.len(), 1);
        assert!(browser.entries[0].folder);
        assert_eq!(browser.entries[0].label, "Drums");

        session
            .handle_event(button("ENTER"), &mut audio)
            .expect("enter Drums");
        let snapshot = session.snapshot();
        let browser = snapshot.browser.as_ref().unwrap();
        assert_eq!(browser.title, "Drums");
        assert_eq!(browser.entries.len(), 2);
        assert_eq!(browser.entries[0].label, "Sub");
        assert!(!browser.entries[1].folder);
        assert_eq!(browser.entries[1].label, "Kick.wav");

        // Master encoder scrolling clamps at both ends.
        session
            .handle_event(encoder(0, 99), &mut audio)
            .expect("scroll high");
        assert_eq!(session.state().browser_index, 1);
        session
            .handle_event(encoder(0, -99), &mut audio)
            .expect("scroll low");
        assert_eq!(session.state().browser_index, 0);
        select_browser_entry(&mut session, "Kick.wav", &mut audio);
        assert_eq!(session.state().browser_index, 1);

        session
            .handle_event(button("DISPLAY 4"), &mut audio)
            .expect("prehear");
        assert!(session.state().browser_prehear);
        assert_eq!(session.snapshot().active_left, vec![3]);
        session
            .handle_event(release("DISPLAY 4"), &mut audio)
            .expect("prehear up");

        let expected = machinista_audio::load_wav(&kick)
            .expect("decode")
            .resample_to(rate)
            .expect("resample");
        session
            .handle_event(button("ENTER"), &mut audio)
            .expect("load sample");
        assert_eq!(session.state().message, "SAMPLE ASSIGNED");
        let stored = std::fs::canonicalize(&kick).unwrap();
        let pad = &session.state().project.groups[0].pads[0];
        assert_eq!(
            pad.sample.as_ref().and_then(serde_json::Value::as_str),
            Some(stored.to_string_lossy().as_ref())
        );
        assert_eq!(pad.start_frame(), 0);
        assert_eq!(pad.end_frame(), expected.frames() as u64);
        assert_eq!(pad.source_kind(), "SAMPLE");
        assert_eq!(pad.note, Some(Number::from(36)));
        assert_eq!(
            pad.extra
                .get("user_note")
                .and_then(serde_json::Value::as_str),
            Some("keep")
        );
        let zones = pad.zones.as_ref().expect("zones");
        assert_eq!(zones.len(), 1);
        assert_eq!(zones[0].sample, stored.to_string_lossy());
        assert_eq!(zones[0].start_frame(), 0);
        assert_eq!(zones[0].end_frame(), expected.frames() as i64);
        assert!(!zones[0].looping());
        assert_eq!(zones[0].root_note(), 36);
        assert!(session.state().dirty);

        // The sampler was rebuilt and swapped; the pad plays the assigned buffer.
        let sampler = audio.samplers.last().expect("sampler swap").clone();
        let loaded = sampler.pad(0).expect("pad 0");
        assert_eq!(loaded.zones.len(), 1);
        assert_eq!(loaded.zones[0].sample.sample_rate(), rate);
        assert_eq!(loaded.zones[0].sample.frames(), expected.frames());
        let stats = Arc::new(StreamStats::default());
        let mut renderer =
            machinista_audio::Renderer::new_with_sampler(rate, 2, 0.0, Some(sampler), stats);
        renderer.handle(AudioCommand::NoteOn {
            slot: 0,
            velocity: 4_095,
        });
        let mut block = vec![0.0f32; 512 * 2];
        renderer.render(&mut block);
        assert!(
            block.iter().any(|sample| sample.abs() > 0.001),
            "assigned pad renders audio at {rate} Hz"
        );

        // The source WAV is untouched.
        assert_eq!(std::fs::read(&kick).expect("bytes after"), bytes_before);

        // Back goes up one folder and then out of BROWSE back to the origin page.
        session
            .handle_event(button("DISPLAY 1"), &mut audio)
            .expect("up one folder");
        assert_eq!(
            session.snapshot().browser.as_ref().unwrap().title,
            "SD CARD"
        );
        assert_eq!(session.state().browser_index, 0);
        session
            .handle_event(button("DISPLAY 1"), &mut audio)
            .expect("leave browse");
        assert_eq!(session.state().page, Page::Pad);
    }
}

#[test]
fn browser_rejects_traversal_symlinks_bad_and_missing_samples_non_fatally() {
    let temp = tempfile::tempdir().expect("temp library");
    let root = temp.path();
    copy_bundled_wav(&root.join("samples/Ok.wav"));
    copy_bundled_wav(&root.join("samples/Missing.wav"));
    copy_bundled_wav(&root.join("samples/.hidden.wav"));
    std::fs::write(root.join("samples/Bad.wav"), b"not a wav").expect("bad wav");
    std::fs::create_dir_all(root.join("samples/Empty")).expect("empty");
    let outside = root.join("outside");
    std::fs::create_dir_all(&outside).expect("outside");
    copy_bundled_wav(&outside.join("Secret.wav"));
    std::os::unix::fs::symlink(outside.join("Secret.wav"), root.join("samples/Evil.wav"))
        .expect("symlink file");
    std::os::unix::fs::symlink(&outside, root.join("samples/Link")).expect("symlink dir");

    let (mut project, _) = core_fixture_project();
    project.groups[0].pads[1].sample = Some(serde_json::Value::String(
        "samples/missing-other.wav".to_owned(),
    ));
    let project_path = root.join("project.json");
    let state = ControllerState::new(project, project_path)
        .with_library(machinista_core::Library::new(root));
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();

    session
        .handle_event(button("BROWSE"), &mut audio)
        .expect("open browse");
    let snapshot = session.snapshot();
    let labels: Vec<String> = snapshot
        .browser
        .as_ref()
        .unwrap()
        .entries
        .iter()
        .map(|entry| entry.label.clone())
        .collect();
    assert_eq!(labels, vec!["Empty", "Bad.wav", "Missing.wav", "Ok.wav"]);
    assert!(!labels.iter().any(|label| label.starts_with('.')));
    assert!(!labels.contains(&"Evil.wav".to_owned()));
    assert!(!labels.contains(&"Link".to_owned()));
    assert!(
        session
            .state()
            .library
            .sample_file("../outside/Secret.wav")
            .is_err()
    );

    // Invalid WAV: warning, no mutation, no sampler swap.
    select_browser_entry(&mut session, "Bad.wav", &mut audio);
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("bad wav");
    assert_eq!(session.state().message, "SAMPLE UNREADABLE");
    assert!(
        session.state().project.groups[0].pads[0]
            .sample_path()
            .is_none()
    );
    assert!(audio.samplers.is_empty());

    // A file removed after listing reports a warning and leaves the pad silent.
    let missing = root.join("samples/Missing.wav");
    select_browser_entry(&mut session, "Missing.wav", &mut audio);
    std::fs::remove_file(&missing).expect("remove");
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("missing file");
    assert_eq!(session.state().message, "SAMPLE UNAVAILABLE");
    assert!(
        session.state().project.groups[0].pads[0]
            .sample_path()
            .is_none()
    );
    assert!(audio.samplers.is_empty());

    // Traversal in the browser directory is refused by the library safe-path check.
    session.state_mut().browser_dir = "../outside".to_owned();
    session.state_mut().refresh_browser();
    assert_eq!(session.state().browser_error, "FOLDER UNAVAILABLE");
    assert_eq!(session.state().message, "FOLDER UNAVAILABLE");
    assert!(session.state().browser_entries.is_empty());

    // Empty folder renders its empty state and reports EMPTY FOLDER on ENTER.
    session.state_mut().browser_dir.clear();
    session.state_mut().refresh_browser();
    select_browser_entry(&mut session, "Empty", &mut audio);
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("enter empty");
    let snapshot = session.snapshot();
    let browser = snapshot.browser.as_ref().unwrap();
    assert_eq!(browser.title, "Empty");
    assert!(browser.entries.is_empty());
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("load empty");
    assert_eq!(session.state().message, "EMPTY FOLDER");

    // A valid assignment still succeeds; the other pad's missing sample only warns.
    session
        .handle_event(button("DISPLAY 1"), &mut audio)
        .expect("up from Empty");
    assert_eq!(session.state().browser_dir, "");
    select_browser_entry(&mut session, "Ok.wav", &mut audio);
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("load ok");
    assert_eq!(session.state().message, "SAMPLE ASSIGNED / WARNINGS");
    assert!(!session.state().warnings.is_empty());
    assert!(session.state().project.groups[0].pads[0].sample.is_some());
    assert_eq!(audio.samplers.len(), 1);
    assert_eq!(
        audio.samplers[0].pad(0).expect("pad 0").zones.len(),
        1,
        "valid pad loads despite the other pad's warning"
    );
}

#[test]
fn pad_settings_edit_gain_pan_note_channel_and_trim_with_display_feedback() {
    let temp = tempfile::tempdir().expect("temp library");
    let root = temp.path();
    let kick = root.join("samples/Drums/Kick.wav");
    copy_bundled_wav(&kick);
    let (project, project_path) = core_fixture_project();
    let state = ControllerState::new(project, project_path)
        .with_library(machinista_core::Library::new(root));
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();

    // Assign a sample through the browser first so gain/trim apply to a loaded pad.
    session
        .handle_event(button("BROWSE"), &mut audio)
        .expect("browse");
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("enter Drums");
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("load Kick.wav");
    assert_eq!(session.state().message, "SAMPLE ASSIGNED");
    session
        .handle_event(button("CONTROL"), &mut audio)
        .expect("control home");
    assert_eq!(session.state().page, Page::Pad);

    session
        .handle_event(button("DISPLAY 3"), &mut audio)
        .expect("sound scope");
    assert_eq!(session.state().control_level, 2);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.title, "SOUND 1");
    assert_eq!(snapshot.headings, ("AUDIO".to_owned(), String::new()));
    assert_eq!(snapshot.page_index, 0);
    assert_eq!(snapshot.page_total, 4);
    assert_eq!(snapshot.active_left, vec![2]);
    assert_eq!(
        snapshot.channel_modules,
        Some(vec![
            "INPUT".to_owned(),
            "OUTPUT".to_owned(),
            "GROOVE".to_owned(),
            "MACRO".to_owned()
        ])
    );
    assert_eq!(
        snapshot.fields[0]
            .as_ref()
            .map(|f| (f.label.as_str(), f.value.as_str())),
        Some(("DEST.", "PARENT"))
    );
    assert_eq!(
        snapshot.fields[2]
            .as_ref()
            .map(|f| (f.label.as_str(), f.value.as_str())),
        Some(("LEVEL", "-1.9 DB"))
    );
    assert_eq!(
        snapshot.fields[3]
            .as_ref()
            .map(|f| (f.label.as_str(), f.value.as_str())),
        Some(("pan", "CENTER"))
    );

    // E3 gain, E4 pan.
    session
        .handle_event(encoder(3, 5), &mut audio)
        .expect("gain");
    assert_eq!(
        session.state().project.groups[0].pads[0].gain_percent(),
        85.0
    );
    assert_eq!(
        session.snapshot().fields[2].as_ref().unwrap().value,
        "-1.4 DB"
    );
    assert!(audio.samplers.last().unwrap().pad(0).unwrap().pad_gain > 0.84);
    session
        .handle_event(encoder(4, 10), &mut audio)
        .expect("pan");
    assert_eq!(
        session.state().project.groups[0].pads[0]
            .routing
            .as_ref()
            .and_then(|routing| routing.pan.as_ref())
            .and_then(Number::as_f64),
        Some(10.0)
    );
    assert_eq!(
        session.snapshot().fields[3].as_ref().unwrap().value,
        "10 % R"
    );
    assert!((audio.samplers.last().unwrap().pad(0).unwrap().pad_pan - 0.1).abs() < 1e-4);
    session
        .handle_event(encoder(3, i16::MAX), &mut audio)
        .expect("gain clamp");
    assert_eq!(
        session.state().project.groups[0].pads[0].gain_percent(),
        100.0
    );
    session
        .handle_event(encoder(4, i16::MIN), &mut audio)
        .expect("pan clamp");
    assert_eq!(
        session.snapshot().fields[3].as_ref().unwrap().value,
        "100 % L"
    );

    // E1 destination cycles safely.
    session
        .handle_event(encoder(1, 1), &mut audio)
        .expect("dest");
    assert_eq!(
        session.state().project.groups[0].pads[0]
            .routing
            .as_ref()
            .and_then(|routing| routing.dest.as_deref()),
        Some("MASTER")
    );
    assert_eq!(
        session.snapshot().fields[0].as_ref().unwrap().value,
        "MASTER"
    );

    // PAGE RIGHT walks to MIDI: E3 note, E4 channel.
    for _ in 0..3 {
        session
            .handle_event(button("PAGE RIGHT"), &mut audio)
            .expect("page right");
    }
    assert_eq!(session.state().channel_page, 3);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.headings, ("MIDI".to_owned(), String::new()));
    assert_eq!(snapshot.fields[0].as_ref().unwrap().value, "NONE");
    assert_eq!(snapshot.fields[1].as_ref().unwrap().value, "OFF");
    assert_eq!(snapshot.fields[2].as_ref().unwrap().value, "C1");
    assert_eq!(snapshot.fields[3].as_ref().unwrap().value, "1");
    session
        .handle_event(encoder(3, 1), &mut audio)
        .expect("note up");
    assert_eq!(
        session.state().project.groups[0].pads[0].midi_note(),
        Some(37)
    );
    assert_eq!(session.snapshot().fields[2].as_ref().unwrap().value, "C#1");
    assert_eq!(audio.samplers.last().unwrap().pad(0).unwrap().note, 37);
    assert!(!audio.plans.is_empty(), "note edit recompiles the plan");
    session
        .handle_event(encoder(4, 1), &mut audio)
        .expect("channel up");
    assert_eq!(session.state().project.groups[0].pads[0].midi_channel(), 2);
    assert_eq!(session.snapshot().fields[3].as_ref().unwrap().value, "2");
    assert_eq!(
        audio.samplers.last().unwrap().pad(0).unwrap().midi_channel,
        2
    );
    session
        .handle_event(encoder(3, i16::MAX), &mut audio)
        .expect("note clamp");
    session
        .handle_event(encoder(4, i16::MAX), &mut audio)
        .expect("channel clamp");
    assert_eq!(
        session.state().project.groups[0].pads[0].midi_note(),
        Some(127)
    );
    assert_eq!(session.state().project.groups[0].pads[0].midi_channel(), 16);

    // NEXT pages: TRIM with E1 start and E2 end.
    session
        .handle_event(button("PAGE RIGHT"), &mut audio)
        .expect("trim page");
    assert_eq!(session.state().channel_page, 4);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.headings, ("TRIM".to_owned(), String::new()));
    assert_eq!(snapshot.page_total, 5);
    assert_eq!(snapshot.fields[0].as_ref().unwrap().label, "START");
    assert_eq!(snapshot.fields[0].as_ref().unwrap().value, "0");
    assert_eq!(snapshot.fields[1].as_ref().unwrap().label, "END");
    assert_eq!(snapshot.fields[1].as_ref().unwrap().value, "48000");
    session
        .handle_event(encoder(1, 1), &mut audio)
        .expect("trim start");
    assert_eq!(session.state().project.groups[0].pads[0].start_frame(), 100);
    assert_eq!(session.snapshot().fields[0].as_ref().unwrap().value, "100");
    session
        .handle_event(encoder(2, -1), &mut audio)
        .expect("trim end");
    assert_eq!(session.state().project.groups[0].pads[0].end_frame(), 47900);
    assert_eq!(
        session.snapshot().fields[1].as_ref().unwrap().value,
        "47900"
    );
    let sampler = audio.samplers.last().unwrap();
    let zone = &sampler.pad(0).unwrap().zones[0];
    assert_eq!(zone.start, 100.0);
    assert_eq!(zone.end, 47900.0);
}

fn preset_pad_json(sample: &str, marker: &str) -> serde_json::Value {
    serde_json::json!({
        "sample": sample,
        "start": 0,
        "end": 48000,
        "gain": 90,
        "mute": false,
        "solo": false,
        "name": "Preset Sound",
        "source": "SAMPLE",
        "note": 36,
        "channel": 1,
        "zones": [{
            "sample": sample,
            "start": 0,
            "end": 48000,
            "loop": false,
            "loop_start": 0,
            "loop_end": 48000,
            "xfade": 0,
            "tune": 0,
            "gain": 100,
            "pan": 0,
            "root": 36,
            "attack": 0,
            "decay": 0,
            "key_lo": 0,
            "key_hi": 127,
            "vel_lo": 1,
            "vel_hi": 127
        }],
        "preset_pad_marker": marker
    })
}

fn write_sound_preset(
    root: &std::path::Path,
    name: &str,
    sample: &str,
    sample_source: Option<&std::path::Path>,
) {
    let dir = root.join("presets/Sounds").join(name);
    std::fs::create_dir_all(&dir).expect("sound preset dir");
    if let Some(source) = sample_source {
        std::fs::copy(source, dir.join(sample)).expect("preset sample");
    }
    let (project, _) = core_fixture_project();
    let mut project = serde_json::to_value(&project).expect("project json");
    project["groups"][0]["pads"][0] = preset_pad_json(sample, "from-preset");
    let wrapper = serde_json::json!({
        "format": "Machinista-preset",
        "version": 1,
        "kind": "SOUND",
        "name": name,
        "project": project,
        "preset_marker": "keep-preset"
    });
    std::fs::write(
        dir.join("Preset.json"),
        serde_json::to_string_pretty(&wrapper).expect("preset json"),
    )
    .expect("write preset");
}

fn write_group_preset(root: &std::path::Path, name: &str, sample: &str) {
    let dir = root.join("presets/Groups").join(name);
    std::fs::create_dir_all(&dir).expect("group preset dir");
    let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio/pad1-440.wav");
    std::fs::copy(bundled, dir.join(sample)).expect("preset sample");
    let (project, _) = core_fixture_project();
    let mut project = serde_json::to_value(&project).expect("project json");
    project["groups"][0]["pads"][0] = preset_pad_json(sample, "group-pad-preset");
    project["groups"][0]["preset_group_marker"] = serde_json::json!("group-preset");
    let wrapper = serde_json::json!({
        "format": "Machinista-preset",
        "version": 1,
        "kind": "GROUP",
        "name": name,
        "project": project
    });
    std::fs::write(
        dir.join("Preset.json"),
        serde_json::to_string_pretty(&wrapper).expect("preset json"),
    )
    .expect("write preset");
}

fn select_preset(session: &mut ControllerSession, name: &str, audio: &mut FakeAudio) {
    let target = session
        .state()
        .preset_entries
        .iter()
        .position(|entry| entry.name == name)
        .unwrap_or_else(|| panic!("preset {name}"));
    let current = session.state().preset_index;
    session
        .handle_event(encoder(0, (target as i32 - current as i32) as i16), audio)
        .expect("select preset");
    assert_eq!(session.state().preset_index, target);
}

#[test]
fn preset_list_navigation_confirm_sound_apply_and_cancel() {
    let temp = tempfile::tempdir().expect("temp library");
    let root = temp.path();
    let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio/pad1-440.wav");
    write_sound_preset(root, "Warm Pad", "kick.wav", Some(&bundled));
    write_sound_preset(root, "Deep Bass", "bass.wav", Some(&bundled));
    write_group_preset(root, "808 Kit", "kit.wav");
    let invalid_dir = root.join("presets/Sounds/Invalid");
    std::fs::create_dir_all(&invalid_dir).expect("invalid dir");
    std::fs::write(invalid_dir.join("Preset.json"), b"not json").expect("invalid preset");

    let (project, project_path) = core_fixture_project();
    let mut value = serde_json::to_value(&project).expect("project json");
    value["project_marker"] = serde_json::json!("keep-top");
    value["groups"][0]["pads"][3]["pad_marker"] = serde_json::json!("keep-pad");
    let project = ProjectDocument::from_json(&value.to_string(), "test project").expect("valid");
    let state = ControllerState::new(project, project_path)
        .with_library(machinista_core::Library::new(root));
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    session.state_mut().pad = 3;
    let mut audio = FakeAudio::default();

    // SHIFT+BROWSE reaches PRESET LOAD for SOUND; the list is sorted and selectable.
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("BROWSE"), &mut audio)
        .expect("preset load");
    session
        .handle_event(release("BROWSE"), &mut audio)
        .expect("browse up");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    assert_eq!(session.state().page, Page::PresetLoad);
    let snapshot = session.snapshot();
    assert_eq!(
        snapshot.headings,
        ("PRESET LOAD".to_owned(), "PRESET LOAD".to_owned())
    );
    assert_eq!(snapshot.keys[0], "BACK");
    assert_eq!(snapshot.keys[1], "LOAD");
    assert_eq!(snapshot.keys[2], "BACK");
    let utility = snapshot.utility.as_ref().expect("preset utility");
    assert_eq!(utility.header, "LOAD SOUND");
    assert_eq!(utility.footer, "ENTER LOAD");
    assert_eq!(utility.body, vec![">Deep Bass", "Invalid", "Warm Pad"]);
    assert_eq!(snapshot.fields[0].as_ref().unwrap().value, "1");

    // PAGE RIGHT switches to GROUP presets and back.
    session
        .handle_event(button("PAGE RIGHT"), &mut audio)
        .expect("groups");
    assert_eq!(
        session.state().preset_kind,
        machinista_core::PresetKind::Group
    );
    let snapshot = session.snapshot();
    assert_eq!(snapshot.utility.as_ref().unwrap().header, "LOAD GROUP");
    assert_eq!(snapshot.utility.as_ref().unwrap().body, vec![">808 Kit"]);
    session
        .handle_event(button("PAGE LEFT"), &mut audio)
        .expect("sounds");
    assert_eq!(
        session.state().preset_kind,
        machinista_core::PresetKind::Sound
    );

    // Select Warm Pad with the master encoder, then check cancel leaves state unchanged.
    select_preset(&mut session, "Warm Pad", &mut audio);
    let before = serde_json::to_value(&session.state().project).expect("before json");
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("confirm");
    assert_eq!(session.state().page, Page::Confirm);
    let snapshot = session.snapshot();
    assert_eq!(
        snapshot.headings,
        ("CONFIRM".to_owned(), "CONFIRM".to_owned())
    );
    assert_eq!(snapshot.keys[0], "CANCEL");
    assert_eq!(snapshot.keys[1], "YES");
    assert_eq!(snapshot.keys[2], "NO");
    assert_eq!(snapshot.utility.as_ref().unwrap().body[0], "REPLACE SOUND?");
    assert_eq!(snapshot.utility.as_ref().unwrap().body[1], "F2 YES");
    session
        .handle_event(button("DISPLAY 1"), &mut audio)
        .expect("cancel");
    assert_eq!(session.state().page, Page::PresetLoad);
    assert_eq!(
        serde_json::to_value(&session.state().project).unwrap(),
        before
    );

    // Apply Warm Pad to pad 3; unknown project and pad fields survive.
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("confirm again");
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("yes");
    assert_eq!(session.state().page, Page::Pad);
    assert_eq!(session.state().message, "SOUND PRESET LOADED");
    let project = &session.state().project;
    let pad = &project.groups[0].pads[3];
    let resolved_kick =
        std::fs::canonicalize(root.join("presets/Sounds/Warm Pad/kick.wav")).expect("canonical");
    assert_eq!(
        pad.sample_path(),
        Some(resolved_kick.to_string_lossy().as_ref())
    );
    assert_eq!(pad.name.as_deref(), Some("Preset Sound"));
    assert_eq!(pad.gain_percent(), 90.0);
    assert_eq!(
        pad.extra
            .get("preset_pad_marker")
            .and_then(serde_json::Value::as_str),
        Some("from-preset")
    );
    assert_eq!(
        pad.extra
            .get("pad_marker")
            .and_then(serde_json::Value::as_str),
        Some("keep-pad")
    );
    let zones = pad.zones.as_ref().expect("zones");
    assert_eq!(zones[0].sample, resolved_kick.to_string_lossy());
    let value = serde_json::to_value(project).expect("after json");
    assert_eq!(value["project_marker"], serde_json::json!("keep-top"));
    let sampler = audio.samplers.last().expect("sampler swap");
    let loaded = sampler.pad(3).expect("pad 3");
    assert_eq!(loaded.zones.len(), 1);
    assert_eq!(loaded.zones[0].sample.frames(), 48_000);
    assert!(audio.commands.contains(&AudioCommand::Panic));
}

#[test]
fn group_preset_apply_replaces_pads_and_preserves_current_patterns_and_unknowns() {
    let temp = tempfile::tempdir().expect("temp library");
    let root = temp.path();
    write_group_preset(root, "808 Kit", "kit.wav");
    let (project, project_path) = core_fixture_project();
    let mut value = serde_json::to_value(&project).expect("project json");
    value["project_marker"] = serde_json::json!("keep-top");
    value["groups"][2]["current_group_marker"] = serde_json::json!("keep-group");
    value["groups"][2]["patterns"][0][0][4] = serde_json::json!(true);
    value["groups"][2]["pads"][0]["current_pad_marker"] = serde_json::json!("keep-pad");
    let project = ProjectDocument::from_json(&value.to_string(), "test project").expect("valid");
    let state = ControllerState::new(project, project_path)
        .with_library(machinista_core::Library::new(root));
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();

    session
        .handle_event(button("GROUP C"), &mut audio)
        .expect("group c");
    assert_eq!(session.state().group, 2);
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("BROWSE"), &mut audio)
        .expect("preset load");
    session
        .handle_event(release("BROWSE"), &mut audio)
        .expect("browse up");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    session
        .handle_event(button("PAGE RIGHT"), &mut audio)
        .expect("group kind");
    assert_eq!(
        session.state().preset_kind,
        machinista_core::PresetKind::Group
    );
    select_preset(&mut session, "808 Kit", &mut audio);
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("confirm");
    let snapshot = session.snapshot();
    assert_eq!(snapshot.utility.as_ref().unwrap().body[0], "REPLACE GROUP?");
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("yes");
    assert_eq!(session.state().page, Page::Pad);
    assert_eq!(session.state().message, "GROUP PRESET LOADED");
    assert_eq!(session.state().group, 2);

    let project = &session.state().project;
    let group = &project.groups[2];
    let resolved =
        std::fs::canonicalize(root.join("presets/Groups/808 Kit/kit.wav")).expect("canonical");
    assert_eq!(
        group.pads[0].sample_path(),
        Some(resolved.to_string_lossy().as_ref())
    );
    assert_eq!(group.pads[0].name.as_deref(), Some("Preset Sound"));
    assert_eq!(
        group.pads[0]
            .extra
            .get("preset_pad_marker")
            .and_then(serde_json::Value::as_str),
        Some("group-pad-preset")
    );
    assert_eq!(
        group
            .extra
            .get("preset_group_marker")
            .and_then(serde_json::Value::as_str),
        Some("group-preset")
    );
    assert_eq!(
        group
            .extra
            .get("current_group_marker")
            .and_then(serde_json::Value::as_str),
        Some("keep-group")
    );
    // Current group patterns/events survive a Group preset replacement.
    assert!(group.patterns[0][0][4], "current pattern lane preserved");
    let value = serde_json::to_value(project).expect("after json");
    assert_eq!(value["project_marker"], serde_json::json!("keep-top"));
    let slot = 2 * 16;
    let sampler = audio.samplers.last().expect("sampler swap");
    assert_eq!(sampler.pad(slot).expect("group pad").zones.len(), 1);
}

#[test]
fn invalid_preset_does_not_mutate_and_missing_assets_warn_and_skip() {
    let temp = tempfile::tempdir().expect("temp library");
    let root = temp.path();
    let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio/pad1-440.wav");
    write_sound_preset(root, "Missing Asset", "missing.wav", None);
    let invalid_dir = root.join("presets/Sounds/Invalid");
    std::fs::create_dir_all(&invalid_dir).expect("invalid dir");
    std::fs::write(invalid_dir.join("Preset.json"), b"{ broken").expect("invalid preset");
    let (project, project_path) = core_fixture_project();
    let state = ControllerState::new(project.clone(), project_path)
        .with_library(machinista_core::Library::new(root));
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();
    let before = serde_json::to_value(&session.state().project).expect("before");

    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("BROWSE"), &mut audio)
        .expect("preset load");
    session
        .handle_event(release("BROWSE"), &mut audio)
        .expect("browse up");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    select_preset(&mut session, "Invalid", &mut audio);
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("confirm invalid");
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("yes invalid");
    assert_eq!(session.state().page, Page::PresetLoad);
    assert_eq!(session.state().message, "INVALID PRESET");
    assert_eq!(
        serde_json::to_value(&session.state().project).unwrap(),
        before
    );
    assert!(audio.samplers.is_empty());
    assert!(audio.plans.is_empty());
    assert!(!session.state().dirty);

    // Missing sample asset: preset applies with warnings and the pad stays silent.
    select_preset(&mut session, "Missing Asset", &mut audio);
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("confirm missing");
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("yes missing");
    assert_eq!(session.state().page, Page::Pad);
    assert_eq!(session.state().message, "SOUND PRESET LOADED / WARNINGS");
    assert!(!session.state().warnings.is_empty());
    let pad = &session.state().project.groups[0].pads[0];
    assert!(pad.sample_path().is_some());
    let _ = bundled;
    let sampler = audio.samplers.last().expect("sampler reload");
    assert!(sampler.pad(0).expect("pad 0").zones.is_empty());
}

#[test]
fn empty_preset_list_reports_no_presets_and_cancel_returns_to_list() {
    let temp = tempfile::tempdir().expect("temp library");
    let root = temp.path();
    std::fs::create_dir_all(root.join("presets/Sounds")).expect("sounds");
    std::fs::create_dir_all(root.join("presets/Groups")).expect("groups");
    let (project, project_path) = core_fixture_project();
    let state = ControllerState::new(project, project_path)
        .with_library(machinista_core::Library::new(root));
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("BROWSE"), &mut audio)
        .expect("preset load");
    session
        .handle_event(release("BROWSE"), &mut audio)
        .expect("browse up");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    let snapshot = session.snapshot();
    assert_eq!(snapshot.utility.as_ref().unwrap().body, vec!["EMPTY"]);
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("load empty");
    assert_eq!(session.state().message, "NO PRESETS");
    assert_eq!(session.state().page, Page::PresetLoad);
    session
        .handle_event(button("DISPLAY 3"), &mut audio)
        .expect("back");
    assert_eq!(session.state().page, Page::Pad);
}

fn step_fixture_project() -> (ProjectDocument, PathBuf) {
    let (project, _) = core_fixture_project();
    let mut value = serde_json::to_value(&project).expect("project json");
    let bundled = std::fs::canonicalize(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio/pad1-440.wav"),
    )
    .expect("bundled sample");
    value["user_top"] = serde_json::json!("keep-top");
    for lane in value["groups"][0]["patterns"][0]
        .as_array_mut()
        .expect("pattern lanes")
    {
        *lane = serde_json::json!((0..16).map(|_| false).collect::<Vec<bool>>());
    }
    value["groups"][0]["pattern_created"] = serde_json::json!([0]);
    value["groups"][0]["pads"][0]["sample"] =
        serde_json::Value::String(bundled.to_string_lossy().into_owned());
    value["groups"][0]["pads"][0]["start"] = serde_json::json!(0);
    value["groups"][0]["pads"][0]["end"] = serde_json::json!(48000);
    value["groups"][0]["pads"][0]["zones"] = serde_json::Value::Null;
    value["groups"][0]["pads"][0]["pad_marker"] = serde_json::json!("keep-pad");
    let project =
        ProjectDocument::from_json(&value.to_string(), "step fixture").expect("valid project");
    let path = PathBuf::from("step-fixture.json");
    (project, path)
}

#[test]
fn step_editor_toggles_steps_edits_fields_doubles_and_round_trips() {
    let (project, path) = step_fixture_project();
    let state = ControllerState::new(project, path);
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();

    session
        .handle_event(button("STEP"), &mut audio)
        .expect("step");
    assert_eq!(session.state().page, Page::Step);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.page, Page::Step);
    assert_eq!(
        snapshot.headings,
        (
            "PATTERN                        EVENTS".to_owned(),
            String::new()
        )
    );
    assert_eq!(snapshot.keys[2], "DOUBLE");
    assert_eq!(snapshot.keys[3], "FIX VEL");
    assert_eq!(snapshot.keys[4], "FOLLOW");
    assert_eq!(snapshot.active_left, vec![3]);
    assert_eq!(snapshot.active_right, vec![0]);
    assert_eq!(snapshot.step_bank, 0);
    assert_eq!(snapshot.step_cell_count, 16);
    assert_eq!(snapshot.step_play_cell, None);
    assert_eq!(snapshot.steps.as_ref().unwrap().len(), 16);
    assert!(snapshot.steps.as_ref().unwrap().iter().all(|on| !on));
    assert_eq!(snapshot.fields[0].as_ref().unwrap().value, "1 BAR");
    assert_eq!(snapshot.fields[1].as_ref().unwrap().value, "1/16");
    assert_eq!(snapshot.fields[2].as_ref().unwrap().value, "36");
    assert_eq!(snapshot.fields[3].as_ref().unwrap().value, "100");

    // Pad presses toggle cells; no sampler note is fired.
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 1200,
            },
            &mut audio,
        )
        .expect("toggle cell 0");
    assert!(audio.commands.is_empty());
    assert!(session.state().project.groups[0].patterns[0][0][0]);
    let event = session.state().project.groups[0]
        .events
        .as_ref()
        .and_then(|events| events.get("0:0:0"))
        .expect("event 0");
    assert_eq!(event.velocity, 100);
    assert_eq!(event.probability, 100);
    assert_eq!(event.length, Some(24));
    assert_eq!(event.note, None);
    assert_eq!(audio.plans.len(), 1);
    let first_event = audio.plans[0]
        .lanes
        .iter()
        .flat_map(|lane| lane.events.iter())
        .next()
        .expect("compiled event");
    assert_eq!(first_event.tick, 0);
    assert_eq!(first_event.hits[0].slot, 0);
    assert_eq!(first_event.hits[0].velocity, 100);
    assert!(session.snapshot().steps.as_ref().unwrap()[0]);
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 0,
                peak: 1200,
            },
            &mut audio,
        )
        .expect("release cell 0");

    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 4,
                pressure: 1200,
            },
            &mut audio,
        )
        .expect("toggle cell 4");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 4,
                peak: 1200,
            },
            &mut audio,
        )
        .expect("release cell 4");
    assert_eq!(audio.plans.len(), 2);
    let ticks: Vec<f64> = audio
        .plans
        .last()
        .unwrap()
        .lanes
        .iter()
        .flat_map(|lane| lane.events.iter().map(|event| f64::from(event.tick)))
        .collect();
    assert_eq!(ticks, vec![0.0, 96.0]);
    assert!(session.snapshot().steps.as_ref().unwrap()[4]);

    // Toggling the same cell again removes its events.
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 4,
                pressure: 1200,
            },
            &mut audio,
        )
        .expect("toggle cell 4 off");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 4,
                peak: 1200,
            },
            &mut audio,
        )
        .expect("release cell 4");
    assert!(!session.snapshot().steps.as_ref().unwrap()[4]);
    assert!(
        !session.state().project.groups[0]
            .events
            .as_ref()
            .unwrap()
            .contains_key("0:0:4")
    );

    // DOUBLE copies the pattern and its events into the second half.
    session
        .handle_event(button("DISPLAY 3"), &mut audio)
        .expect("double");
    assert_eq!(session.state().pattern_steps(), 32);
    assert_eq!(
        session.state().project.groups[0]
            .pattern_lengths
            .as_ref()
            .and_then(|lengths| lengths.get("0")),
        Some(&32)
    );
    assert!(
        session.state().project.groups[0]
            .events
            .as_ref()
            .unwrap()
            .contains_key("0:0:16")
    );
    assert_eq!(
        session.snapshot().fields[0].as_ref().unwrap().value,
        "2 BAR"
    );
    session
        .handle_event(button("DISPLAY 8"), &mut audio)
        .expect("next bank");
    assert_eq!(session.state().bank, 1);
    let banked = session.snapshot();
    assert_eq!(banked.step_bank, 1);
    assert!(banked.steps.as_ref().unwrap()[0], "cell 16 in bank 1");
    session
        .handle_event(button("DISPLAY 7"), &mut audio)
        .expect("prev bank");
    assert_eq!(session.state().bank, 0);

    // E2 grid, E3 base key, E4 velocity, FIX VEL and follow switches.
    session
        .handle_event(encoder(2, 1), &mut audio)
        .expect("grid finer");
    assert_eq!(session.snapshot().fields[1].as_ref().unwrap().value, "1/32");
    session
        .handle_event(encoder(2, -1), &mut audio)
        .expect("grid back");
    assert_eq!(session.snapshot().fields[1].as_ref().unwrap().value, "1/16");
    session
        .handle_event(encoder(3, 1), &mut audio)
        .expect("base key");
    assert_eq!(session.snapshot().fields[2].as_ref().unwrap().value, "37");
    session
        .handle_event(encoder(4, -10), &mut audio)
        .expect("velocity");
    assert_eq!(session.snapshot().fields[3].as_ref().unwrap().value, "90");
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 2,
                pressure: 4095,
            },
            &mut audio,
        )
        .expect("toggle cell 2");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 2,
                peak: 4095,
            },
            &mut audio,
        )
        .expect("release cell 2");
    let event = session.state().project.groups[0]
        .events
        .as_ref()
        .unwrap()
        .get("0:0:2")
        .expect("event 2");
    assert_eq!(event.velocity, 90);
    assert_eq!(event.note, Some(37));
    assert_eq!(event.length, Some(24));

    session
        .handle_event(button("DISPLAY 4"), &mut audio)
        .expect("fixed velocity off");
    assert!(!session.state().fixed_velocity);
    assert!(session.snapshot().active_left.is_empty());
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 6,
                pressure: 4095,
            },
            &mut audio,
        )
        .expect("toggle cell 6");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 6,
                peak: 4095,
            },
            &mut audio,
        )
        .expect("release cell 6");
    assert_eq!(
        session.state().project.groups[0]
            .events
            .as_ref()
            .unwrap()
            .get("0:0:6")
            .unwrap()
            .velocity,
        127
    );
    session
        .handle_event(button("DISPLAY 4"), &mut audio)
        .expect("fixed velocity on");
    assert!(session.state().fixed_velocity);
    session
        .handle_event(button("DISPLAY 5"), &mut audio)
        .expect("follow off");
    assert!(!session.state().follow);
    assert!(session.snapshot().active_right.is_empty());
    session
        .handle_event(button("DISPLAY 5"), &mut audio)
        .expect("follow on");
    assert!(session.state().follow);

    // E1 LENGTH: whole bars normally, fine steps with SHIFT.
    session
        .handle_event(encoder(1, 1), &mut audio)
        .expect("length bar");
    assert_eq!(
        session.snapshot().fields[0].as_ref().unwrap().value,
        "3 BAR"
    );
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(encoder(1, 1), &mut audio)
        .expect("length fine");
    assert_eq!(
        session.snapshot().fields[0].as_ref().unwrap().value,
        "3.0625 BAR"
    );
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    assert_eq!(session.state().pattern_steps(), 49);

    // Master encoder seeks the transport.
    session
        .handle_event(encoder(0, 2), &mut audio)
        .expect("seek");
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Seek(48.0)));
    assert_eq!(session.state().tick, 48.0);

    // Round-trip through save/load keeps pattern length, events and unknown fields.
    let temp = tempfile::tempdir().expect("temp");
    let saved = temp.path().join("saved.json");
    session.state().project.save(&saved).expect("save");
    let loaded = ProjectDocument::load(&saved).expect("load");
    assert_eq!(
        loaded.groups[0]
            .pattern_lengths
            .as_ref()
            .and_then(|lengths| lengths.get("0")),
        Some(&49)
    );
    let loaded_events = loaded.groups[0].events.as_ref().expect("events");
    assert!(loaded_events.contains_key("0:0:0"));
    assert!(loaded_events.contains_key("0:0:16"));
    assert_eq!(loaded_events.get("0:0:2").unwrap().velocity, 90);
    assert_eq!(loaded_events.get("0:0:2").unwrap().note, Some(37));
    assert_eq!(loaded_events.get("0:0:2").unwrap().length, Some(24));
    let value = serde_json::to_value(&loaded).expect("json");
    assert_eq!(value["user_top"], serde_json::json!("keep-top"));
    assert_eq!(
        loaded.groups[0].pads[0]
            .extra
            .get("pad_marker")
            .and_then(serde_json::Value::as_str),
        Some("keep-pad")
    );

    // STEP again closes the editor back to the previous page.
    session
        .handle_event(release("STEP"), &mut audio)
        .expect("step up");
    session
        .handle_event(button("STEP"), &mut audio)
        .expect("step close");
    assert_eq!(session.state().page, Page::Pad);
}

#[test]
fn step_plan_swaps_without_resetting_transport_and_follows_playback() {
    let (project, path) = step_fixture_project();
    let state = ControllerState::new(project, path);
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();
    session
        .handle_event(button("STEP"), &mut audio)
        .expect("step");
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 1200,
            },
            &mut audio,
        )
        .expect("toggle cell 0");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 0,
                peak: 1200,
            },
            &mut audio,
        )
        .expect("release cell 0");
    let plan = audio.plans.last().expect("compiled plan").clone();
    assert!(!plan.lanes.is_empty());

    for rate in [48_000u32, 44_100] {
        let (sampler, warnings) = machinista_audio::Sampler::load_project(
            &session.state().project,
            &session.state().path,
            rate,
        );
        assert!(warnings.is_empty(), "{warnings:?}");
        let stats = Arc::new(StreamStats::default());
        let mut renderer = machinista_audio::Renderer::new_with_sampler(
            rate,
            2,
            0.0,
            Some(Arc::new(sampler)),
            stats.clone(),
        );
        renderer.replace_plan(plan.clone());
        renderer.handle(AudioCommand::Restart);
        let mut block = vec![0.0f32; 4_800 * 2];
        renderer.render(&mut block);
        assert!(
            block.iter().any(|sample| sample.abs() > 0.001),
            "step plan renders audibly at {rate} Hz"
        );
        assert!(stats.seq_snapshot().emitted > 0);
    }

    // A live plan swap keeps the running transport tick.
    let (mut renderer, stats) = {
        let (sampler, _) = machinista_audio::Sampler::load_project(
            &session.state().project,
            &session.state().path,
            48_000,
        );
        let stats = Arc::new(StreamStats::default());
        let renderer = machinista_audio::Renderer::new_with_sampler(
            48_000,
            2,
            0.0,
            Some(Arc::new(sampler)),
            stats.clone(),
        );
        (renderer, stats)
    };
    renderer.replace_plan(plan.clone());
    renderer.handle(AudioCommand::Restart);
    let mut short = vec![0.0f32; 2_048 * 2];
    renderer.render(&mut short);
    let before = renderer.sequence_status().tick;
    assert!(before > 0.0);
    // Toggle cell 4 and publish the recompiled plan like the session does.
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 4,
                pressure: 1200,
            },
            &mut audio,
        )
        .expect("toggle cell 4");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 4,
                peak: 1200,
            },
            &mut audio,
        )
        .expect("release cell 4");
    let updated = audio.plans.last().expect("updated plan").clone();
    assert_ne!(updated, plan);
    renderer.replace_plan(updated);
    renderer.render(&mut short);
    let after = renderer.sequence_status().tick;
    assert!(renderer.sequence_status().playing);
    assert!(
        after > before,
        "plan swap preserved running position: {before} -> {after}"
    );
    assert!(stats.seq_snapshot().emitted > 0);

    // Double the 16-step pattern to 32 steps so bank 2 exists and has the copied cell.
    session
        .handle_event(button("DISPLAY 3"), &mut audio)
        .expect("double pattern");
    assert_eq!(session.state().pattern_steps(), 32);
    session
        .handle_event(button("DISPLAY 8"), &mut audio)
        .expect("bank 1");
    assert_eq!(session.state().bank, 1);
    assert!(
        session.snapshot().steps.as_ref().unwrap()[4],
        "cell 20 copied"
    );

    // Engine playhead and follow-bank tracking.
    audio.status = SeqStatus {
        tick: 480.0,
        playing: true,
        count_in: false,
        ..SeqStatus::default()
    };
    session
        .service(&mut audio, &mut FakeOutput::default(), 20)
        .expect("playing step service");
    let snapshot = session.snapshot();
    assert_eq!(snapshot.step_play_cell, Some(20));
    assert_eq!(snapshot.step_bank, 1);
    assert!(snapshot.steps.as_ref().unwrap()[4], "cell 20 is bank 1 + 4");
    // With follow off the bank stays where the user left it.
    session
        .handle_event(button("DISPLAY 5"), &mut audio)
        .expect("follow off");
    session
        .handle_event(button("DISPLAY 7"), &mut audio)
        .expect("bank 0");
    session
        .service(&mut audio, &mut FakeOutput::default(), 40)
        .expect("service");
    let snapshot = session.snapshot();
    assert_eq!(snapshot.step_bank, 0);
    assert_eq!(snapshot.step_play_cell, Some(20));
}

fn grid_fixture_project() -> (ProjectDocument, PathBuf) {
    let (mut project, path) = step_fixture_project();
    project.groups[0].patterns[0][0][0] = true;
    let mut extra = serde_json::Map::new();
    extra.insert(
        "user_event".to_owned(),
        serde_json::Value::String("keep".to_owned()),
    );
    project.groups[0]
        .events
        .get_or_insert_with(BTreeMap::new)
        .insert(
            "0:0:0".to_owned(),
            machinista_core::NoteEvent {
                velocity: 100,
                probability: 100,
                length: Some(24),
                note: Some(36),
                poly: None,
                chord: Some(vec![36, 40, 43]),
                extra,
            },
        );
    (project, path)
}

#[test]
fn event_screen_edits_velocity_probability_deletes_and_undoes() {
    let (mut project, path) = grid_fixture_project();
    project.groups[0].patterns[0][0][4] = true;
    let state = ControllerState::new(project, path);
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();

    session
        .handle_event(button("STEP"), &mut audio)
        .expect("step");
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("event page");
    assert_eq!(session.state().page, Page::Event);
    assert_eq!(session.state().event_step, 0);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.headings, ("EVENT".to_owned(), "EVENT".to_owned()));
    assert_eq!(snapshot.keys[0], "PREV");
    assert_eq!(snapshot.keys[1], "NEXT");
    assert_eq!(snapshot.keys[2], "DELETE");
    let utility = snapshot.utility.as_ref().expect("event utility");
    assert_eq!(utility.header, "EVENT A:01");
    assert_eq!(utility.body, vec![">STEP 1 ON", " VEL 100", " PROB 100%"]);

    // NEXT/PREV move through steps; pads select the step.
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("next");
    assert_eq!(session.state().event_step, 1);
    assert_eq!(
        session.snapshot().utility.as_ref().unwrap().body[0],
        ">STEP 2 OFF"
    );
    session
        .handle_event(button("DISPLAY 1"), &mut audio)
        .expect("prev");
    assert_eq!(session.state().event_step, 0);
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 4,
                pressure: 1000,
            },
            &mut audio,
        )
        .expect("select event step 5");
    assert_eq!(session.state().event_step, 4);
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 4,
                peak: 1000,
            },
            &mut audio,
        )
        .expect("select release");
    assert_eq!(
        session.snapshot().utility.as_ref().unwrap().body[0],
        ">STEP 5 ON"
    );
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 1000,
            },
            &mut audio,
        )
        .expect("back to step 1");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 0,
                peak: 1000,
            },
            &mut audio,
        )
        .expect("select release");
    assert_eq!(session.state().event_step, 0);

    // MASTER arrows select STEP/VEL/PROB; master encoder edits the selected field.
    session
        .handle_event(button("MASTER RIGHT"), &mut audio)
        .expect("field vel");
    assert_eq!(session.state().event_field, 1);
    session
        .handle_event(encoder(0, 10), &mut audio)
        .expect("velocity up");
    let velocity_event = session.state().project.groups[0]
        .events
        .as_ref()
        .unwrap()
        .get("0:0:0")
        .unwrap();
    assert_eq!(velocity_event.velocity, 110);
    assert_eq!(velocity_event.chord, Some(vec![36, 40, 43]));
    assert_eq!(
        velocity_event
            .extra
            .get("user_event")
            .and_then(serde_json::Value::as_str),
        Some("keep")
    );
    assert_eq!(
        session.snapshot().utility.as_ref().unwrap().body[1],
        ">VEL 110"
    );
    assert_eq!(
        audio
            .plans
            .last()
            .unwrap()
            .lanes
            .iter()
            .flat_map(|lane| lane.events.iter())
            .next()
            .unwrap()
            .hits[0]
            .velocity,
        110
    );
    session
        .handle_event(encoder(0, i16::MAX), &mut audio)
        .expect("velocity clamp high");
    assert_eq!(
        session.state().project.groups[0]
            .events
            .as_ref()
            .unwrap()
            .get("0:0:0")
            .unwrap()
            .velocity,
        127
    );
    session
        .handle_event(encoder(0, i16::MIN), &mut audio)
        .expect("velocity clamp low");
    assert_eq!(
        session.state().project.groups[0]
            .events
            .as_ref()
            .unwrap()
            .get("0:0:0")
            .unwrap()
            .velocity,
        1
    );
    session
        .handle_event(button("MASTER RIGHT"), &mut audio)
        .expect("field prob");
    assert_eq!(session.state().event_field, 2);
    session
        .handle_event(encoder(0, -30), &mut audio)
        .expect("probability down");
    assert_eq!(
        session.state().project.groups[0]
            .events
            .as_ref()
            .unwrap()
            .get("0:0:0")
            .unwrap()
            .probability,
        70
    );
    assert_eq!(
        session.snapshot().utility.as_ref().unwrap().body[2],
        ">PROB 70%"
    );
    session
        .handle_event(encoder(0, i16::MIN), &mut audio)
        .expect("prob clamp low");
    assert_eq!(
        session.state().project.groups[0]
            .events
            .as_ref()
            .unwrap()
            .get("0:0:0")
            .unwrap()
            .probability,
        0
    );

    // DELETE opens CONFIRM; cancel keeps the event, YES deletes it.
    session
        .handle_event(button("DISPLAY 3"), &mut audio)
        .expect("delete ask");
    assert_eq!(session.state().page, Page::Confirm);
    assert_eq!(
        session.snapshot().utility.as_ref().unwrap().body[0],
        "DELETE THIS EVENT?"
    );
    session
        .handle_event(button("DISPLAY 1"), &mut audio)
        .expect("cancel delete");
    assert_eq!(session.state().page, Page::Event);
    assert!(session.state().project.groups[0].patterns[0][0][0]);
    let before_delete = serde_json::to_value(&session.state().project).unwrap();
    session
        .handle_event(button("DISPLAY 3"), &mut audio)
        .expect("delete ask 2");
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("confirm delete");
    assert_eq!(session.state().page, Page::Event);
    assert_eq!(session.state().message, "EVENT DELETED");
    assert!(!session.state().project.groups[0].patterns[0][0][0]);
    assert!(
        !session.state().project.groups[0]
            .events
            .as_ref()
            .unwrap()
            .contains_key("0:0:0")
    );
    // The other pad's event at step 5 is untouched.
    assert!(session.state().project.groups[0].patterns[0][0][4]);
    assert_eq!(
        session.snapshot().utility.as_ref().unwrap().body[0],
        " STEP 1 OFF"
    );

    // SHIFT+pad 0 undoes back to the pre-delete project; SHIFT+pad 1 redoes.
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 1000,
            },
            &mut audio,
        )
        .expect("undo");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 0,
                peak: 1000,
            },
            &mut audio,
        )
        .expect("release");
    assert_eq!(session.state().message, "UNDO");
    assert_eq!(
        serde_json::to_value(&session.state().project).unwrap(),
        before_delete
    );
    assert!(session.state().project.groups[0].patterns[0][0][0]);
    assert!(session.snapshot().utility.as_ref().unwrap().body[0].contains("ON"));
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 1,
                pressure: 1000,
            },
            &mut audio,
        )
        .expect("redo");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 1,
                peak: 1000,
            },
            &mut audio,
        )
        .expect("release");
    assert_eq!(session.state().message, "REDO");
    assert!(!session.state().project.groups[0].patterns[0][0][0]);
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 1000,
            },
            &mut audio,
        )
        .expect("undo again");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 0,
                peak: 1000,
            },
            &mut audio,
        )
        .expect("release");
    assert!(session.state().project.groups[0].patterns[0][0][0]);
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
}

#[test]
fn pattern_grid_edits_pitch_velocity_length_position_adds_deletes_erases_and_undoes() {
    let (project, path) = grid_fixture_project();
    let state = ControllerState::new(project, path);
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();

    session
        .handle_event(button("PATTERN"), &mut audio)
        .expect("pattern view");
    assert_eq!(session.state().page, Page::Pattern);
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("open grid");
    assert_eq!(session.state().page, Page::PatternGrid);
    assert_eq!(session.state().grid_step, 0);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.keys[0], "SELECT");
    assert_eq!(snapshot.keys[1], "EDIT");
    assert_eq!(snapshot.keys[2], "FOLLOW");
    assert_eq!(snapshot.keys[4], "UP");
    assert_eq!(snapshot.keys[6], "ALL");
    let grid = snapshot.grid.as_ref().expect("grid view");
    assert_eq!(grid.columns, 16);
    assert_eq!(grid.first, 1);
    assert_eq!(grid.last, 16);
    assert!(grid.rows[4].focused);
    assert!(grid.rows[4].cells[0].present);
    assert!(grid.rows[4].cells[0].cursor);
    assert_eq!(
        snapshot.fields[0]
            .as_ref()
            .map(|field| field.value.as_str()),
        Some("1")
    );
    assert_eq!(
        snapshot.fields[2]
            .as_ref()
            .map(|field| field.value.as_str()),
        Some("100%")
    );
    assert_eq!(
        snapshot.fields[4]
            .as_ref()
            .map(|field| field.value.as_str()),
        Some("0")
    );
    assert_eq!(
        snapshot.fields[5]
            .as_ref()
            .map(|field| field.value.as_str()),
        Some("24")
    );
    assert_eq!(
        snapshot.fields[6]
            .as_ref()
            .map(|field| field.value.as_str()),
        Some("36")
    );

    // PITCH (E7), VELOCITY (E8), PROBABILITY (E3), LENGTH (E6) edits preserve extras/chord.
    session
        .handle_event(encoder(7, 1), &mut audio)
        .expect("pitch up");
    let event = session.state().project.groups[0]
        .events
        .as_ref()
        .unwrap()
        .get("0:0:0")
        .unwrap()
        .clone();
    assert_eq!(event.note, Some(37));
    assert_eq!(event.chord, Some(vec![36, 40, 43]));
    assert_eq!(
        event
            .extra
            .get("user_event")
            .and_then(serde_json::Value::as_str),
        Some("keep")
    );
    assert_eq!(session.snapshot().fields[6].as_ref().unwrap().value, "37");
    session
        .handle_event(encoder(8, 5), &mut audio)
        .expect("velocity up");
    assert_eq!(session.snapshot().fields[7].as_ref().unwrap().value, "105");
    session
        .handle_event(encoder(3, -10), &mut audio)
        .expect("prob down");
    assert_eq!(session.snapshot().fields[2].as_ref().unwrap().value, "90%");
    session
        .handle_event(encoder(6, 12), &mut audio)
        .expect("length up");
    assert_eq!(session.snapshot().fields[5].as_ref().unwrap().value, "36");
    let plan = audio.plans.last().expect("plan");
    let planned = plan
        .lanes
        .iter()
        .flat_map(|lane| lane.events.iter())
        .next()
        .expect("event");
    assert_eq!(planned.length, 36);
    assert_eq!(planned.probability, 90);
    assert_eq!(planned.hits[0].velocity, 105);
    assert_eq!(
        planned.hits.iter().map(|hit| hit.key).collect::<Vec<_>>(),
        vec![36, 40, 43],
        "chord voices survive edits"
    );

    // POSITION (E5) moves the event one grid cell (24 ticks).
    session
        .handle_event(encoder(5, 1), &mut audio)
        .expect("move right");
    assert_eq!(session.state().grid_step, 1);
    let events = session.state().project.groups[0].events.as_ref().unwrap();
    assert!(!events.contains_key("0:0:0"));
    assert!(events.contains_key("0:0:1"));
    assert!(!session.state().project.groups[0].patterns[0][0][0]);
    assert!(session.state().project.groups[0].patterns[0][0][1]);
    assert_eq!(session.snapshot().fields[4].as_ref().unwrap().value, "24");
    assert_eq!(session.state().grid_selected.len(), 0);

    // Row selection: E2 SOUND and UP/DOWN softkeys.
    session
        .handle_event(encoder(2, 1), &mut audio)
        .expect("pad row");
    assert_eq!(session.state().pad, 1);
    assert_eq!(session.snapshot().fields[1].as_ref().unwrap().value, "2");
    session
        .handle_event(button("DISPLAY 6"), &mut audio)
        .expect("down row");
    assert_eq!(session.state().pad, 0);
    session
        .handle_event(button("DISPLAY 5"), &mut audio)
        .expect("up row");
    assert_eq!(session.state().pad, 1);
    session
        .handle_event(encoder(2, -1), &mut audio)
        .expect("pad row back");
    assert_eq!(session.state().pad, 0);

    // Select and copy/paste through SHIFT-pad shortcuts.
    session
        .handle_event(button("DISPLAY 1"), &mut audio)
        .expect("select");
    assert_eq!(session.state().grid_selected.len(), 1);
    assert!(session.snapshot().active_left.contains(&0));
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 10,
                pressure: 1000,
            },
            &mut audio,
        )
        .expect("copy");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 10,
                peak: 1000,
            },
            &mut audio,
        )
        .expect("release");
    assert_eq!(session.state().message, "1 NOTES COPIED");
    // Move cursor to cell 4 and paste there.
    session
        .handle_event(encoder(1, 3), &mut audio)
        .expect("cursor right");
    assert_eq!(session.state().grid_step, 4);
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 11,
                pressure: 1000,
            },
            &mut audio,
        )
        .expect("paste");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 11,
                peak: 1000,
            },
            &mut audio,
        )
        .expect("release");
    assert_eq!(session.state().message, "1 NOTES PASTED");
    let events = session.state().all_events();
    assert!(events.contains_key(&(0, 24)));
    assert!(events.contains_key(&(0, 96)));
    assert_eq!(events.get(&(0, 96)).unwrap().velocity, 105);

    // Transpose and nudge through SHIFT+pad; pitch clamps at 127.
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 13,
                pressure: 1000,
            },
            &mut audio,
        )
        .expect("transpose");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 13,
                peak: 1000,
            },
            &mut audio,
        )
        .expect("release");
    assert_eq!(session.state().message, "NOTES TRANSPOSED");
    assert_eq!(
        session.state().all_events().get(&(0, 96)).unwrap().note,
        Some(38)
    );
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 6,
                pressure: 1000,
            },
            &mut audio,
        )
        .expect("nudge");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 6,
                peak: 1000,
            },
            &mut audio,
        )
        .expect("release");
    assert_eq!(session.state().message, "NOTES NUDGED");
    assert!(session.state().all_events().contains_key(&(0, 72)));
    assert!(!session.state().all_events().contains_key(&(0, 96)));

    // Clear focused sound (SHIFT+pad 8) only removes this pad's events.
    let before_clear = serde_json::to_value(&session.state().project).unwrap();
    session.state_mut().write_event_at(
        1,
        0,
        machinista_core::NoteEvent {
            velocity: 90,
            probability: 100,
            length: Some(24),
            note: Some(37),
            poly: None,
            chord: None,
            extra: serde_json::Map::new(),
        },
    );
    let events_before_clear = session.state().all_events();
    assert!(events_before_clear.keys().any(|(pad, _)| *pad == 1));
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 8,
                pressure: 1000,
            },
            &mut audio,
        )
        .expect("clear pad");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 8,
                peak: 1000,
            },
            &mut audio,
        )
        .expect("release");
    assert!(session.state().message.ends_with("NOTES CLEARED"));
    let events_after_clear = session.state().all_events();
    assert!(events_after_clear.keys().all(|(pad, _)| *pad != 0));
    assert!(
        events_after_clear.contains_key(&(1, 0)),
        "other pad preserved"
    );
    // Undo clear restores the prior state exactly.
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 1000,
            },
            &mut audio,
        )
        .expect("undo clear");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 0,
                peak: 1000,
            },
            &mut audio,
        )
        .expect("release");
    assert_eq!(session.state().message, "UNDO");
    let restored = session.state().all_events();
    assert!(restored.keys().any(|(pad, _)| *pad == 0));
    assert!(restored.contains_key(&(1, 0)));
    assert_eq!(
        serde_json::to_value(&session.state().project).unwrap()["groups"][0]["events"]["0:1:0"]["velocity"],
        90
    );
    let _ = before_clear;
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 2,
                pressure: 1000,
            },
            &mut audio,
        )
        .expect("undo nudge");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 2,
                peak: 1000,
            },
            &mut audio,
        )
        .expect("release");
    assert!(session.state().all_events().contains_key(&(0, 96)));
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");

    // Cursor on an empty cell: EDIT adds an event and opens GRID EDIT; DONE returns.
    session.state_mut().grid_step = 10;
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("add event");
    assert_eq!(session.state().page, Page::GridEdit);
    assert_eq!(session.state().message, "EVENT ADDED");
    assert!(session.state().all_events().contains_key(&(0, 240)));
    let snapshot = session.snapshot();
    assert_eq!(snapshot.page, Page::GridEdit);
    assert_eq!(snapshot.keys[0], "BACK");
    assert_eq!(snapshot.keys[1], "DELETE");
    assert_eq!(snapshot.keys[2], "DONE");
    assert!(snapshot.active_left.contains(&1));
    session
        .handle_event(button("DISPLAY 3"), &mut audio)
        .expect("done");
    assert_eq!(session.state().page, Page::PatternGrid);

    // ERASE asks DELETE SELECTED?; YES deletes and undo restores.
    session
        .handle_event(button("ERASE"), &mut audio)
        .expect("erase ask");
    assert_eq!(session.state().page, Page::Confirm);
    assert_eq!(
        session.snapshot().utility.as_ref().unwrap().body[0],
        "DELETE SELECTED?"
    );
    session
        .handle_event(button("DISPLAY 1"), &mut audio)
        .expect("cancel erase");
    assert_eq!(session.state().page, Page::PatternGrid);
    assert!(session.state().all_events().contains_key(&(0, 240)));
    let before_erase = serde_json::to_value(&session.state().project).unwrap();
    session
        .handle_event(button("ERASE"), &mut audio)
        .expect("erase ask 2");
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("confirm erase");
    assert_eq!(session.state().page, Page::PatternGrid);
    assert_eq!(session.state().message, "EVENT DELETED");
    assert!(!session.state().all_events().contains_key(&(0, 240)));
    // Undo via state method and redo exact.
    session.state_mut().undo();
    assert_eq!(session.state().message, "UNDO");
    assert_eq!(
        serde_json::to_value(&session.state().project).unwrap(),
        before_erase
    );
    session.state_mut().redo();
    assert_eq!(session.state().message, "REDO");
    assert!(!session.state().all_events().contains_key(&(0, 240)));
}

#[test]
fn held_erase_clears_only_the_pressed_pad_and_history_is_bounded() {
    let (mut project, path) = grid_fixture_project();
    project.groups[0].patterns[0][1][0] = true;
    let state = ControllerState::new(project, path);
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();
    session
        .handle_event(button("PATTERN"), &mut audio)
        .expect("pattern");
    session
        .handle_event(button("ENTER"), &mut audio)
        .expect("grid");
    // Put the cursor on an empty cell so ERASE can be held without opening CONFIRM.
    session.state_mut().grid_step = 9;
    session
        .handle_event(button("ERASE"), &mut audio)
        .expect("hold erase");
    assert_eq!(session.state().page, Page::PatternGrid);
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 1000,
            },
            &mut audio,
        )
        .expect("erase pad 0");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 0,
                peak: 1000,
            },
            &mut audio,
        )
        .expect("release pad");
    let events = session.state().all_events();
    assert!(events.keys().all(|(pad, _)| *pad != 0));
    assert!(events.contains_key(&(1, 0)));
    session
        .handle_event(release("ERASE"), &mut audio)
        .expect("erase up");
    session.state_mut().undo();
    assert!(session.state().all_events().contains_key(&(0, 0)));

    // Undo history is bounded to 16 snapshots and clears redo on new edits.
    for step in 0..40 {
        let cell = step % 16;
        session.state_mut().grid_step = cell;
        session.state_mut().grid_edit_cursor();
        session.state_mut().grid_adjust_field(2, 1, false);
        session.state_mut().grid_delete_targets();
        session.state_mut().select_scene_pattern(0);
    }
    assert!(session.state().undo_stack.len() <= 16);
    assert!(session.state().redo_stack.is_empty());
    let mut count = 0;
    while session.state_mut().undo() {
        count += 1;
    }
    assert!(count <= 16);
    assert_eq!(session.state().message, "NOTHING TO UNDO");
}

fn recording_session(rate: u32) -> (ControllerSession, FakeAudio) {
    let (project, path) = step_fixture_project();
    let state = ControllerState::new(project, path);
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    session.state_mut().fixed_velocity = false;
    let audio = FakeAudio {
        sample_rate: rate,
        ..FakeAudio::default()
    };
    (session, audio)
}

fn playing_status(tick: f64) -> SeqStatus {
    SeqStatus {
        tick,
        playing: true,
        count_in: false,
        ..SeqStatus::default()
    }
}

#[test]
fn recording_captures_quantized_events_with_hold_lengths_at_both_rates() {
    for rate in [48_000u32, 44_100] {
        let (mut session, mut audio) = recording_session(rate);
        let mut output = FakeOutput::default();

        // Arm REC while stopped: display shows REC, LED full, nothing is written.
        session
            .handle_event(button("REC"), &mut audio)
            .expect("arm rec");
        assert!(session.state().recording);
        assert!(!session.state().playing);
        assert_eq!(session.state().message, "RECORD READY");
        assert!(session.snapshot().detail.starts_with("REC "));
        session
            .service(&mut audio, &mut output, 0)
            .expect("armed leds");
        assert_eq!(output.transport("REC"), 85);
        assert!(session.state().all_events().is_empty());

        // Starting transport opens one take transaction.
        session
            .handle_event(button("PLAY"), &mut audio)
            .expect("play");
        assert_eq!(audio.commands.last(), Some(&AudioCommand::Play));
        assert!(session.state().playing);
        assert!(session.state().record_take_open);
        assert_eq!(session.state().message, "RECORDING");
        session.sync_status(playing_status(10.4));

        // Hit 1: pressure 4095 maps to velocity 127, quantizes 10.4 -> 0,
        // held 10.4..34.4 -> gate length 24 ticks.
        session
            .handle_event(
                ControlEvent::PadOn {
                    slot: 0,
                    pressure: 4095,
                },
                &mut audio,
            )
            .expect("pad on");
        assert_eq!(
            audio.commands.last(),
            Some(&AudioCommand::NoteOn {
                slot: 0,
                velocity: 4095
            })
        );
        session.sync_status(playing_status(34.4));
        session
            .handle_event(
                ControlEvent::PadOff {
                    slot: 0,
                    peak: 4095,
                },
                &mut audio,
            )
            .expect("pad off");
        assert_eq!(
            audio.commands.last(),
            Some(&AudioCommand::NoteOff { slot: 0 })
        );
        let event = session
            .state()
            .all_events()
            .get(&(0, 0))
            .cloned()
            .expect("recorded step 0");
        assert_eq!(event.velocity, 127);
        assert_eq!(event.probability, 100);
        assert_eq!(event.length, Some(24));
        assert_eq!(event.note, None);
        assert!(session.state().project.groups[0].patterns[0][0][0]);
        let planned = audio
            .plans
            .last()
            .expect("plan swap")
            .lanes
            .iter()
            .flat_map(|lane| lane.events.iter())
            .find(|planned| planned.tick == 0)
            .expect("planned event");
        assert_eq!(planned.length, 24);
        assert_eq!(planned.hits[0].velocity, 127);

        // Hit 2: pressure 2000 -> velocity 89, 49.2 quantizes to 48 (step 2),
        // hold 49.2..70.0 -> length 21.
        session.sync_status(playing_status(49.2));
        session
            .handle_event(
                ControlEvent::PadOn {
                    slot: 2,
                    pressure: 2000,
                },
                &mut audio,
            )
            .expect("pad 2 on");
        session.sync_status(playing_status(70.0));
        session
            .handle_event(
                ControlEvent::PadOff {
                    slot: 2,
                    peak: 2000,
                },
                &mut audio,
            )
            .expect("pad 2 off");
        let event = session
            .state()
            .all_events()
            .get(&(2, 48))
            .cloned()
            .expect("recorded step 2");
        assert_eq!(event.velocity, 89);
        assert_eq!(event.length, Some(21));

        // Quantize off records the rounded tick (100 is an extra event).
        session.state_mut().timing_mut().record_quantize = Some(false);
        session.sync_status(playing_status(100.0));
        session
            .handle_event(
                ControlEvent::PadOn {
                    slot: 1,
                    pressure: 4095,
                },
                &mut audio,
            )
            .expect("pad 1 on");
        session.sync_status(playing_status(111.0));
        session
            .handle_event(
                ControlEvent::PadOff {
                    slot: 1,
                    peak: 4095,
                },
                &mut audio,
            )
            .expect("pad 1 off");
        let event = session
            .state()
            .all_events()
            .get(&(1, 100))
            .cloned()
            .expect("unquantized extra event");
        assert_eq!(event.length, Some(11));
        assert!(
            session.state().project.groups[0]
                .extra_events
                .as_ref()
                .unwrap()
                .contains_key("0:1:100")
        );
        session.state_mut().timing_mut().record_quantize = Some(true);

        // Rapid hits on the same pad: the second attack finalizes the first press.
        session.sync_status(playing_status(150.0));
        session
            .handle_event(
                ControlEvent::PadOn {
                    slot: 3,
                    pressure: 4095,
                },
                &mut audio,
            )
            .expect("rapid 1");
        session.sync_status(playing_status(158.0));
        session
            .handle_event(
                ControlEvent::PadOn {
                    slot: 3,
                    pressure: 2000,
                },
                &mut audio,
            )
            .expect("rapid 2");
        session.sync_status(playing_status(170.0));
        session
            .handle_event(
                ControlEvent::PadOff {
                    slot: 3,
                    peak: 2000,
                },
                &mut audio,
            )
            .expect("rapid off");
        let events = session.state().all_events();
        assert_eq!(
            events.iter().filter(|((pad, _), _)| *pad == 3).count(),
            2,
            "rapid hits produce exactly two events"
        );
        let first = events.get(&(3, 144)).expect("first rapid event");
        assert_eq!(first.length, Some(8));
        assert_eq!(first.velocity, 127);
        let second = events.get(&(3, 168)).expect("second rapid event");
        assert_eq!(second.length, Some(12));
        assert_eq!(second.velocity, 89);

        // A pad still held when transport stops is finalized once; PadOff after stop
        // releases audio without adding another event.
        session.sync_status(playing_status(200.0));
        session
            .handle_event(
                ControlEvent::PadOn {
                    slot: 4,
                    pressure: 1000,
                },
                &mut audio,
            )
            .expect("held at stop");
        session.sync_status(SeqStatus {
            tick: 210.0,
            playing: false,
            count_in: false,
            ..SeqStatus::default()
        });
        assert!(!session.state().recording);
        assert!(!session.state().record_take_open);
        let stopped = session
            .state()
            .all_events()
            .get(&(4, 192))
            .cloned()
            .expect("finalized at stop");
        assert_eq!(stopped.velocity, 63);
        assert_eq!(stopped.length, Some(10));
        let count_before = session.state().all_events().len();
        session
            .handle_event(
                ControlEvent::PadOff {
                    slot: 4,
                    peak: 1000,
                },
                &mut audio,
            )
            .expect("release after stop");
        assert_eq!(session.state().all_events().len(), count_before);
        assert_eq!(
            audio.commands.last(),
            Some(&AudioCommand::NoteOff { slot: 4 })
        );

        // One undo transaction restores the empty pre-take pattern; redo brings it back.
        session
            .handle_event(button("SHIFT"), &mut audio)
            .expect("shift");
        session
            .handle_event(
                ControlEvent::PadOn {
                    slot: 0,
                    pressure: 1000,
                },
                &mut audio,
            )
            .expect("undo take");
        session
            .handle_event(
                ControlEvent::PadOff {
                    slot: 0,
                    peak: 1000,
                },
                &mut audio,
            )
            .expect("release");
        assert_eq!(session.state().message, "UNDO");
        assert!(session.state().all_events().is_empty());
        assert!(audio.plans.last().is_some());
        session
            .handle_event(
                ControlEvent::PadOn {
                    slot: 1,
                    pressure: 1000,
                },
                &mut audio,
            )
            .expect("redo take");
        session
            .handle_event(
                ControlEvent::PadOff {
                    slot: 1,
                    peak: 1000,
                },
                &mut audio,
            )
            .expect("release");
        assert_eq!(session.state().message, "REDO");
        assert_eq!(session.state().all_events().len(), count_before);
        session
            .handle_event(release("SHIFT"), &mut audio)
            .expect("shift up");
    }
}

#[test]
fn count_in_blocks_writes_and_then_records_into_the_live_take() {
    let (mut session, mut audio) = recording_session(48_000);

    // SHIFT+REC arms count-in; pads during count-in are not recorded.
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("REC"), &mut audio)
        .expect("count in");
    session
        .handle_event(release("REC"), &mut audio)
        .expect("rec up");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    assert_eq!(audio.commands.last(), Some(&AudioCommand::PlayWithCountIn));
    assert!(session.state().count_in);
    assert!(session.state().count_in_recording);
    assert!(!session.state().recording);
    let count_in_status = SeqStatus {
        tick: -768.0,
        playing: false,
        count_in: true,
        ..SeqStatus::default()
    };
    audio.status = count_in_status;
    session.sync_status(count_in_status);
    let mut blink = FakeOutput::default();
    session
        .service(&mut audio, &mut blink, 0)
        .expect("count-in leds");
    assert_eq!(blink.transport("REC"), 85);
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 4095,
            },
            &mut audio,
        )
        .expect("pad during count-in");
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 0,
                peak: 4095,
            },
            &mut audio,
        )
        .expect("release during count-in");
    assert!(session.state().all_events().is_empty());
    let mut blink_off = FakeOutput::default();
    session
        .service(&mut audio, &mut blink_off, 250)
        .expect("blink off");
    assert_eq!(blink_off.transport("REC"), 0);

    // Count-in completion goes live and opens the take transaction.
    audio.status = playing_status(0.0);
    session.sync_status(playing_status(0.0));
    assert!(session.state().recording);
    assert!(session.state().record_take_open);
    assert!(!session.state().count_in);
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 4095,
            },
            &mut audio,
        )
        .expect("record hit");
    session.sync_status(playing_status(24.0));
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 0,
                peak: 4095,
            },
            &mut audio,
        )
        .expect("release hit");
    let event = session
        .state()
        .all_events()
        .get(&(0, 0))
        .cloned()
        .expect("recorded event");
    assert_eq!(event.length, Some(24));
    assert_eq!(event.velocity, 127);

    // STOP finalizes the take and the REC LED goes dim after engine stopped.
    session
        .handle_named_button("STOP", true, &mut audio)
        .expect("stop");
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Stop));
    assert!(!session.state().recording);
    assert!(!session.state().record_take_open);
    assert!(session.state().all_events().contains_key(&(0, 0)));
    audio.status = SeqStatus::default();
    let mut stopped = FakeOutput::default();
    session
        .service(&mut audio, &mut stopped, 500)
        .expect("stopped leds");
    assert_eq!(stopped.transport("REC"), 8);
    assert_eq!(stopped.transport("PLAY"), 8);
}

#[test]
fn overdub_replace_and_replace_cancel_behave_and_undo_restores() {
    let existing = machinista_core::NoteEvent {
        velocity: 60,
        probability: 100,
        length: Some(24),
        note: None,
        poly: None,
        chord: None,
        extra: serde_json::Map::new(),
    };
    let build = || {
        let (mut project, path) = step_fixture_project();
        project.groups[0].patterns[0][0][0] = true;
        project.groups[0]
            .events
            .get_or_insert_with(BTreeMap::new)
            .insert("0:0:0".to_owned(), existing.clone());
        let state = ControllerState::new(project, path);
        let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
        session.state_mut().fixed_velocity = false;
        (session, FakeAudio::default())
    };

    // Overdub keeps the old event and adds the new one.
    let (mut session, mut audio) = build();
    session
        .handle_event(button("REC"), &mut audio)
        .expect("arm");
    session
        .handle_event(button("PLAY"), &mut audio)
        .expect("play");
    session.sync_status(playing_status(96.0));
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 4095,
            },
            &mut audio,
        )
        .expect("on");
    session.sync_status(playing_status(120.0));
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 0,
                peak: 4095,
            },
            &mut audio,
        )
        .expect("off");
    session
        .handle_event(button("PLAY"), &mut audio)
        .expect("stop");
    let events = session.state().all_events();
    assert_eq!(events.get(&(0, 0)).unwrap().velocity, 60);
    assert_eq!(events.get(&(0, 96)).unwrap().velocity, 127);
    assert_eq!(events.len(), 2);
    // Undo the take returns to the single original event; redo restores overdub.
    session.state_mut().undo();
    assert_eq!(session.state().all_events().len(), 1);
    assert_eq!(
        session.state().all_events().get(&(0, 0)).unwrap().velocity,
        60
    );
    session.state_mut().redo();
    assert_eq!(session.state().all_events().len(), 2);

    // Replace (ERASE held before REC) clears the pad's old events on its first hit.
    let (mut session, mut audio) = build();
    session
        .handle_event(button("ERASE"), &mut audio)
        .expect("hold erase");
    session
        .handle_event(button("REC"), &mut audio)
        .expect("replace rec");
    assert!(session.state().record_replace);
    assert_eq!(session.state().message, "REPLACE");
    // Old event is still there until a hit lands; cancelling replace keeps it.
    assert!(session.state().all_events().contains_key(&(0, 0)));
    session
        .handle_event(release("ERASE"), &mut audio)
        .expect("erase up");
    session
        .handle_event(button("PLAY"), &mut audio)
        .expect("play");
    session.sync_status(playing_status(96.0));
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 4095,
            },
            &mut audio,
        )
        .expect("replace on");
    session.sync_status(playing_status(120.0));
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 0,
                peak: 4095,
            },
            &mut audio,
        )
        .expect("replace off");
    session
        .handle_event(button("PLAY"), &mut audio)
        .expect("stop");
    let events = session.state().all_events();
    assert!(!events.contains_key(&(0, 0)), "replace cleared old event");
    assert!(events.contains_key(&(0, 96)), "replace wrote new event");
    session.state_mut().undo();
    assert!(session.state().all_events().contains_key(&(0, 0)));
    assert!(!session.state().all_events().contains_key(&(0, 96)));

    // ERASE while replace is armed cancels back to overdub without clearing yet.
    let (mut session, mut audio) = build();
    session
        .handle_event(button("ERASE"), &mut audio)
        .expect("hold erase");
    session
        .handle_event(button("REC"), &mut audio)
        .expect("replace rec");
    assert!(session.state().record_replace);
    session
        .handle_event(release("ERASE"), &mut audio)
        .expect("erase up");
    session
        .handle_event(button("ERASE"), &mut audio)
        .expect("cancel replace");
    assert!(!session.state().record_replace);
    assert_eq!(session.state().message, "OVERDUB");
    session
        .handle_event(release("ERASE"), &mut audio)
        .expect("erase up 2");
    session
        .handle_event(button("PLAY"), &mut audio)
        .expect("play");
    session.sync_status(playing_status(96.0));
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 4095,
            },
            &mut audio,
        )
        .expect("overdub on");
    session.sync_status(playing_status(120.0));
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 0,
                peak: 4095,
            },
            &mut audio,
        )
        .expect("overdub off");
    session
        .handle_event(button("PLAY"), &mut audio)
        .expect("stop");
    let events = session.state().all_events();
    assert!(
        events.contains_key(&(0, 0)),
        "cancelled replace keeps old event"
    );
    assert!(events.contains_key(&(0, 96)));
}

#[test]
fn panic_cancels_recording_without_writing_or_stuck_notes() {
    let (mut session, mut audio) = recording_session(48_000);
    session
        .handle_event(button("REC"), &mut audio)
        .expect("arm");
    session
        .handle_event(button("PLAY"), &mut audio)
        .expect("play");
    session.sync_status(playing_status(0.0));
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 4095,
            },
            &mut audio,
        )
        .expect("pad on");
    assert!(session.state().held_pads[0]);
    assert!(audio.commands.contains(&AudioCommand::NoteOn {
        slot: 0,
        velocity: 4095
    }));
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("MUTE"), &mut audio)
        .expect("panic");
    assert_eq!(session.state().message, "CHOKE ALL NOTES");
    assert!(!session.state().recording);
    assert!(!session.state().record_take_open);
    assert!(session.state().all_events().is_empty());
    assert!(!session.state().held_pads[0]);
    assert!(session.state().held_slots[0].is_none());
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Panic));
    assert!(audio.commands.contains(&AudioCommand::NoteOff { slot: 0 }));
    let before = audio.commands.len();
    session
        .handle_event(
            ControlEvent::PadOff {
                slot: 0,
                peak: 4095,
            },
            &mut audio,
        )
        .expect("release after panic");
    assert_eq!(audio.commands.len(), before, "no duplicate note-off");
    assert!(session.state().all_events().is_empty());
}

fn scene_song_clip_project() -> (ProjectDocument, PathBuf) {
    use serde_json::json;
    let (mut project, _) = core_fixture_project();
    project.name = "CORE FIXTURE".to_owned();
    project.song = Some(vec![0, 1, 0]);
    project.scene_created = Some(json!([0, 1]));
    project.scenes[1][0] = Some(0);
    project.groups[0].pad_mut_name(0, "KICK 808");
    project.groups[0].pad_mut_name(1, "SNARE RIM");
    project.groups[0].pattern_created = Some(json!([0, 1]));
    project.arrangement = Some(machinista_core::Arrangement {
        mode: Some("CLIPS".to_owned()),
        clips: Some(vec![
            machinista_core::Clip {
                id: "0c477fc4f8af47b7bc4661a7703de29f".to_owned(),
                group: 0,
                pattern: 0,
                start: 0,
                length: 384,
                offset: 0,
                extra: serde_json::Map::new(),
            },
            machinista_core::Clip {
                id: "dfdb9b0e0bbe4a40bd6984089934d131".to_owned(),
                group: 1,
                pattern: 0,
                start: 384,
                length: 384,
                offset: 0,
                extra: serde_json::Map::new(),
            },
        ]),
        extra: serde_json::Map::new(),
    });
    let path = PathBuf::from("core-fixture.json");
    (project, path)
}

trait PadNameExt {
    fn pad_mut_name(&mut self, pad: usize, name: &str);
}

impl PadNameExt for machinista_core::Group {
    fn pad_mut_name(&mut self, pad: usize, name: &str) {
        self.pads[pad].name = Some(name.to_owned());
    }
}

fn with_top_extra(
    project: ProjectDocument,
    key: &str,
    value: serde_json::Value,
) -> ProjectDocument {
    let mut json = serde_json::to_value(&project).expect("project json");
    json[key] = value;
    ProjectDocument::from_json(&json.to_string(), "test fixture").expect("valid")
}

fn render_screen_bytes(state: &machinista_app::controller::ControllerState) -> (Vec<u8>, Vec<u8>) {
    let (left, right) = machinista_controller::mk2::screens::render(&state.screen_state());
    let pixels = |frame: machinista_controller::DisplayFrame| match frame {
        machinista_controller::DisplayFrame::Mono { pixels, .. } => pixels,
        _ => panic!("expected mono frame"),
    };
    (pixels(left), pixels(right))
}

#[test]
fn scene_song_and_clip_arranger_screens_match_the_original_goldens() {
    let (project, path) = scene_song_clip_project();
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/controller");
    let golden = |name: &str| {
        (
            std::fs::read(dir.join(format!("{name}-left.bin"))).expect("left golden"),
            std::fs::read(dir.join(format!("{name}-right.bin"))).expect("right golden"),
        )
    };

    let mut state = ControllerState::new(project, path);
    state.page = Page::Scene;
    state.scene = 1;
    state.pattern = 0;
    let screen = state.screen_state();
    assert_eq!(screen.page, Page::Scene);
    assert_eq!(
        screen.keys,
        vec!["ALL", "DUPL", "DELETE", "", "", "", "BANK-", "BANK+"]
    );
    assert!(screen.tiles.as_ref().expect("scene tiles")[1].selected);
    assert_eq!((render_screen_bytes(&state)), golden("scene"));

    state.page = Page::Song;
    state.scene = 0;
    state.song_index = 1;
    let screen = state.screen_state();
    assert_eq!(screen.keys[0], "INSERT");
    assert_eq!(screen.keys[7], "CLIPS");
    assert_eq!(screen.fields[0].as_ref().unwrap().value, "2");
    let utility = screen.utility.as_ref().expect("song utility");
    assert_eq!(utility.header, "SONG A:01");
    assert_eq!(utility.body, vec!["3 SCENES", "POS 2 SCENE 2", "STOP SONG"]);
    assert_eq!(render_screen_bytes(&state), golden("song"));

    state.page = Page::ClipArranger;
    state.arranger_group = 0;
    state.arranger_id = Some("0c477fc4f8af47b7bc4661a7703de29f".to_owned());
    state.arranger_cursor = 96;
    state.arranger_field = 2;
    state.message.clear();
    let screen = state.screen_state();
    let clip = screen.clip_arranger.as_ref().expect("clip arranger view");
    assert_eq!(clip.first, 0.0);
    assert_eq!(clip.last, 1536.0);
    assert_eq!(clip.cursor, 96.0);
    assert_eq!(clip.selected.as_ref().unwrap().links, 1);
    assert_eq!(clip.rows[1].value, "1/1");
    assert_eq!(render_screen_bytes(&state), golden("clip-arranger"));
}

#[test]
fn scene_duplicate_clear_pattern_slot_length_and_bank_mutations() {
    use serde_json::json;
    let (mut project, path) = scene_song_clip_project();
    project.groups[0].patterns[0][0][0] = true;
    project.groups[0].patterns[1][0][4] = true;
    project.groups[0].patterns[2][0][8] = true;
    project.scenes[0][0] = Some(0);
    project.scenes[1][0] = Some(1);
    project.scene_lengths = Some(json!({"0": 48}));
    let project = with_top_extra(project, "keep_top", json!("scene-marker"));
    let mut session = session_with(project, path);
    let mut audio = FakeAudio::default();

    session
        .handle_event(button("SCENE"), &mut audio)
        .expect("scene");
    assert_eq!(session.state().page, Page::Scene);
    // Duplicate scene 0 through the confirm flow.
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("duplicate prompt");
    assert_eq!(session.state().page, Page::Confirm);
    assert_eq!(
        session.state().confirmation.as_ref().unwrap().prompt,
        "DUPLICATE SCENE?"
    );
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("duplicate confirm");
    assert_eq!(session.state().page, Page::Scene);
    assert_eq!(session.state().scene, 1);
    assert_eq!(session.state().project.scenes[1][0], Some(0));
    assert_eq!(session.state().project.scenes[2][0], Some(1));
    assert_eq!(session.state().project.scenes[3][0], None);
    assert!(session.state().project.scenes.len() >= 32);
    assert_eq!(session.state().project.song, Some(vec![0, 2, 0]));
    assert_eq!(
        session.state().project.scene_created,
        Some(json!([0, 2, 1]))
    );
    assert_eq!(
        session.state().project.scene_lengths,
        Some(json!({"0": 48, "1": 48}))
    );
    assert_eq!(
        serde_json::to_value(&session.state().project)
            .unwrap()
            .get("keep_top"),
        Some(&json!("scene-marker"))
    );
    let expected = machinista_seq::compile(&session.state().project, TransportMode::Scenes, 1)
        .expect("scene 1 plan");
    assert_eq!(audio.plans.last().expect("plan swap").lanes, expected.lanes);
    assert!(session.state().dirty);

    // Clear scene 1 through confirm, swap plan, then undo restores it.
    session
        .handle_event(button("DISPLAY 3"), &mut audio)
        .expect("clear prompt");
    assert_eq!(
        session.state().confirmation.as_ref().unwrap().prompt,
        "CLEAR SCENE CLIPS?"
    );
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("clear confirm");
    assert_eq!(session.state().project.scenes[1][0], None);
    assert_eq!(session.state().project.scenes[1][1], None);
    assert_eq!(session.state().message, "SCENE CLIPS CLEARED");
    let cleared = machinista_seq::compile(&session.state().project, TransportMode::Scenes, 1)
        .expect("cleared plan");
    assert!(cleared.lanes.is_empty());
    assert_eq!(
        audio.plans.last().expect("cleared plan swap").lanes,
        cleared.lanes
    );
    assert!(session.state_mut().undo());
    assert_eq!(session.state().project.scenes[1][0], Some(0));
    assert!(session.state().plan_dirty || session.state().dirty);
    session
        .handle_event(release("SCENE"), &mut audio)
        .expect("leave scene");

    // Choose a pattern for group B in scene 1 via PATTERN + pad.
    session
        .handle_event(
            ControlEvent::Button {
                control: BUTTONS
                    .iter()
                    .position(|candidate| *candidate == "GROUP B")
                    .unwrap() as u16,
                pressed: true,
            },
            &mut audio,
        )
        .expect("group b");
    assert_eq!(session.state().group, 1);
    session
        .handle_event(button("PATTERN"), &mut audio)
        .expect("pattern view");
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 2,
                pressure: 500,
            },
            &mut audio,
        )
        .expect("choose pattern 2");
    assert_eq!(session.state().project.scenes[1][1], Some(2));
    assert_eq!(session.state().pattern, 2);
    assert_eq!(session.state().message, "SCENE PATTERN SET");
    assert_eq!(session.state().project.groups[1].patterns.len(), 16);
    let chosen = machinista_seq::compile(&session.state().project, TransportMode::Scenes, 1)
        .expect("chosen plan");
    assert!(
        chosen
            .lanes
            .iter()
            .any(|lane| lane.group == 1 && lane.pattern == 2)
    );
    session
        .handle_event(release("PATTERN"), &mut audio)
        .expect("leave pattern");

    // Empty slot: clearing the group slot removes that lane from the compile.
    assert!(session.state_mut().set_scene_slot(1, None));
    assert_eq!(session.state().project.scenes[1][1], None);
    session.state_mut().plan_dirty = true;
    session
        .handle_event(button("TEMPO"), &mut audio)
        .expect("flush plan");
    let without_b = machinista_seq::compile(&session.state().project, TransportMode::Scenes, 1)
        .expect("without b");
    assert!(!without_b.lanes.iter().any(|lane| lane.group == 1));
    // Invalid indices/targets reject without mutation.
    let before = serde_json::to_value(&session.state().project).unwrap();
    assert!(!session.state_mut().select_scene(9999));
    assert!(!session.state_mut().select_scene_pattern(9999));
    assert!(!session.state_mut().set_scene_slot(1, Some(999)));
    assert!(!session.state_mut().set_scene_slot(99, None));
    assert_eq!(
        serde_json::to_value(&session.state().project).unwrap(),
        before
    );

    // Master encoder changes scene length (coarse 16 steps; shift fine 1 step).
    session
        .handle_event(button("SCENE"), &mut audio)
        .expect("scene again");
    session.state_mut().scene = 1;
    session
        .handle_event(encoder(0, 1), &mut audio)
        .expect("scene length");
    assert_eq!(
        session
            .state()
            .project
            .scene_lengths
            .as_ref()
            .unwrap()
            .get("1"),
        Some(&json!(64))
    );
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(encoder(0, 1), &mut audio)
        .expect("fine scene length");
    assert_eq!(
        session
            .state()
            .project
            .scene_lengths
            .as_ref()
            .unwrap()
            .get("1"),
        Some(&json!(65))
    );
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    let snapshot = session.snapshot();
    assert_eq!(snapshot.fields[0].as_ref().unwrap().label, "SCENE");
    // Scene bank paging extends banks and moves the tile labels.
    session
        .handle_event(button("DISPLAY 8"), &mut audio)
        .expect("scene bank");
    assert_eq!(session.state().scene_bank, 1);
    assert!(session.state().project.scenes.len() >= 32);
    let tiles = session.snapshot().tiles.expect("tiles");
    assert_eq!(tiles[0].label, "17");
    session
        .handle_event(release("SCENE"), &mut audio)
        .expect("leave scene 2");

    // Undo restores the scene length change as well.
    assert!(session.state_mut().undo());
    assert_eq!(
        session
            .state()
            .project
            .scene_lengths
            .as_ref()
            .unwrap()
            .get("1"),
        Some(&json!(64))
    );
}

#[test]
fn song_order_editing_plays_via_song_compile_and_tracks_playhead() {
    let (mut project, path) = scene_song_clip_project();
    project.groups[0].patterns[0][0][0] = true;
    project.groups[0].patterns[1][0][4] = true;
    project.groups[0].pattern_lengths = Some(BTreeMap::from([("0".to_owned(), 32usize)]));
    project.scenes[0][0] = Some(0);
    project.scenes[1][0] = Some(1);
    let mut session = session_with(project, path);
    let mut audio = FakeAudio::default();

    session
        .handle_event(button("SCENE"), &mut audio)
        .expect("scene");
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("open song");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    assert_eq!(session.state().page, Page::Song);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.arrangement.as_ref().unwrap().song, vec![0, 1, 0]);
    assert_eq!(snapshot.arrangement.as_ref().unwrap().index, 0);
    assert_eq!(snapshot.fields[0].as_ref().unwrap().label, "SELECT");
    assert_eq!(snapshot.fields[0].as_ref().unwrap().value, "1");
    let utility = snapshot.utility.as_ref().expect("song utility");
    assert_eq!(utility.body[0], "3 SCENES");
    assert_eq!(utility.body[1], "POS 1 SCENE 1");
    assert_eq!(utility.body[2], "STOP SONG");

    // Master encoder selects song entries.
    session
        .handle_event(encoder(0, 1), &mut audio)
        .expect("select next");
    assert_eq!(session.state().song_index, 1);
    assert_eq!(session.state().song_bar, 1);

    // INSERT appends after the selected entry; SHIFT+INSERT inserts before it.
    session.state_mut().scene = 1;
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("DISPLAY 1"), &mut audio)
        .expect("insert before");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    assert_eq!(session.state().project.song, Some(vec![0, 1, 1, 0]));
    assert_eq!(session.state().song_index, 1);
    session
        .handle_event(button("DISPLAY 1"), &mut audio)
        .expect("insert after");
    assert_eq!(session.state().project.song, Some(vec![0, 1, 1, 1, 0]));
    assert_eq!(session.state().song_index, 2);
    assert!(session.state().dirty);

    // Delete the selected entry after confirm.
    session
        .handle_event(button("DISPLAY 3"), &mut audio)
        .expect("remove prompt");
    assert_eq!(session.state().page, Page::Confirm);
    assert_eq!(
        session.state().confirmation.as_ref().unwrap().prompt,
        "REMOVE SONG ENTRY?"
    );
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("remove confirm");
    assert_eq!(session.state().project.song, Some(vec![0, 1, 1, 0]));
    assert_eq!(session.state().page, Page::Song);
    let before = serde_json::to_value(&session.state().project).unwrap();
    assert!(!session.state_mut().song_remove(99));
    assert_eq!(
        serde_json::to_value(&session.state().project).unwrap(),
        before
    );

    // SHIFT + master/E8 moves the selected song entry and rejects boundary moves.
    session.state_mut().song_index = 0;
    session.state_mut().song_bar = 0;
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(encoder(0, 1), &mut audio)
        .expect("move down");
    assert_eq!(session.state().project.song, Some(vec![1, 0, 1, 0]));
    assert_eq!(session.state().song_index, 1);
    session
        .handle_event(encoder(0, -1), &mut audio)
        .expect("move back");
    assert_eq!(session.state().project.song, Some(vec![0, 1, 1, 0]));
    assert_eq!(session.state().song_index, 0);
    let before = serde_json::to_value(&session.state().project).unwrap();
    session
        .handle_event(encoder(0, -1), &mut audio)
        .expect("boundary move");
    assert_eq!(
        serde_json::to_value(&session.state().project).unwrap(),
        before
    );
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");

    // PLAY compiles the song timeline and swaps it through the plan ring.
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("play song");
    assert!(session.state().song_playing);
    assert!(session.state().playing);
    assert_eq!(session.mode(), TransportMode::Song);
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Restart));
    let song_plan = machinista_seq::compile(&session.state().project, TransportMode::Song, 0)
        .expect("song compile");
    let sent = audio.plans.last().expect("song plan swapped");
    assert_eq!(sent.mode, TransportMode::Song);
    assert_eq!(sent.total_ticks, song_plan.total_ticks);
    assert_eq!(sent.total_ticks, Some(4.0 * 768.0));
    assert_eq!(sent.lanes, song_plan.lanes);
    assert_eq!(
        session.snapshot().utility.as_ref().unwrap().body[2],
        "PLAY SONG"
    );

    // Engine status advances the song bar and active scene.
    let status = SeqStatus {
        tick: 800.0,
        playing: true,
        count_in: false,
        ..SeqStatus::default()
    };
    audio.status = status;
    session.sync_status(status);
    assert_eq!(session.state().song_bar, 1);
    assert_eq!(session.state().scene, 1);
    assert_eq!(session.state().pattern, 1);
    let arrangement = session.snapshot().arrangement.expect("arrangement");
    assert_eq!(arrangement.play, Some(1));

    // Stop toggles playback and sends Stop.
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("stop song");
    assert!(!session.state().song_playing);
    assert_eq!(audio.commands.last(), Some(&AudioCommand::Stop));

    // Reordered song recompiles a different total/lane order on next play.
    session.state_mut().project.song = Some(vec![1, 0]);
    session.state_mut().song_index = 0;
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("play reordered");
    let ordered = machinista_seq::compile(&session.state().project, TransportMode::Song, 0)
        .expect("ordered compile");
    let sent = audio.plans.last().expect("reordered plan");
    assert_eq!(sent.lanes, ordered.lanes);
    assert_eq!(sent.total_ticks, Some(2.0 * 768.0));
    assert!(sent.lanes.iter().any(|lane| lane.pattern == 1));
}

#[test]
fn clip_arranger_edits_bounds_from_song_and_save_reload_with_oracle_validation() {
    use serde_json::json;
    let temp = tempfile::tempdir().expect("temp");
    let projects = temp.path().join("projects");
    std::fs::create_dir_all(&projects).expect("projects");
    let path = projects.join("current.json");
    let (mut project, _) = scene_song_clip_project();
    project.name = "CLIP FIXTURE".to_owned();
    project.tempo = serde_json::Number::from(120);
    project.groups[0].patterns[0][0][0] = true;
    project.groups[0].patterns[1][0][4] = true;
    project.groups[1].patterns[0][0][1] = true;
    project.scenes[0] = vec![Some(0); 8];
    project.scenes[1][0] = Some(1);
    project.scenes[1][1] = Some(0);
    project.scene_lengths = Some(json!({"0": 32, "1": 32}));
    project.song = Some(vec![0, 1]);
    project.arrangement = Some(machinista_core::Arrangement {
        mode: Some("CLIPS".to_owned()),
        clips: Some(vec![
            machinista_core::Clip {
                id: "0c477fc4f8af47b7bc4661a7703de29f".to_owned(),
                group: 0,
                pattern: 0,
                start: 0,
                length: 384,
                offset: 0,
                extra: serde_json::Map::from_iter([("keep_clip".to_owned(), json!(7))]),
            },
            machinista_core::Clip {
                id: "dfdb9b0e0bbe4a40bd6984089934d131".to_owned(),
                group: 1,
                pattern: 0,
                start: 384,
                length: 384,
                offset: 0,
                extra: serde_json::Map::new(),
            },
            machinista_core::Clip {
                id: "11111111111111111111111111111111".to_owned(),
                group: 0,
                pattern: 0,
                start: 384,
                length: 192,
                offset: 0,
                extra: serde_json::Map::new(),
            },
        ]),
        extra: serde_json::Map::from_iter([("keep_arrangement".to_owned(), json!("arr"))]),
    });
    let project = with_top_extra(project, "keep_clip_project", json!("project"));
    let mut session = session_with(project, path.clone());
    let mut audio = FakeAudio::default();

    session
        .handle_event(button("SCENE"), &mut audio)
        .expect("scene");
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("song");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    session
        .handle_event(button("DISPLAY 8"), &mut audio)
        .expect("open clips");
    assert_eq!(session.state().page, Page::ClipArranger);
    assert_eq!(session.state().arranger_group, 0);
    assert_eq!(
        session.state().arranger_id.as_deref(),
        Some("0c477fc4f8af47b7bc4661a7703de29f")
    );
    let snapshot = session.snapshot();
    assert_eq!(snapshot.active_right, vec![1]);
    let clip_view = snapshot.clip_arranger.as_ref().expect("clip view");
    assert_eq!(clip_view.selected.as_ref().unwrap().group, 0);
    assert_eq!(clip_view.rows[2].value, "1:1:1");
    assert_eq!(clip_view.rows[3].value, "1 BAR");

    // E1 selects groups and clears selection when no clip is at the cursor.
    session
        .handle_event(encoder(1, 1), &mut audio)
        .expect("group b");
    assert_eq!(session.state().arranger_group, 1);
    assert!(session.state().arranger_id.is_none());
    assert_eq!(session.snapshot().fields[0].as_ref().unwrap().value, "B");
    session
        .handle_event(encoder(1, -1), &mut audio)
        .expect("group a");
    assert_eq!(session.state().arranger_group, 0);
    assert_eq!(
        session.state().arranger_id.as_deref(),
        Some("0c477fc4f8af47b7bc4661a7703de29f")
    );

    // E2 (and the master encoder) select clips in the group; cursor follows.
    session
        .handle_event(encoder(2, 1), &mut audio)
        .expect("next clip");
    assert_eq!(
        session.state().arranger_id.as_deref(),
        Some("11111111111111111111111111111111")
    );
    assert_eq!(session.state().arranger_cursor, 384);
    session
        .handle_event(encoder(0, -1), &mut audio)
        .expect("previous clip");
    assert_eq!(
        session.state().arranger_id.as_deref(),
        Some("0c477fc4f8af47b7bc4661a7703de29f")
    );
    assert_eq!(session.state().arranger_cursor, 0);

    // E4 length clamps to the 24-tick minimum.
    session
        .handle_event(encoder(4, -1), &mut audio)
        .expect("length min");
    let clip = session.state().selected_clip().unwrap();
    assert_eq!(clip.length, 24);

    // E3 start: coarse move onto the next clip is rejected without mutation.
    let before = serde_json::to_value(&session.state().project).unwrap();
    session
        .handle_event(encoder(3, 1), &mut audio)
        .expect("overlap start");
    assert_eq!(
        serde_json::to_value(&session.state().project).unwrap(),
        before
    );
    assert!(session.state().message.to_uppercase().contains("OVERLAP"));
    // SHIFT fine steps move start by 24 ticks and swap the clips plan.
    session.state_mut().message.clear();
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(encoder(3, 1), &mut audio)
        .expect("fine start");
    session
        .handle_event(encoder(4, 1), &mut audio)
        .expect("fine length");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    let selected = session.state().selected_clip().expect("selected");
    assert_eq!(selected.start, 24);
    assert_eq!(selected.length, 48);
    let plan = audio.plans.last().expect("clips plan");
    let expected = machinista_seq::compile(&session.state().project, TransportMode::Clips, 0)
        .expect("clips compile");
    assert_eq!(plan.lanes, expected.lanes);
    assert_eq!(plan.lanes[0].start, 24.0);

    // Moving back to 0 and switching pattern recompiles the clip lane.
    session
        .handle_event(encoder(3, -1), &mut audio)
        .expect("start 0");
    session
        .handle_event(encoder(5, 1), &mut audio)
        .expect("pattern 2");
    let clip = session.state().selected_clip().unwrap();
    assert_eq!(clip.start, 0);
    assert_eq!(clip.pattern, 1);
    let plan = audio.plans.last().expect("pattern plan");
    let expected = machinista_seq::compile(&session.state().project, TransportMode::Clips, 0)
        .expect("clips pattern compile");
    assert_eq!(plan.lanes, expected.lanes);
    assert!(plan.lanes.iter().any(|lane| lane.pattern == 1));

    // E6 offset clamps to the pattern tick range and accepts SHIFT fine steps.
    session
        .handle_event(encoder(6, 1), &mut audio)
        .expect("offset");
    assert_eq!(session.state().selected_clip().unwrap().offset, 384);
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(encoder(6, 1), &mut audio)
        .expect("fine offset");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    assert_eq!(session.state().selected_clip().unwrap().offset, 408);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.fields[5].as_ref().unwrap().value, "2:1:2");
    // E7 grid and E8 zoom cycle through the documented values.
    session
        .handle_event(encoder(7, -1), &mut audio)
        .expect("grid");
    assert_eq!(session.state().arranger_grid, 192);
    assert_eq!(session.snapshot().fields[6].as_ref().unwrap().value, "1/2");
    session
        .handle_event(encoder(8, 1), &mut audio)
        .expect("zoom");
    assert_eq!(session.state().arranger_zoom, 3072);
    assert_eq!(
        session.snapshot().fields[7].as_ref().unwrap().value,
        "8 BAR"
    );

    // Cursor movement via master left/right moves in grid steps and disables follow.
    session
        .handle_event(button("MASTER RIGHT"), &mut audio)
        .expect("cursor right");
    assert_eq!(session.state().arranger_cursor, 192);
    assert!(!session.state().arranger_follow);
    session
        .handle_event(release("MASTER RIGHT"), &mut audio)
        .expect("cursor right up");

    // ADD at the end, duplicate, then delete through confirm.
    session.state_mut().arranger_cursor = 1536;
    let count = session.state().arrangement_clips().len();
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("add clip");
    assert_eq!(session.state().arrangement_clips().len(), count + 1);
    let added_id = session.state().arranger_id.clone().expect("new id");
    assert_eq!(session.state().selected_clip().unwrap().start, 1536);
    session
        .handle_event(button("DISPLAY 3"), &mut audio)
        .expect("duplicate clip");
    let duplicated = session.state().selected_clip().expect("id");
    let duplicated_id = duplicated.id.clone();
    assert!(duplicated.start >= 1536 + duplicated.length);
    session
        .handle_event(button("DISPLAY 4"), &mut audio)
        .expect("delete prompt");
    assert_eq!(session.state().page, Page::Confirm);
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("delete confirm");
    assert_eq!(session.state().page, Page::ClipArranger);
    assert!(session.state().arranger_id.is_none());
    assert!(
        session
            .state()
            .arrangement_clips()
            .iter()
            .all(|clip| clip.id != duplicated_id)
    );
    assert!(
        session
            .state()
            .arrangement_clips()
            .iter()
            .any(|clip| clip.id == added_id)
    );

    // FROM SONG replaces with empty/song clips: first clear to test direct copy.
    session
        .state_mut()
        .project
        .arrangement
        .as_mut()
        .unwrap()
        .clips = Some(Vec::new());
    session
        .handle_event(button("DISPLAY 8"), &mut audio)
        .expect("from song");
    let clips = session.state().arrangement_clips();
    assert_eq!(clips.len(), 10); // scene 0 has 8 groups, scene 1 has 2
    let span = 32 * 24;
    assert!(
        clips
            .iter()
            .any(|clip| clip.start == span && clip.group == 0)
    );
    assert!(
        clips
            .iter()
            .any(|clip| clip.start == span && clip.group == 1)
    );
    assert!(clips.iter().all(|clip| clip.length == span));
    assert_eq!(clips.iter().map(|c| c.id.len()).min(), Some(32));

    // Save/reload preserves arrangement, clip/arrangement/project unknown fields.
    let snapshot_project = session.state().project.clone();
    snapshot_project.save(&path).expect("save");
    let reloaded = ProjectDocument::load(&path).expect("reload");
    reloaded.validate("reloaded").expect("valid");
    assert_eq!(
        reloaded
            .arrangement
            .as_ref()
            .unwrap()
            .extra
            .get("keep_arrangement"),
        Some(&json!("arr"))
    );
    assert_eq!(
        serde_json::to_value(&reloaded)
            .unwrap()
            .get("keep_clip_project"),
        Some(&json!("project"))
    );
    assert_eq!(
        reloaded
            .arrangement
            .as_ref()
            .unwrap()
            .clips
            .as_ref()
            .unwrap()
            .len(),
        clips.len()
    );
    // The original Python validate_project accepts the saved file when available.
    let oracle = PathBuf::from(
        std::env::var("MACHINISTA_ORACLE")
            .unwrap_or_else(|_| "/home/riban/Apps/machinista".to_owned()),
    );
    if oracle.join("app/model.py").is_file() {
        let script = "import json,sys\nsys.path.insert(0, sys.argv[1])\nfrom app.model import validate_project\nvalidate_project(json.load(open(sys.argv[2])))\n";
        let python = if oracle.join(".venv/bin/python").is_file() {
            oracle.join(".venv/bin/python")
        } else {
            PathBuf::from("python3")
        };
        let output = std::process::Command::new(python)
            .arg("-c")
            .arg(script)
            .arg(&oracle)
            .arg(&path)
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .output()
            .expect("run oracle validator");
        assert!(
            output.status.success(),
            "oracle validate_project failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn project_screen_saved_and_error_frames_match_the_original_goldens() {
    let temp = tempfile::tempdir().expect("temp");
    let projects = temp.path().join("projects");
    std::fs::create_dir_all(&projects).expect("projects");
    let (project, _) = scene_song_clip_project();
    let state = ControllerState::new(project, projects.join("current.json"))
        .with_library(machinista_core::Library::new(temp.path()));
    let mut state = state;
    state.page = Page::Project;
    state.tick = 96.0;
    state.dirty = true;
    state.message = "PROJECT SAVED".to_owned();
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/controller");
    let expected_left = std::fs::read(dir.join("project-saved-left.bin")).expect("left golden");
    let expected_right = std::fs::read(dir.join("project-saved-right.bin")).expect("right golden");
    let (left, right) = render_screen_bytes(&state);
    assert_eq!(left, expected_left);
    assert_eq!(right, expected_right);
    let screen = state.screen_state();
    assert_eq!(screen.keys[0], "SAVE");
    assert_eq!(screen.keys[1], "LOAD");
    assert_eq!(screen.keys[2], "MANAGE");
    let utility = screen.utility.as_ref().expect("project utility");
    assert_eq!(utility.header, "PROJECT A:01");
    assert_eq!(
        utility.body,
        vec!["CORE FIXTURE", "UNSAVED", "0 PROJECT FILES"]
    );
    assert_eq!(utility.footer, "PROJECT SAVED");
    state.message = "AUTOSAVE FAILED".to_owned();
    let expected_left = std::fs::read(dir.join("project-error-left.bin")).expect("left golden");
    let expected_right = std::fs::read(dir.join("project-error-right.bin")).expect("right golden");
    let (left, right) = render_screen_bytes(&state);
    assert_eq!(left, expected_left);
    assert_eq!(right, expected_right);
    // Saved state and project-file count appear on the utility body.
    state.dirty = false;
    state.message = "PROJECT SAVED".to_owned();
    std::fs::write(projects.join("PROJECT-0001.json"), "{}").expect("named project");
    let utility = state.screen_state().utility.expect("utility");
    assert_eq!(utility.body[1], "SAVED");
    assert_eq!(utility.body[2], "1 PROJECT FILES");
}

#[test]
fn project_save_shift_all_failure_injection_undo_and_validation() {
    use serde_json::json;
    let temp = tempfile::tempdir().expect("temp");
    let projects = temp.path().join("projects");
    std::fs::create_dir_all(&projects).expect("projects");
    let path = projects.join("current.json");
    let (project, _) = scene_song_clip_project();
    let mut project = project;
    project.name = "SAVE FIXTURE".to_owned();
    let project = with_top_extra(project, "keep_top", json!("save-marker"));
    project.save(&path).expect("initial save");
    let old_bytes = std::fs::read(&path).expect("old bytes");
    let state = ControllerState::new(project, path.clone())
        .with_library(machinista_core::Library::new(temp.path()));
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();

    // Controller edit: toggle step 0 for pad 0 on STEP (dirty + undo snapshot).
    session
        .handle_event(button("STEP"), &mut audio)
        .expect("step");
    session
        .handle_event(
            ControlEvent::PadOn {
                slot: 0,
                pressure: 700,
            },
            &mut audio,
        )
        .expect("step pad");
    session
        .handle_event(ControlEvent::PadOff { slot: 0, peak: 700 }, &mut audio)
        .expect("step release");
    assert!(session.state().dirty);
    assert!(!session.state().undo_stack.is_empty());
    assert!(session.state().all_events().contains_key(&(0, 0)));

    // Failure injection: the sibling temp path is a directory, so atomic save fails.
    let blocker = projects.join("current.json.tmp");
    std::fs::create_dir_all(&blocker).expect("blocker");
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("ALL"), &mut audio)
        .expect("save fails");
    assert_eq!(session.state().message, "SAVE FAILED");
    assert!(session.state().dirty);
    assert_eq!(std::fs::read(&path).expect("old bytes"), old_bytes);
    assert!(!session.state().undo_stack.is_empty());
    assert!(session.state().all_events().contains_key(&(0, 0)));
    session
        .handle_event(release("ALL"), &mut audio)
        .expect("all up");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    // Undo still works after the failed save; redo restores the edit.
    assert!(session.state_mut().undo());
    assert!(session.state().all_events().is_empty());
    assert!(session.state_mut().redo());
    assert!(session.state().all_events().contains_key(&(0, 0)));

    // Successful SHIFT+ALL save writes atomically, clears history and removes autosave.
    std::fs::remove_dir(&blocker).expect("remove blocker");
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("ALL"), &mut audio)
        .expect("save");
    assert_eq!(session.state().message, "PROJECT SAVED");
    assert!(!session.state().dirty);
    assert!(session.state().undo_stack.is_empty());
    assert!(session.state().redo_stack.is_empty());
    session
        .handle_event(release("ALL"), &mut audio)
        .expect("all up");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    let saved_text = std::fs::read_to_string(&path).expect("saved file");
    let reloaded = ProjectDocument::from_json(&saved_text, "saved").expect("valid saved");
    assert_eq!(reloaded, session.state().project);
    assert_eq!(
        serde_json::to_value(&reloaded).unwrap().get("keep_top"),
        Some(&json!("save-marker"))
    );
    assert!(
        !machinista_app::controller::persist::autosave_path(&path, &session.state().project)
            .exists()
    );

    // Python oracle read-back accepts the controller-saved project when available.
    let oracle = PathBuf::from(
        std::env::var("MACHINISTA_ORACLE")
            .unwrap_or_else(|_| "/home/riban/Apps/machinista".to_owned()),
    );
    if oracle.join("app/model.py").is_file() {
        let script = "import json,sys\nsys.path.insert(0, sys.argv[1])\nfrom app.model import validate_project\nvalidate_project(json.load(open(sys.argv[2])))\n";
        let python = if oracle.join(".venv/bin/python").is_file() {
            oracle.join(".venv/bin/python")
        } else {
            PathBuf::from("python3")
        };
        let output = std::process::Command::new(python)
            .arg("-c")
            .arg(script)
            .arg(&oracle)
            .arg(&path)
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .output()
            .expect("run oracle validator");
        assert!(
            output.status.success(),
            "oracle validate_project failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    // Invalid in-memory model refuses to save and leaves the file intact/dirty.
    let saved_bytes = std::fs::read(&path).expect("saved bytes");
    session.state_mut().project.name.clear();
    session.state_mut().dirty = true;
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("ALL"), &mut audio)
        .expect("invalid save");
    assert_eq!(session.state().message, "PROJECT INVALID");
    assert!(session.state().dirty);
    assert_eq!(std::fs::read(&path).expect("still intact"), saved_bytes);
    session
        .handle_event(release("ALL"), &mut audio)
        .expect("all up");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    session.state_mut().project.name = "SAVE FIXTURE".to_owned();
    assert!(session.save_project());
    assert_eq!(session.state().message, "PROJECT SAVED");
    assert!(!session.state().dirty);
}

#[test]
fn autosave_recovery_failure_reload_and_project_screen_flow() {
    use serde_json::json;
    let temp = tempfile::tempdir().expect("temp");
    let projects = temp.path().join("projects");
    std::fs::create_dir_all(&projects).expect("projects");
    let path = projects.join("current.json");
    let (project, _) = scene_song_clip_project();
    let mut project = project;
    project.name = "AUTOSAVE FIXTURE".to_owned();
    let project = with_top_extra(project, "keep_top", json!("autosave-marker"));
    project.save(&path).expect("initial save");
    let original_bytes = std::fs::read(&path).expect("original");
    let state = ControllerState::new(project.clone(), path.clone())
        .with_library(machinista_core::Library::new(temp.path()));
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();
    let mut output = FakeOutput::default();

    // Edit via controller (tempo page E1) and wait for the periodic checkpoint.
    session
        .handle_event(button("TEMPO"), &mut audio)
        .expect("tempo");
    session
        .handle_event(encoder(0, 1), &mut audio)
        .expect("tempo up");
    assert_eq!(session.state().tempo(), 121.0);
    assert!(session.state().dirty);
    session
        .service(&mut audio, &mut output, 0)
        .expect("first poll");
    let checkpoint =
        machinista_app::controller::persist::autosave_path(&path, &session.state().project);
    assert!(!checkpoint.exists());
    session
        .service(
            &mut audio,
            &mut output,
            machinista_app::controller::session::AUTOSAVE_INTERVAL_MS,
        )
        .expect("autosave poll");
    assert!(checkpoint.is_file());
    assert_eq!(
        std::fs::read(&path).expect("source unchanged"),
        original_bytes
    );
    assert!(session.state().dirty);

    // Startup load recovers the checkpoint without overwriting the source file.
    let loaded =
        machinista_app::session::load_session(&path, None, 0, 48_000).expect("load session");
    assert!(loaded.recovered);
    assert_eq!(loaded.project.tempo.as_f64(), Some(121.0));
    let state = ControllerState::new(loaded.project.clone(), path.clone())
        .with_library(machinista_core::Library::new(temp.path()))
        .with_warnings(loaded.warnings.clone())
        .with_recovered();
    assert!(state.dirty);
    assert_eq!(state.message, "AUTOSAVE RECOVERED");

    // Malformed checkpoints are ignored cleanly.
    std::fs::write(&checkpoint, "not json").expect("broken checkpoint");
    let loaded = machinista_app::session::load_session(&path, None, 0, 48_000).expect("load");
    assert!(!loaded.recovered);
    assert_eq!(loaded.project.tempo.as_f64(), Some(120.0));

    // A checkpoint whose baseline no longer matches a newer explicit save is stale.
    machinista_app::controller::persist::write_autosave(&path, &session.state().project)
        .expect("checkpoint");
    let mut newer = project.clone();
    newer.tempo = serde_json::Number::from(125);
    newer.save(&path).expect("newer save");
    let loaded = machinista_app::session::load_session(&path, None, 0, 48_000).expect("load");
    assert!(!loaded.recovered);
    assert_eq!(loaded.project.tempo.as_f64(), Some(125.0));

    // Explicit PROJECT screen SAVE updates the source and drops the checkpoint.
    let state = ControllerState::new(session.state().project.clone(), path.clone())
        .with_library(machinista_core::Library::new(temp.path()));
    let mut session = ControllerSession::new(state, TransportMode::Scenes).expect("session");
    let mut audio = FakeAudio::default();
    session.state_mut().dirty = true;
    session.state_mut().message.clear();
    // Reach PROJECT from SCENE SHIFT+F3.
    session
        .handle_event(button("SCENE"), &mut audio)
        .expect("scene");
    session
        .handle_event(button("SHIFT"), &mut audio)
        .expect("shift");
    session
        .handle_event(button("DISPLAY 3"), &mut audio)
        .expect("project");
    session
        .handle_event(release("SHIFT"), &mut audio)
        .expect("shift up");
    session
        .handle_event(release("SCENE"), &mut audio)
        .expect("scene up");
    assert_eq!(session.state().page, Page::Project);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.keys[0], "SAVE");
    let utility = snapshot.utility.as_ref().expect("utility");
    assert_eq!(utility.body[1], "UNSAVED");
    session
        .handle_event(button("DISPLAY 1"), &mut audio)
        .expect("save softkey");
    assert_eq!(session.state().message, "PROJECT SAVED");
    assert!(!session.state().dirty);
    assert!(!checkpoint.exists());
    let reloaded = ProjectDocument::load(&path).expect("saved reload");
    assert_eq!(reloaded.tempo.as_f64(), Some(121.0));
    assert_eq!(
        session.snapshot().utility.as_ref().unwrap().body[1],
        "SAVED"
    );

    // Dirty edit then LOAD asks for confirmation and reloads from disk.
    session
        .handle_event(button("TEMPO"), &mut audio)
        .expect("tempo");
    session
        .handle_event(encoder(0, 1), &mut audio)
        .expect("tempo up 2");
    assert_eq!(session.state().tempo(), 122.0);
    session.state_mut().page = Page::Project;
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("load prompt");
    assert_eq!(session.state().page, Page::Confirm);
    assert_eq!(
        session.state().confirmation.as_ref().unwrap().prompt,
        "RELOAD SAVED PROJECT?"
    );
    session
        .handle_event(button("DISPLAY 2"), &mut audio)
        .expect("reload confirm");
    assert_eq!(session.state().page, Page::Project);
    assert_eq!(session.state().message, "PROJECT LOADED");
    assert!(!session.state().dirty);
    assert_eq!(session.state().tempo(), 121.0);
    assert_eq!(audio.plans.last().expect("reloaded plan").tempo, 121.0);
    assert!(!audio.samplers.is_empty());
    assert_eq!(
        serde_json::to_value(&session.state().project)
            .unwrap()
            .get("keep_top"),
        Some(&json!("autosave-marker"))
    );
    // Missing saved project reports clearly.
    let missing_state = ControllerState::new(
        session.state().project.clone(),
        projects.join("missing.json"),
    )
    .with_library(machinista_core::Library::new(temp.path()));
    let mut missing_session =
        ControllerSession::new(missing_state, TransportMode::Scenes).expect("session");
    missing_session.state_mut().page = Page::Project;
    missing_session
        .handle_event(button("DISPLAY 2"), &mut missing_session_audio())
        .expect("load missing");
    assert_eq!(missing_session.state().message, "NO SAVED PROJECT");

    // Autosave failure is non-fatal and shows AUTOSAVE FAILED while keeping edits dirty.
    let temp_fail = tempfile::tempdir().expect("temp fail");
    let projects_fail = temp_fail.path().join("projects");
    std::fs::create_dir_all(&projects_fail).expect("projects fail");
    let path_fail = projects_fail.join("current.json");
    project.save(&path_fail).expect("save fail fixture");
    let fail_bytes = std::fs::read(&path_fail).expect("fail bytes");
    std::fs::write(projects_fail.join(".autosave"), "not a directory").expect("autosave blocker");
    let state_fail = ControllerState::new(project.clone(), path_fail.clone())
        .with_library(machinista_core::Library::new(temp_fail.path()));
    let mut session_fail =
        ControllerSession::new(state_fail, TransportMode::Scenes).expect("session fail");
    let mut audio_fail = FakeAudio::default();
    let mut output_fail = FakeOutput::default();
    session_fail
        .handle_event(button("TEMPO"), &mut audio_fail)
        .expect("tempo fail");
    session_fail
        .handle_event(encoder(0, 1), &mut audio_fail)
        .expect("tempo up fail");
    session_fail
        .service(&mut audio_fail, &mut output_fail, 0)
        .expect("poll");
    session_fail
        .service(
            &mut audio_fail,
            &mut output_fail,
            machinista_app::controller::session::AUTOSAVE_INTERVAL_MS,
        )
        .expect("autosave fail poll");
    assert_eq!(session_fail.state().message, "AUTOSAVE FAILED");
    assert!(session_fail.state().dirty);
    assert_eq!(session_fail.state().tempo(), 121.0);
    assert_eq!(std::fs::read(&path_fail).expect("intact"), fail_bytes);
}

fn missing_session_audio() -> FakeAudio {
    FakeAudio::default()
}

#[test]
fn startup_load_reports_missing_samples_and_recovers_missing_project_autosave() {
    use serde_json::json;
    let temp = tempfile::tempdir().expect("temp");
    let projects = temp.path().join("projects");
    std::fs::create_dir_all(&projects).expect("projects");
    let path = projects.join("current.json");
    let (mut project, _) = scene_song_clip_project();
    project.name = "MISSING SAMPLE FIXTURE".to_owned();
    project.groups[0].pads[0].sample =
        Some(serde_json::Value::String("does-not-exist.wav".to_owned()));
    project.save(&path).expect("save");
    let loaded = machinista_app::session::load_session(&path, None, 0, 48_000).expect("load");
    assert!(!loaded.warnings.is_empty());
    assert_eq!(loaded.project.name, "MISSING SAMPLE FIXTURE");
    let state = ControllerState::new(loaded.project.clone(), path.clone())
        .with_library(machinista_core::Library::new(temp.path()))
        .with_warnings(loaded.warnings.clone());
    assert_eq!(state.message, "MISSING SAMPLES");
    assert!(!state.warnings.is_empty());

    // Missing default project: load_run_session reports a new project clearly.
    let config = machinista_core::Config::default();
    let xdg = machinista_core::Xdg::resolve(
        Some(temp.path().join("config")),
        Some(temp.path().join("state")),
        Some(temp.path().join("cache")),
        Some(temp.path().join("home")),
    )
    .expect("xdg");
    let empty_root = temp.path().join("empty-library");
    let session =
        machinista_app::run::load_run_session(&config, &xdg, Some(&empty_root), None, 48_000)
            .expect("new project session");
    assert!(session.new_project);
    assert!(!session.recovered);
    assert_eq!(session.project.name, "UNTITLED");
    assert_eq!(session.warnings.len(), 0);

    // A checkpoint for a missing current project recovers at startup.
    let missing_path = empty_root.join("projects/current.json");
    let checkpoint_project = with_top_extra(project.clone(), "recover_marker", json!("saved"));
    machinista_app::controller::persist::write_autosave(&missing_path, &checkpoint_project)
        .expect("write checkpoint for missing current");
    let session =
        machinista_app::run::load_run_session(&config, &xdg, Some(&empty_root), None, 48_000)
            .expect("recovered session");
    assert!(session.recovered);
    assert!(!session.new_project);
    assert_eq!(session.project.name, "MISSING SAMPLE FIXTURE");
    assert!(
        session
            .warnings
            .iter()
            .any(|warning| warning.contains("does-not-exist.wav"))
    );
}
