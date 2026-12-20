//! The live controller session: input routing, latest-wins display/LED stages and hotplug state.
//!
//! The audio callback only consumes fixed-size command and plan rings; this module runs on the
//! control thread. Input events update [`ControllerState`] and enqueue audio commands through the
//! [`AudioSink`] seam, while rendering/output stages are driven by bounded latest-wins slots so a
//! slow controller or burst of input can never block audio or grow queues without bound.

use std::sync::Arc;
use std::sync::Mutex;

use machinista_audio::{AudioCommand, MidiNote, RunningStream, Sampler, SeqStatus};
use machinista_controller::ControlEvent;
use machinista_controller::DisplayFrame;
use machinista_controller::mk2::display::Mk2DisplayEncoder;
use machinista_controller::mk2::input::button_name;
use machinista_controller::mk2::leds::LedState;
use machinista_controller::mk2::open::Mk2Hid;
use machinista_controller::mk2::screens::{Page, ScreenState, render as render_screens};
use machinista_core::{PresetDocument, PresetKind, resolve_project_asset};
use machinista_seq::{SequencePlan, TransportMode, compile};

use crate::controller::leds as led_rules;
use crate::controller::state::{ConfirmAction, ControllerState};
use crate::session::SessionError;

fn pressure_to_velocity(pressure: u16) -> u8 {
    let normalized = (f32::from(pressure) / 4_095.0).clamp(0.0, 1.0).sqrt();
    ((normalized * 127.0).round() as u8).clamp(1, 127)
}

/// Physical pads mapped to group cards A-D (top row) and E-H (bottom row).
const GROUP_PAD_ORDER: [u8; 8] = [12, 13, 14, 15, 8, 9, 10, 11];

fn slot_byte(index: usize) -> u8 {
    index as u8
}

/// Periodic autosave interval on the control thread (matches the original 60 s default).
pub const AUTOSAVE_INTERVAL_MS: u64 = 60_000;

/// The audio-side seam: real playback uses [`RunningStream`], tests use a fake.
pub trait AudioSink {
    /// Enqueue one control-thread audio command.
    fn send(&mut self, command: AudioCommand) -> Result<(), String>;
    /// Publish an immutable sequence plan to the real-time plan ring.
    fn set_plan(&mut self, plan: Arc<SequencePlan>) -> Result<(), String>;
    /// Snapshot the engine's sequencer status.
    fn seq_status(&self) -> SeqStatus;
    /// Drain notes emitted by the sequencer for MIDI output.
    fn drain_midi(&mut self) -> Vec<MidiNote>;
    /// Drop retired plans (or maintain fake state).
    fn maintain(&mut self);
    /// Output sample rate the sampler must resample to.
    fn sample_rate(&self) -> u32;
    /// Publish an immutable sampler to the real-time swap ring.
    fn set_sampler(&mut self, sampler: Arc<Sampler>) -> Result<(), String>;
}

impl AudioSink for RunningStream {
    fn send(&mut self, command: AudioCommand) -> Result<(), String> {
        RunningStream::send(self, command).map_err(|error| error.to_string())
    }

    fn set_plan(&mut self, plan: Arc<SequencePlan>) -> Result<(), String> {
        RunningStream::set_plan(self, plan).map_err(|error| error.to_string())
    }

    fn seq_status(&self) -> SeqStatus {
        RunningStream::seq_status(self)
    }

    fn drain_midi(&mut self) -> Vec<MidiNote> {
        RunningStream::drain_midi(self)
    }

    fn maintain(&mut self) {
        RunningStream::maintain(self);
    }

    fn sample_rate(&self) -> u32 {
        RunningStream::info(self).sample_rate
    }

    fn set_sampler(&mut self, sampler: Arc<Sampler>) -> Result<(), String> {
        RunningStream::set_sampler(self, sampler).map_err(|error| error.to_string())
    }
}

/// The controller output seam: the MK2 HID handle or a test fake.
pub trait ControllerOutput {
    /// Write one 49/57/32/265-byte output report.
    fn write_report(&mut self, report: &[u8]) -> Result<(), String>;
}

impl ControllerOutput for Mk2Hid {
    fn write_report(&mut self, report: &[u8]) -> Result<(), String> {
        Mk2Hid::write_report(self, report).map_err(|error| error.to_string())
    }
}

/// A bounded latest-wins slot: publishing replaces any undrained value and returns the old one.
#[derive(Debug)]
pub struct LatestSlot<T> {
    slot: Mutex<Option<T>>,
}

impl<T> Default for LatestSlot<T> {
    fn default() -> LatestSlot<T> {
        LatestSlot::new()
    }
}

impl<T> LatestSlot<T> {
    /// An empty slot.
    pub fn new() -> LatestSlot<T> {
        LatestSlot {
            slot: Mutex::new(None),
        }
    }

    /// Publish a new value, dropping/replacing an older undrained one.
    pub fn publish(&self, value: T) -> Option<T> {
        let mut guard = self
            .slot
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.replace(value)
    }

    /// Take the newest value, if any.
    pub fn take(&self) -> Option<T> {
        let mut guard = self
            .slot
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.take()
    }

    /// Clear any pending value.
    pub fn clear(&self) {
        let mut guard = self
            .slot
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *guard = None;
    }
}

/// Counters from one [`ControllerSession::service`] pass.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ServiceStats {
    /// Display frames rendered into the display-output stage (0-2).
    pub frames_rendered: usize,
    /// Display frames rendered but skipped because their pixels were unchanged (0-2).
    pub frames_skipped: usize,
    /// Display output reports written (8 per changed screen).
    pub display_reports: usize,
    /// LED updates published (0-1).
    pub led_updates: usize,
    /// LED updates compared and skipped as unchanged.
    pub led_skipped: usize,
    /// LED output reports written (0 or 3).
    pub led_reports: usize,
}

/// The live controller session.
pub struct ControllerSession {
    state: ControllerState,
    mode: TransportMode,
    plan: Arc<SequencePlan>,
    render_slot: LatestSlot<ScreenState>,
    frame_slot: LatestSlot<(DisplayFrame, DisplayFrame)>,
    led_slot: LatestSlot<LedState>,
    encoder: Mk2DisplayEncoder,
    last_snapshot: Option<ScreenState>,
    last_sent_led: Option<LedState>,
    autosave_next_ms: Option<u64>,
}

impl ControllerSession {
    /// Build a session and compile its initial sequence plan for `mode`.
    pub fn new(
        state: ControllerState,
        mode: TransportMode,
    ) -> Result<ControllerSession, SessionError> {
        let plan = Arc::new(compile(&state.project, mode, state.scene)?);
        Ok(ControllerSession::new_with_plan(state, mode, plan))
    }

    /// Build a session around an already compiled immutable plan.
    pub fn new_with_plan(
        state: ControllerState,
        mode: TransportMode,
        plan: Arc<SequencePlan>,
    ) -> ControllerSession {
        ControllerSession {
            state,
            mode,
            plan,
            render_slot: LatestSlot::new(),
            frame_slot: LatestSlot::new(),
            led_slot: LatestSlot::new(),
            encoder: Mk2DisplayEncoder::new(),
            last_snapshot: None,
            last_sent_led: None,
            autosave_next_ms: None,
        }
    }

    /// Atomically save the project to its source path, clear the autosave checkpoint and report
    /// the outcome on the controller.
    pub fn save_project(&mut self) -> bool {
        let saved = self.state.save_project().is_ok();
        if saved {
            self.autosave_next_ms = None;
        }
        saved
    }

    /// Write one autosave checkpoint now; failure stays non-fatal and reports AUTOSAVE FAILED.
    pub fn autosave_checkpoint(&mut self) -> bool {
        match crate::controller::persist::write_autosave(&self.state.path, &self.state.project) {
            Ok(_) => true,
            Err(_) => {
                self.state.message = "AUTOSAVE FAILED".to_owned();
                false
            }
        }
    }

    fn maybe_autosave(&mut self, now_ms: u64) {
        if !self.state.dirty {
            self.autosave_next_ms = None;
            return;
        }
        match self.autosave_next_ms {
            None => {
                self.autosave_next_ms = Some(now_ms.saturating_add(AUTOSAVE_INTERVAL_MS));
            }
            Some(next) if now_ms >= next => {
                self.autosave_next_ms = Some(now_ms.saturating_add(AUTOSAVE_INTERVAL_MS));
                let _ = self.autosave_checkpoint();
            }
            _ => {}
        }
    }

    /// The current controller state.
    pub fn state(&self) -> &ControllerState {
        &self.state
    }

    /// Mutable controller state for direct edits (encoders, edits, tests).
    pub fn state_mut(&mut self) -> &mut ControllerState {
        &mut self.state
    }

    /// The active transport mode.
    pub fn mode(&self) -> TransportMode {
        self.mode
    }

    /// Switch the transport mode; the next flush recompiles and swaps the plan.
    pub fn set_mode(&mut self, mode: TransportMode) {
        if self.mode != mode {
            self.mode = mode;
            self.state.plan_dirty = true;
        }
    }

    /// The active immutable sequence plan.
    pub fn plan(&self) -> Arc<SequencePlan> {
        self.plan.clone()
    }

    /// The current display snapshot built from the state.
    pub fn snapshot(&self) -> ScreenState {
        self.state.screen_state()
    }

    /// Apply an engine status snapshot without running the output stages.
    pub fn sync_status(&mut self, status: SeqStatus) {
        self.state.apply_status(status);
    }

    /// Update the transport/status fields from the engine and run one control pass.
    ///
    /// The passes are separated by the latest-wins slots:
    /// 1. state -> snapshot queue,
    /// 2. display-render stage (snapshot -> frames queue),
    /// 3. display-output stage (frames -> reports, skipping unchanged pixels),
    /// 4. LED stage (snapshot/state -> LED queue -> reports, skipping unchanged lights).
    pub fn service(
        &mut self,
        audio: &mut dyn AudioSink,
        output: &mut dyn ControllerOutput,
        now_ms: u64,
    ) -> Result<ServiceStats, SessionError> {
        let status = audio.seq_status();
        self.state.apply_status(status);
        self.maybe_autosave(now_ms);
        let snapshot = self.state.screen_state();
        if self.last_snapshot.as_ref() != Some(&snapshot) {
            self.render_slot.publish(snapshot.clone());
            self.last_snapshot = Some(snapshot.clone());
        }

        let mut stats = ServiceStats::default();

        // Display-render stage.
        if let Some(snapshot) = self.render_slot.take() {
            let frames = render_screens(&snapshot);
            self.frame_slot.publish(frames);
        }

        // LED render request uses the snapshot just rendered (or the latest queued snapshot).
        let led = led_rules::render(
            &self.state,
            self.last_snapshot.as_ref().unwrap_or(&snapshot),
            now_ms,
        );
        if self.last_sent_led.as_ref() != Some(&led) {
            self.led_slot.publish(led);
        }

        // Display-output stage.
        if let Some((left, right)) = self.frame_slot.take() {
            for (display, frame) in [(0u8, &left), (1u8, &right)] {
                stats.frames_rendered += 1;
                if let Some(reports) = self.encoder.encode(frame, display) {
                    for report in reports {
                        output.write_report(&report).map_err(SessionError::Output)?;
                        stats.display_reports += 1;
                    }
                } else {
                    stats.frames_skipped += 1;
                }
            }
        }

        // LED-output stage.
        if let Some(led_state) = self.led_slot.take() {
            if self.last_sent_led.as_ref() == Some(&led_state) {
                stats.led_skipped += 1;
            } else {
                let (mono, group, pad) = led_state.reports();
                for report in [&mono[..], &group[..], &pad[..]] {
                    output.write_report(report).map_err(SessionError::Output)?;
                    stats.led_reports += 1;
                }
                stats.led_updates += 1;
                self.last_sent_led = Some(led_state);
            }
        }
        Ok(stats)
    }

    /// Route one decoded controller event into state and audio commands.
    pub fn handle_event(
        &mut self,
        event: ControlEvent,
        audio: &mut dyn AudioSink,
    ) -> Result<(), SessionError> {
        match event {
            ControlEvent::Button { control, pressed } => {
                let name = button_name(control);
                self.handle_button(name, pressed, audio)?;
            }
            ControlEvent::PadOn { slot, pressure } => {
                if usize::from(slot) >= 16 {
                    return Ok(());
                }
                let pad_index = usize::from(slot);
                if self.state.shift
                    && matches!(
                        self.state.page,
                        Page::Pad
                            | Page::Event
                            | Page::PatternGrid
                            | Page::GridEdit
                            | Page::Step
                            | Page::Pattern
                    )
                {
                    self.state.held_pads[pad_index] = true;
                    self.handle_shift_pad(pad_index);
                } else if self.state.held_buttons.contains("ERASE")
                    && matches!(
                        self.state.page,
                        Page::Event | Page::PatternGrid | Page::GridEdit | Page::Step
                    )
                {
                    self.state.held_pads[pad_index] = true;
                    self.handle_erase_pad(pad_index);
                } else {
                    match self.state.page {
                        Page::Mute | Page::Solo => {
                            self.state.held_pads[pad_index] = true;
                            if self.state.page == Page::Mute {
                                self.state.toggle_pad_mute(pad_index);
                            } else {
                                self.state.toggle_pad_solo(pad_index);
                            }
                        }
                        Page::Scene => {
                            self.state.held_pads[pad_index] = true;
                            let scene = self.state.scene_bank * 16 + pad_index;
                            if self.state.select_scene(scene) {
                                self.state.message = format!("SCENE {:02}", scene + 1);
                            }
                        }
                        Page::Pattern => {
                            self.state.held_pads[pad_index] = true;
                            let pattern = self.state.pattern_bank * 16 + pad_index;
                            self.state.select_scene_pattern(pattern);
                        }
                        Page::Group => {
                            self.state.held_pads[pad_index] = true;
                            if let Some(position) = GROUP_PAD_ORDER
                                .iter()
                                .position(|slot| *slot == slot_byte(pad_index))
                            {
                                let index = self.state.group_bank * 8 + position;
                                self.state.select_group(index);
                            }
                        }
                        Page::Step => {
                            self.state.held_pads[pad_index] = true;
                            let velocity = if self.state.fixed_velocity {
                                self.state.velocity_value
                            } else {
                                pressure_to_velocity(pressure)
                            };
                            let cell = self.state.bank * 16 + pad_index;
                            let row = self.state.pad;
                            self.state.toggle_step_cell(row, cell, velocity);
                        }
                        Page::Event => {
                            self.state.held_pads[pad_index] = true;
                            let max = self
                                .state
                                .project
                                .groups
                                .get(self.state.group)
                                .and_then(|group| group.patterns.get(self.state.pattern))
                                .and_then(|pattern| pattern.get(self.state.pad))
                                .map(Vec::len)
                                .unwrap_or(1)
                                .saturating_sub(1);
                            self.state.event_step = (self.state.bank * 16 + pad_index).min(max);
                        }
                        Page::PatternGrid | Page::GridEdit => {
                            self.state.held_pads[pad_index] = true;
                            self.state.pad = pad_index;
                            if self.state.grid_notes {
                                self.state.grid_note = self
                                    .state
                                    .event_at(self.state.pad, self.state.grid_cursor_tick())
                                    .and_then(|event| event.note)
                                    .unwrap_or_else(|| {
                                        self.state
                                            .project
                                            .groups
                                            .get(self.state.group)
                                            .and_then(|group| group.pads.get(self.state.pad))
                                            .and_then(machinista_core::Pad::midi_note)
                                            .unwrap_or((36 + self.state.pad as u8).min(127))
                                    });
                            }
                        }
                        _ if matches!(self.state.page, Page::Pad) => {
                            self.state.pad = pad_index;
                            self.state.held_pads[pad_index] = true;
                            if self.state.pad_audible(pad_index)
                                && let Some(target) = self.state.pad_slot(slot)
                            {
                                // A new attack on a still-held pad releases the previous slot first.
                                if let Some(previous) = self.state.held_slots[pad_index] {
                                    audio
                                        .send(AudioCommand::NoteOff { slot: previous })
                                        .map_err(SessionError::AudioControl)?;
                                }
                                self.state.held_slots[pad_index] = Some(target);
                                audio
                                    .send(AudioCommand::NoteOn {
                                        slot: target,
                                        velocity: pressure,
                                    })
                                    .map_err(SessionError::AudioControl)?;
                                let recorded_velocity = if self.state.fixed_velocity {
                                    self.state.velocity_value
                                } else {
                                    pressure_to_velocity(pressure)
                                };
                                self.state.record_press_start(pad_index, recorded_velocity);
                            }
                        }
                        _ => {
                            self.state.held_pads[pad_index] = true;
                        }
                    }
                }
            }
            ControlEvent::PadOff { slot, .. } => {
                if usize::from(slot) >= 16 {
                    return Ok(());
                }
                let pad_index = usize::from(slot);
                self.state.held_pads[pad_index] = false;
                if let Some(target) = self.state.held_slots[pad_index].take() {
                    audio
                        .send(AudioCommand::NoteOff { slot: target })
                        .map_err(SessionError::AudioControl)?;
                }
                self.state.record_press_end(pad_index);
            }
            ControlEvent::Encoder { index, delta } => {
                self.handle_encoder(index, delta, audio)?;
            }
            ControlEvent::Disconnected => {
                self.release_held(audio)?;
                self.state.held_buttons.clear();
                self.state.shift = false;
                self.state.mode_origins.clear();
                self.state.page = Page::Pad;
                self.state.master_mode = None;
            }
            _ => {}
        }
        self.flush_plan(audio)?;
        self.flush_sampler(audio)
    }

    /// Route a named button edge (also used by replay tests for buttons not present on MK2).
    pub fn handle_named_button(
        &mut self,
        name: &str,
        pressed: bool,
        audio: &mut dyn AudioSink,
    ) -> Result<(), SessionError> {
        self.handle_button(name, pressed, audio)?;
        self.flush_plan(audio)?;
        self.flush_sampler(audio)
    }

    fn handle_button(
        &mut self,
        name: &str,
        pressed: bool,
        audio: &mut dyn AudioSink,
    ) -> Result<(), SessionError> {
        if pressed {
            self.state.held_buttons.insert(name.to_owned());
        } else {
            self.state.held_buttons.remove(name);
        }
        match name {
            "SHIFT" => {
                self.state.shift = pressed;
            }
            "ALL" if pressed && self.state.shift => {
                self.save_project();
            }
            "GROUP A" | "GROUP B" | "GROUP C" | "GROUP D" | "GROUP E" | "GROUP F" | "GROUP G"
            | "GROUP H" => {
                if pressed {
                    let letter = name.as_bytes()[6];
                    let index = usize::from(letter - b'A') + self.state.group_bank * 8;
                    match self.state.page {
                        Page::Mute => {
                            self.state.toggle_group_mute(index);
                        }
                        Page::Solo => {
                            self.state.toggle_group_solo(index);
                        }
                        _ => {
                            self.state.select_group(index);
                        }
                    }
                }
            }
            "GROUP" => {
                if pressed {
                    self.tap_mode("GROUP", Page::Group);
                } else {
                    self.release_mode("GROUP", Page::Group);
                }
            }
            "SCENE" => {
                if pressed {
                    self.tap_mode("SCENE", Page::Scene);
                } else {
                    self.release_mode("SCENE", Page::Scene);
                }
            }
            "PATTERN" => {
                if pressed {
                    if matches!(self.state.page, Page::PatternGrid | Page::GridEdit) {
                        self.state.grid_selected.clear();
                        self.state.mode_origins.remove("PATTERN");
                        self.state.page = Page::Pattern;
                    } else if self.state.page == Page::Pattern {
                        self.release_mode("PATTERN", Page::Pattern);
                    } else {
                        self.tap_mode("PATTERN", Page::Pattern);
                    }
                } else {
                    self.release_mode("PATTERN", Page::Pattern);
                }
            }
            "MUTE" if pressed && self.state.shift => {
                self.release_held(audio)?;
                self.state.cancel_recording();
                audio
                    .send(AudioCommand::Panic)
                    .map_err(SessionError::AudioControl)?;
                self.state.message = "CHOKE ALL NOTES".to_owned();
            }
            "MUTE" => {
                if pressed {
                    self.tap_mode("MUTE", Page::Mute);
                } else {
                    self.release_mode("MUTE", Page::Mute);
                }
            }
            "SOLO" => {
                if pressed {
                    self.tap_mode("SOLO", Page::Solo);
                } else {
                    self.release_mode("SOLO", Page::Solo);
                }
            }
            "PLAY" if pressed && self.state.shift => {
                let on = self.state.toggle_metronome();
                self.state.message = if on {
                    "METRONOME ON".to_owned()
                } else {
                    "METRONOME OFF".to_owned()
                };
            }
            "REC" if pressed && self.state.shift => {
                if self.state.count_in {
                    self.cancel_count_in(audio)?;
                } else {
                    self.start_count_in(audio)?;
                }
            }
            "PLAY" if pressed => {
                if self.state.count_in {
                    self.cancel_count_in(audio)?;
                } else {
                    let command = if self.state.playing {
                        self.state.finish_recording_take();
                        self.state.playing = false;
                        self.state.recording = false;
                        self.state.count_in_recording = false;
                        self.state.song_playing = false;
                        self.state.clip_transport = false;
                        AudioCommand::Stop
                    } else {
                        self.state.playing = true;
                        if self.state.recording {
                            self.state.ensure_record_take();
                            self.state.message = "RECORDING".to_owned();
                        }
                        AudioCommand::Play
                    };
                    audio.send(command).map_err(SessionError::AudioControl)?;
                }
            }
            "STOP" if pressed => {
                if self.state.count_in {
                    self.cancel_count_in(audio)?;
                } else {
                    self.state.playing = false;
                    self.state.count_in = false;
                    self.state.song_playing = false;
                    self.state.clip_transport = false;
                    self.state.finish_recording_take();
                    audio
                        .send(AudioCommand::Stop)
                        .map_err(SessionError::AudioControl)?;
                }
            }
            "RESTART" if pressed => {
                if self.state.count_in {
                    self.cancel_count_in(audio)?;
                } else {
                    self.state.playing = true;
                    self.state.tick = 0.0;
                    self.state.count_in = false;
                    if self.state.recording {
                        self.state.ensure_record_take();
                        self.state.message = "RECORDING".to_owned();
                    }
                    audio
                        .send(AudioCommand::Restart)
                        .map_err(SessionError::AudioControl)?;
                }
            }
            "REC" if pressed => {
                if self.state.recording {
                    self.state.finish_recording_take();
                } else {
                    self.state.recording = true;
                    self.state.count_in_recording = false;
                    self.state.message = "RECORD READY".to_owned();
                    if self.state.held_buttons.contains("ERASE") {
                        self.state.begin_replace_recording();
                    } else if self.state.playing {
                        self.state.ensure_record_take();
                        self.state.message = "RECORDING".to_owned();
                    }
                }
            }
            "CONTROL" if pressed => {
                self.state.mode_origins.clear();
                self.state.master_mode = None;
                self.state.page = Page::Pad;
            }
            "TEMPO" if pressed => {
                if self.state.master_mode.as_deref() == Some("TEMPO") {
                    self.state.master_mode = None;
                    self.state.page = self.state.mode_origins.remove("TEMPO").unwrap_or(Page::Pad);
                } else {
                    if self.state.page != Page::Tempo {
                        self.state
                            .mode_origins
                            .insert("TEMPO".to_owned(), self.state.page);
                    }
                    self.state.master_mode = Some("TEMPO".to_owned());
                    self.state.page = Page::Tempo;
                }
            }
            "GRID" if pressed => {
                if self.state.shift {
                    self.state.master_mode = None;
                    self.state.page = Page::RecordSettings;
                } else {
                    let target = Page::Tempo;
                    self.state.page = if self.state.page == target {
                        Page::Pad
                    } else {
                        target
                    };
                }
            }
            "DISPLAY 1" if pressed && self.state.page == Page::RecordSettings => {
                let on = self.state.toggle_metronome();
                self.state.message = if on {
                    "METRONOME ON".to_owned()
                } else {
                    "METRONOME OFF".to_owned()
                };
            }
            "DISPLAY 2" if pressed && self.state.page == Page::RecordSettings => {
                if self.state.count_in {
                    self.cancel_count_in(audio)?;
                } else {
                    self.start_count_in(audio)?;
                }
            }
            "DISPLAY 3" if pressed && self.state.page == Page::RecordSettings => {
                self.state.page = Page::Pad;
                self.state.message.clear();
            }
            "DISPLAY 4" if pressed && self.state.page == Page::Tempo => {
                self.state.master_mode = None;
                self.state.page = self.state.mode_origins.remove("TEMPO").unwrap_or(Page::Pad);
            }
            "BROWSE" if pressed => {
                if self.state.shift {
                    self.state.open_preset_load(PresetKind::Sound);
                    return Ok(());
                }
                if self.state.page == Page::Browse {
                    self.state.page = self
                        .state
                        .mode_origins
                        .remove("BROWSE")
                        .unwrap_or(Page::Pad);
                    self.state.browser_prehear = false;
                } else {
                    if self.state.page != Page::Browse {
                        self.state
                            .mode_origins
                            .insert("BROWSE".to_owned(), self.state.page);
                    }
                    self.state.page = Page::Browse;
                    if !self.state.browser_started {
                        self.state.browser_dir.clear();
                        self.state.browser_index = 0;
                        self.state.browser_started = true;
                    }
                    self.state.message.clear();
                    self.state.refresh_browser();
                }
            }
            "DISPLAY 1" if pressed && self.state.page == Page::Browse => {
                if !self.state.browser_up() {
                    self.state.page = self
                        .state
                        .mode_origins
                        .remove("BROWSE")
                        .unwrap_or(Page::Pad);
                    self.state.browser_prehear = false;
                }
                self.state.message.clear();
            }
            "DISPLAY 4" if pressed && self.state.page == Page::Browse => {
                self.state.browser_prehear = !self.state.browser_prehear;
            }
            "DISPLAY 8" if pressed && self.state.page == Page::Browse => {
                self.browser_activate(audio)?;
            }
            "ENTER" if pressed && self.state.page == Page::Browse => {
                self.browser_activate(audio)?;
            }
            "DISPLAY 1" if pressed && self.state.page == Page::Pad => {
                self.state.control_level = 0;
                self.state.channel_page = 0;
                self.state.message.clear();
            }
            "DISPLAY 2" if pressed && self.state.page == Page::Pad => {
                self.state.control_level = 1;
                self.state.channel_page = 0;
                self.state.message.clear();
            }
            "DISPLAY 3" if pressed && self.state.page == Page::Pad => {
                self.state.control_level = 2;
                self.state.channel_page = 0;
                self.state.message.clear();
            }
            "PAGE LEFT" if pressed && self.state.page == Page::Pad => {
                let max = if self.state.control_level == 2 { 4 } else { 2 };
                self.state.channel_page = self.state.channel_page.saturating_sub(1).min(max);
                self.state.message.clear();
            }
            "PAGE RIGHT" if pressed && self.state.page == Page::Pad => {
                let max = if self.state.control_level == 2 { 4 } else { 2 };
                self.state.channel_page = (self.state.channel_page + 1).min(max);
                self.state.message.clear();
            }
            "ENTER" if pressed && self.state.page == Page::Pattern => {
                self.state.mode_origins.remove("PATTERN");
                self.state.open_pattern_grid();
            }
            "DISPLAY 2" if pressed && self.state.page == Page::Step => {
                let max = self.state.lane_len_for_step_event();
                self.state.event_step = (self.state.bank * 16).min(max.saturating_sub(1));
                self.state.page = Page::Event;
                self.state.message.clear();
            }
            "DISPLAY 1" if pressed && self.state.page == Page::Event => {
                let len = self.state.lane_len_for_step_event().max(1);
                self.state.event_step = (self.state.current_event_step() + len - 1) % len;
            }
            "DISPLAY 2" if pressed && self.state.page == Page::Event => {
                let len = self.state.lane_len_for_step_event().max(1);
                self.state.event_step = (self.state.current_event_step() + 1) % len;
            }
            "DISPLAY 3" if pressed && self.state.page == Page::Event => {
                let action = ConfirmAction::DeleteEvent {
                    group: self.state.group,
                    pattern: self.state.pattern,
                    pad: self.state.pad,
                    step: self.state.current_event_step(),
                };
                self.open_delete_confirm("DELETE THIS EVENT?", action);
            }
            "MASTER LEFT" | "MASTER RIGHT" | "PAGE LEFT" | "PAGE RIGHT"
                if pressed
                    && matches!(
                        self.state.page,
                        Page::Event | Page::GridEdit | Page::PatternGrid
                    ) =>
            {
                let delta = if name.ends_with("LEFT") { -1 } else { 1 };
                if self.state.page == Page::Event {
                    self.state.event_field =
                        (self.state.event_field as i32 + delta).rem_euclid(3) as usize;
                } else {
                    self.state.grid_field =
                        (self.state.grid_field as i32 + delta).rem_euclid(5) as usize;
                }
            }
            "DISPLAY 1" if pressed && self.state.page == Page::PatternGrid => {
                self.state.grid_select_cursor();
            }
            "DISPLAY 2" if pressed && self.state.page == Page::PatternGrid => {
                self.state.grid_edit_cursor();
            }
            "DISPLAY 3" if pressed && self.state.page == Page::PatternGrid => {
                self.state.grid_toggle_follow();
            }
            "DISPLAY 5" if pressed && self.state.page == Page::PatternGrid => {
                self.state.grid_shift_row(1);
            }
            "DISPLAY 6" if pressed && self.state.page == Page::PatternGrid => {
                self.state.grid_shift_row(-1);
            }
            "DISPLAY 7" if pressed && self.state.page == Page::PatternGrid => {
                self.state.grid_select_all();
            }
            "DISPLAY 8" if pressed && self.state.page == Page::PatternGrid => {
                self.state.grid_select_none();
            }
            "DISPLAY 1" if pressed && self.state.page == Page::GridEdit => {
                self.state.page = Page::PatternGrid;
            }
            "DISPLAY 2" if pressed && self.state.page == Page::GridEdit => {
                let action = ConfirmAction::DeleteGridEvents {
                    group: self.state.group,
                    pattern: self.state.pattern,
                    targets: self.state.grid_targets(),
                };
                self.open_delete_confirm("DELETE SELECTED?", action);
            }
            "DISPLAY 3" | "ENTER" if pressed && self.state.page == Page::GridEdit => {
                self.state.page = Page::PatternGrid;
            }
            "ERASE" if pressed && self.state.record_replace => {
                self.state.cancel_replace();
            }
            "ERASE" if pressed => match self.state.page {
                Page::PatternGrid | Page::GridEdit => {
                    let targets = self.state.grid_targets();
                    if targets.is_empty() {
                        self.state.message = "NO EVENTS".to_owned();
                    } else {
                        let action = ConfirmAction::DeleteGridEvents {
                            group: self.state.group,
                            pattern: self.state.pattern,
                            targets,
                        };
                        self.open_delete_confirm("DELETE SELECTED?", action);
                    }
                }
                Page::Event => {
                    let action = ConfirmAction::DeleteEvent {
                        group: self.state.group,
                        pattern: self.state.pattern,
                        pad: self.state.pad,
                        step: self.state.current_event_step(),
                    };
                    self.open_delete_confirm("DELETE THIS EVENT?", action);
                }
                _ => {}
            },
            "STEP" if pressed => {
                if self.state.page == Page::Step {
                    self.state.page = self.state.mode_origins.remove("STEP").unwrap_or(Page::Pad);
                } else if self.state.page != Page::Step {
                    self.state
                        .mode_origins
                        .insert("STEP".to_owned(), self.state.page);
                    self.state.page = Page::Step;
                    self.state.bank = self
                        .state
                        .bank
                        .min(self.state.step_cell_count().saturating_sub(1) / 16);
                }
                self.state.message.clear();
            }
            "DISPLAY 3" if pressed && self.state.page == Page::Step => {
                self.state.double_pattern();
            }
            "DISPLAY 4" if pressed && self.state.page == Page::Step => {
                self.state.toggle_fixed_velocity();
            }
            "DISPLAY 5" if pressed && self.state.page == Page::Step => {
                self.state.toggle_follow();
            }
            "DISPLAY 7" if pressed && self.state.page == Page::Step => {
                self.state.step_bank(-1);
            }
            "DISPLAY 8" if pressed && self.state.page == Page::Step => {
                self.state.step_bank(1);
            }
            "DISPLAY 1" | "DISPLAY 3" if pressed && self.state.page == Page::PresetLoad => {
                self.state.page = self.state.preset_origin.take().unwrap_or(Page::Pad);
                self.state.message.clear();
            }
            "DISPLAY 2" | "ENTER" if pressed && self.state.page == Page::PresetLoad => {
                self.state.request_preset_confirm();
            }
            "PAGE LEFT" if pressed && self.state.page == Page::PresetLoad => {
                self.state.switch_preset_kind(PresetKind::Sound);
            }
            "PAGE RIGHT" if pressed && self.state.page == Page::PresetLoad => {
                self.state.switch_preset_kind(PresetKind::Group);
            }
            "DISPLAY 1" | "DISPLAY 3" if pressed && self.state.page == Page::Confirm => {
                self.state.cancel_confirm();
            }
            "DISPLAY 2" | "ENTER" if pressed && self.state.page == Page::Confirm => {
                self.confirm_pending(audio)?;
            }
            "DISPLAY 1" if pressed && self.state.page == Page::Scene => {
                self.state.message = "LOOP ALL SCENES".to_owned();
            }
            "DISPLAY 6" if pressed && self.state.page == Page::Scene => {
                let bank = self.state.scene_bank.saturating_sub(1);
                self.state.ensure_scene_bank(bank);
            }
            "DISPLAY 7" if pressed && self.state.page == Page::Scene => {
                let bank = self.state.scene_bank.saturating_sub(1);
                self.state.ensure_scene_bank(bank);
            }
            "DISPLAY 8" if pressed && self.state.page == Page::Scene => {
                let bank = self.state.scene_bank + 1;
                self.state.ensure_scene_bank(bank);
            }
            "DISPLAY 3" if pressed && self.state.page == Page::Scene && self.state.shift => {
                self.state.mode_origins.remove("SCENE");
                self.state.open_project();
            }
            "DISPLAY 1" if pressed && self.state.page == Page::Project => {
                self.save_project();
            }
            "DISPLAY 2" if pressed && self.state.page == Page::Project => {
                if !self.state.path.is_file() {
                    self.state.message = "NO SAVED PROJECT".to_owned();
                } else if self.state.dirty {
                    self.open_delete_confirm("RELOAD SAVED PROJECT?", ConfirmAction::ReloadProject);
                } else {
                    let _ = self.state.reload_project_from_disk();
                }
            }
            "DISPLAY 3" if pressed && self.state.page == Page::Project => {
                self.state.message = "MANAGE VIA CLI".to_owned();
            }
            "DISPLAY 2" if pressed && self.state.page == Page::Scene && self.state.shift => {
                self.state.mode_origins.remove("SCENE");
                let len = self.state.project.song.as_ref().map(Vec::len).unwrap_or(0);
                if len > 0 {
                    self.state.song_index = self.state.song_index.min(len - 1);
                    self.state.song_bar = self.state.song_index;
                }
                self.state.page = Page::Song;
                self.state.message.clear();
            }
            "DISPLAY 2" if pressed && self.state.page == Page::Scene => {
                let scene = self.state.scene;
                self.open_delete_confirm(
                    "DUPLICATE SCENE?",
                    ConfirmAction::DuplicateScene { scene },
                );
            }
            "DISPLAY 3" if pressed && self.state.page == Page::Scene => {
                let scene = self.state.scene;
                self.open_delete_confirm("CLEAR SCENE CLIPS?", ConfirmAction::ClearScene { scene });
            }
            "DISPLAY 1" if pressed && self.state.page == Page::Song => {
                self.state.song_insert();
            }
            "DISPLAY 2" if pressed && self.state.page == Page::Song => {
                if self.state.song_playing {
                    self.state.song_playing = false;
                    self.state.playing = false;
                    audio
                        .send(AudioCommand::Stop)
                        .map_err(SessionError::AudioControl)?;
                } else {
                    let song = self.state.project.song.clone().unwrap_or_default();
                    if song.is_empty() {
                        self.state.message = "EMPTY ARRANGEMENT".to_owned();
                    } else {
                        let index = self.state.song_index.min(song.len() - 1);
                        self.state.song_index = index;
                        self.state.song_bar = index;
                        let scene = song[index];
                        self.state.select_scene(scene);
                        self.state.song_playing = true;
                        self.state.clip_transport = false;
                        self.state.playing = true;
                        self.state.tick = 0.0;
                        self.mode = TransportMode::Song;
                        self.state.plan_dirty = true;
                        audio
                            .send(AudioCommand::Restart)
                            .map_err(SessionError::AudioControl)?;
                        self.state.message = "SONG PLAY".to_owned();
                    }
                }
            }
            "DISPLAY 3" if pressed && self.state.page == Page::Song => {
                let len = self.state.project.song.as_ref().map(Vec::len).unwrap_or(0);
                if len == 0 {
                    self.state.message = "EMPTY ARRANGEMENT".to_owned();
                } else {
                    let index = self.state.song_index.min(len - 1);
                    self.open_delete_confirm(
                        "REMOVE SONG ENTRY?",
                        ConfirmAction::RemoveSongEntry { index },
                    );
                }
            }
            "DISPLAY 8" if pressed && self.state.page == Page::Song => {
                self.state.arranger_open();
            }
            "DISPLAY 1" if pressed && self.state.page == Page::ClipArranger => {
                let was_playing = self.state.playing;
                self.state.clip_transport = false;
                self.state.playing = false;
                if was_playing {
                    audio
                        .send(AudioCommand::Stop)
                        .map_err(SessionError::AudioControl)?;
                }
                self.state.page = Page::Song;
                self.state.message.clear();
            }
            "DISPLAY 2" if pressed && self.state.page == Page::ClipArranger => {
                if self.state.arranger_add() {
                    self.mode = TransportMode::Clips;
                }
            }
            "DISPLAY 3" if pressed && self.state.page == Page::ClipArranger => {
                if self.state.arranger_duplicate() {
                    self.mode = TransportMode::Clips;
                }
            }
            "DISPLAY 4" if pressed && self.state.page == Page::ClipArranger => {
                if let Some(clip) = self.state.selected_clip() {
                    let id = clip.id;
                    self.open_delete_confirm("DELETE THIS CLIP?", ConfirmAction::DeleteClip { id });
                } else {
                    self.state.message = "SELECT A CLIP".to_owned();
                }
            }
            "DISPLAY 5" if pressed && self.state.page == Page::ClipArranger => {
                if self.state.clip_transport && self.state.playing {
                    self.state.clip_transport = false;
                    self.state.playing = false;
                    self.state.song_playing = false;
                    audio
                        .send(AudioCommand::Stop)
                        .map_err(SessionError::AudioControl)?;
                } else if self.state.arrangement_clips().is_empty() {
                    self.state.message = "CLIP ARRANGEMENT EMPTY".to_owned();
                } else {
                    self.state.clip_transport = true;
                    self.state.song_playing = false;
                    self.state.playing = true;
                    self.state.tick = 0.0;
                    self.mode = TransportMode::Clips;
                    self.state.plan_dirty = true;
                    audio
                        .send(AudioCommand::Restart)
                        .map_err(SessionError::AudioControl)?;
                    self.state.message = "CLIP PLAY".to_owned();
                }
            }
            "DISPLAY 6" if pressed && self.state.page == Page::ClipArranger => {
                self.state.arranger_follow = !self.state.arranger_follow;
            }
            "DISPLAY 7" if pressed && self.state.page == Page::ClipArranger => {
                if let Some(arrangement) = self.state.project.arrangement.as_mut() {
                    arrangement.mode = Some("SCENES".to_owned());
                }
                let was_playing = self.state.playing;
                self.state.clip_transport = false;
                self.state.playing = false;
                if was_playing {
                    audio
                        .send(AudioCommand::Stop)
                        .map_err(SessionError::AudioControl)?;
                }
                self.mode = TransportMode::Scenes;
                self.state.plan_dirty = true;
                self.state.page = Page::Song;
            }
            "DISPLAY 8" if pressed && self.state.page == Page::ClipArranger => {
                if self.state.arrangement_clips().is_empty() {
                    if self.state.arranger_from_song() {
                        self.mode = TransportMode::Clips;
                    }
                } else {
                    self.open_delete_confirm(
                        "REPLACE ARRANGEMENT?",
                        ConfirmAction::ArrangerFromSong,
                    );
                }
            }
            "MASTER LEFT" | "MASTER RIGHT" | "PAGE LEFT" | "PAGE RIGHT"
                if pressed && self.state.page == Page::ClipArranger =>
            {
                let delta = if name.ends_with("LEFT") { -1 } else { 1 };
                self.state.arranger_cursor = (self.state.arranger_cursor
                    + i64::from(delta) * self.state.arranger_grid)
                    .clamp(0, machinista_core::MAX_CLIP_TICKS - 1);
                self.state.arranger_follow = false;
                self.state.arranger_ensure_view();
                self.state.arranger_sync_selection();
            }
            _ => {}
        }
        Ok(())
    }

    fn confirm_pending(&mut self, audio: &mut dyn AudioSink) -> Result<(), SessionError> {
        let Some(confirmation) = self.state.confirmation.take() else {
            return Ok(());
        };
        match confirmation.action {
            ConfirmAction::ApplyPreset { path, kind } => {
                match self.apply_preset(&path, kind, confirmation.group, confirmation.pad) {
                    Ok(()) => {
                        audio
                            .send(AudioCommand::Panic)
                            .map_err(SessionError::AudioControl)?;
                        self.state.page = Page::Pad;
                    }
                    Err(message) => {
                        self.state.page = confirmation.origin;
                        self.state.message = message;
                    }
                }
            }
            ConfirmAction::DeleteEvent {
                group,
                pattern,
                pad,
                step,
            } => {
                self.state.remember();
                self.state.delete_event_step(group, pattern, pad, step);
                self.state.message = "EVENT DELETED".to_owned();
                self.state.page = Page::Event;
            }
            ConfirmAction::DeleteGridEvents {
                group,
                pattern,
                targets,
            } => {
                self.state.remember();
                let removed = self.state.delete_events(group, pattern, &targets);
                self.state.grid_selected.clear();
                self.state.page = Page::PatternGrid;
                self.state.message = if removed == 1 {
                    "EVENT DELETED".to_owned()
                } else {
                    "EVENTS DELETED".to_owned()
                };
            }
            ConfirmAction::DuplicateScene { scene } => {
                let _ = self.state.duplicate_scene(scene);
                self.state.page = confirmation.origin;
            }
            ConfirmAction::ClearScene { scene } => {
                self.state.clear_scene(scene);
                self.state.page = confirmation.origin;
            }
            ConfirmAction::RemoveSongEntry { index } => {
                self.state.song_remove(index);
                self.state.page = confirmation.origin;
            }
            ConfirmAction::DeleteClip { id } => {
                if self.state.arranger_delete_clip(&id) {
                    if self.state.arrangement_clips().is_empty() {
                        let was_playing = self.state.playing;
                        self.state.clip_transport = false;
                        self.state.playing = false;
                        if was_playing {
                            audio
                                .send(AudioCommand::Stop)
                                .map_err(SessionError::AudioControl)?;
                        }
                        if self.mode == TransportMode::Clips {
                            self.mode = TransportMode::Scenes;
                            self.state.plan_dirty = true;
                        }
                    } else {
                        self.mode = TransportMode::Clips;
                    }
                }
                self.state.page = confirmation.origin;
            }
            ConfirmAction::ReloadProject => {
                let _ = self.state.reload_project_from_disk();
                self.state.page = confirmation.origin;
            }
            ConfirmAction::ArrangerFromSong => {
                if self.state.arranger_from_song() {
                    self.mode = TransportMode::Clips;
                }
                self.state.page = confirmation.origin;
            }
        }
        Ok(())
    }

    fn apply_preset(
        &mut self,
        path: &std::path::Path,
        kind: PresetKind,
        group: usize,
        pad: usize,
    ) -> Result<(), String> {
        let preset = PresetDocument::load(path).map_err(|_| "INVALID PRESET".to_owned())?;
        if preset.kind != kind {
            return Err("INVALID PRESET".to_owned());
        }
        let base = path.parent().unwrap_or_else(|| std::path::Path::new("."));
        let mut preset_project = preset.project.clone();
        let mut missing = 0usize;
        for preset_group in &mut preset_project.groups {
            for preset_pad in &mut preset_group.pads {
                if let Some(sample) = preset_pad.sample_path().map(str::to_owned) {
                    let resolved = resolve_project_asset(base, &sample);
                    if !resolved.is_file() {
                        missing += 1;
                    }
                    preset_pad.sample = Some(serde_json::Value::String(
                        resolved.to_string_lossy().into_owned(),
                    ));
                }
                if let Some(zones) = preset_pad.zones.as_mut() {
                    for zone in zones {
                        let resolved = resolve_project_asset(base, &zone.sample);
                        if !resolved.is_file() {
                            missing += 1;
                        }
                        zone.sample = resolved.to_string_lossy().into_owned();
                    }
                }
            }
        }
        let mut candidate = self.state.project.clone();
        match kind {
            PresetKind::Sound => {
                let mut source = preset_project
                    .groups
                    .first()
                    .and_then(|group| group.pads.first())
                    .cloned()
                    .ok_or_else(|| "INVALID PRESET".to_owned())?;
                let current = candidate
                    .groups
                    .get(group)
                    .and_then(|candidate_group| candidate_group.pads.get(pad))
                    .ok_or_else(|| "INVALID PRESET".to_owned())?;
                for (key, value) in &current.extra {
                    source
                        .extra
                        .entry(key.clone())
                        .or_insert_with(|| value.clone());
                }
                candidate
                    .groups
                    .get_mut(group)
                    .and_then(|candidate_group| candidate_group.pads.get_mut(pad))
                    .ok_or_else(|| "INVALID PRESET".to_owned())?
                    .clone_from(&source);
            }
            PresetKind::Group => {
                let mut source = preset_project
                    .groups
                    .first()
                    .cloned()
                    .ok_or_else(|| "INVALID PRESET".to_owned())?;
                let current = candidate
                    .groups
                    .get(group)
                    .ok_or_else(|| "INVALID PRESET".to_owned())?
                    .clone();
                source.patterns = current.patterns;
                source.events = current.events;
                source.extra_events = current.extra_events;
                source.automation = current.automation;
                source.pattern_lengths = current.pattern_lengths;
                source.pattern_created = current.pattern_created;
                for (key, value) in &current.extra {
                    source
                        .extra
                        .entry(key.clone())
                        .or_insert_with(|| value.clone());
                }
                candidate.groups[group] = source;
            }
        }
        candidate
            .validate("the project")
            .map_err(|_| "INVALID PRESET".to_owned())?;
        self.state.project = candidate;
        self.state.group = group;
        self.state.pad = pad;
        self.state.dirty = true;
        self.state.plan_dirty = true;
        self.state.sampler_dirty = true;
        self.state.message = if missing == 0 {
            format!("{} PRESET LOADED", kind.as_str())
        } else {
            format!("{} PRESET LOADED / WARNINGS", kind.as_str())
        };
        Ok(())
    }

    fn browser_activate(&mut self, audio: &mut dyn AudioSink) -> Result<(), SessionError> {
        let Some(entry) = self.state.browser_selected().cloned() else {
            self.state.message = "EMPTY FOLDER".to_owned();
            return Ok(());
        };
        if entry.folder {
            self.state.browser_enter_folder(&entry.name);
            self.state.message.clear();
        } else {
            self.assign_browser_sample(&entry.name, audio)?;
        }
        Ok(())
    }

    fn handle_shift_pad(&mut self, pad: usize) {
        match pad {
            0 | 2 => {
                if !self.state.undo() {
                    // message set by undo
                }
            }
            1 | 3 => {
                if !self.state.redo() {
                    // message set by redo
                }
            }
            6 | 7 => {
                let nudge = self
                    .state
                    .project
                    .timing
                    .as_ref()
                    .and_then(|timing| timing.nudge.as_deref())
                    .and_then(machinista_seq::rate_ticks)
                    .unwrap_or_else(|| self.state.grid_ticks()) as i32;
                let delta = if pad == 6 { -nudge } else { nudge };
                self.state.move_events(delta, 0);
            }
            8 => {
                self.state.erase_pad_events(self.state.pad);
            }
            10 => {
                self.state.copy_events();
            }
            11 => {
                self.state.paste_events();
            }
            12 => {
                self.state.move_events(0, -1);
            }
            13 => {
                self.state.move_events(0, 1);
            }
            14 => {
                self.state.move_events(0, -12);
            }
            15 => {
                self.state.move_events(0, 12);
            }
            _ => {}
        }
    }

    fn handle_erase_pad(&mut self, pad: usize) {
        match self.state.page {
            Page::Step => {
                let cell = self.state.bank * 16 + pad;
                let row = self.state.pad;
                if self.state.pad_cell_has_note(row, cell) {
                    self.state.toggle_step_cell(row, cell, 1);
                    self.state.message = "STEP CLEARED".to_owned();
                } else {
                    self.state.message = "NO EVENTS".to_owned();
                }
            }
            Page::Event | Page::PatternGrid | Page::GridEdit => {
                self.state.erase_pad_events(pad);
            }
            _ => {}
        }
    }

    fn open_delete_confirm(&mut self, prompt: &str, action: ConfirmAction) {
        self.state.confirmation = Some(crate::controller::state::Confirmation {
            prompt: prompt.to_owned(),
            action,
            origin: self.state.page,
            group: self.state.group,
            pad: self.state.pad,
        });
        self.state.page = Page::Confirm;
    }

    fn handle_encoder(
        &mut self,
        index: u8,
        delta: i16,
        audio: &mut dyn AudioSink,
    ) -> Result<(), SessionError> {
        if delta == 0 {
            return Ok(());
        }
        if self.state.page == Page::Scene && index == 0 {
            self.state
                .adjust_scene_length(i32::from(delta), self.state.shift);
            return Ok(());
        }
        if self.state.page == Page::Browse && (index == 0 || index == 8) {
            self.state.browser_select(i32::from(delta));
            return Ok(());
        }
        if self.state.page == Page::PresetLoad && (index == 0 || index == 8) {
            self.state.preset_select(i32::from(delta));
            return Ok(());
        }
        if self.state.page == Page::Step {
            match index {
                0 => {
                    let grid = f64::from(self.state.grid_ticks());
                    let target = (self.state.tick + f64::from(delta) * grid).max(0.0);
                    self.state.tick = target;
                    audio
                        .send(AudioCommand::Seek(target))
                        .map_err(SessionError::AudioControl)?;
                }
                1 => {
                    self.state
                        .adjust_pattern_length(i32::from(delta), self.state.shift);
                }
                2 => {
                    self.state.adjust_grid(i32::from(delta));
                }
                3 => {
                    self.state.adjust_step_note(i32::from(delta));
                }
                4 => {
                    self.state.adjust_velocity(i32::from(delta));
                }
                _ => {}
            }
            return Ok(());
        }
        if self.state.page == Page::Event && index == 0 {
            self.state
                .adjust_event_field(self.state.event_field, i32::from(delta));
            return Ok(());
        }
        if matches!(self.state.page, Page::PatternGrid | Page::GridEdit) {
            match index {
                1 => self.state.grid_move_step(i32::from(delta)),
                2 => self.state.grid_shift_row(i32::from(delta)),
                3 => {
                    self.state
                        .grid_adjust_field(3, i32::from(delta), self.state.shift);
                }
                5 => {
                    self.state
                        .grid_adjust_field(0, i32::from(delta), self.state.shift);
                }
                6 => {
                    self.state
                        .grid_adjust_field(4, i32::from(delta), self.state.shift);
                }
                7 => {
                    self.state
                        .grid_adjust_field(1, i32::from(delta), self.state.shift);
                }
                8 => {
                    self.state
                        .grid_adjust_field(2, i32::from(delta), self.state.shift);
                }
                _ => {}
            }
            return Ok(());
        }
        if self.state.page == Page::Pattern {
            match index {
                1 => {
                    self.state
                        .adjust_pattern_length(i32::from(delta), self.state.shift);
                }
                2 => {
                    self.state.adjust_grid(i32::from(delta));
                }
                _ => {}
            }
            return Ok(());
        }
        if self.state.page == Page::Song && (index == 0 || index == 8) {
            if self.state.shift {
                self.state.song_move_selected(i32::from(delta));
            } else {
                self.state.song_select(i32::from(delta));
            }
            return Ok(());
        }
        if self.state.page == Page::ClipArranger {
            match index {
                0 | 2 => self.state.arranger_select_clip(i32::from(delta)),
                1 => self.state.arranger_select_group(i32::from(delta)),
                3 => {
                    if self
                        .state
                        .arranger_adjust_clip(0, i32::from(delta), self.state.shift)
                    {
                        self.mode = TransportMode::Clips;
                    }
                }
                4 => {
                    if self
                        .state
                        .arranger_adjust_clip(1, i32::from(delta), self.state.shift)
                    {
                        self.mode = TransportMode::Clips;
                    }
                }
                5 => {
                    if self
                        .state
                        .arranger_adjust_clip(2, i32::from(delta), self.state.shift)
                    {
                        self.mode = TransportMode::Clips;
                    }
                }
                6 => {
                    if self
                        .state
                        .arranger_adjust_clip(3, i32::from(delta), self.state.shift)
                    {
                        self.mode = TransportMode::Clips;
                    }
                }
                7 => {
                    const GRIDS: [i64; 5] = [24, 48, 96, 192, 384];
                    let current = GRIDS
                        .iter()
                        .position(|grid| *grid == self.state.arranger_grid)
                        .unwrap_or(4) as i32;
                    self.state.arranger_grid =
                        GRIDS[(current + i32::from(delta)).clamp(0, 4) as usize];
                }
                8 => {
                    const ZOOMS: [i64; 6] = [384, 768, 1536, 3072, 6144, 12288];
                    let current = ZOOMS
                        .iter()
                        .position(|zoom| *zoom == self.state.arranger_zoom)
                        .unwrap_or(2) as i32;
                    self.state.arranger_zoom =
                        ZOOMS[(current + i32::from(delta)).clamp(0, 5) as usize];
                    self.state.arranger_ensure_view();
                }
                _ => {}
            }
            return Ok(());
        }
        if self.state.page == Page::Pad && self.state.control_level == 2 {
            match self.state.channel_page {
                0 => match index {
                    1 => {
                        self.state.adjust_pad_dest(i32::from(delta));
                    }
                    3 => {
                        self.state.adjust_pad_gain(i32::from(delta));
                    }
                    4 => {
                        self.state.adjust_pad_pan(i32::from(delta));
                    }
                    _ => {}
                },
                3 => match index {
                    2 => {
                        self.state.set_pad_midi_send(delta > 0);
                    }
                    3 => {
                        self.state.adjust_pad_note(i32::from(delta));
                    }
                    4 => {
                        self.state.adjust_pad_channel(i32::from(delta));
                    }
                    _ => {}
                },
                4 => match index {
                    1 => {
                        self.state.adjust_pad_trim(true, i32::from(delta));
                    }
                    2 => {
                        self.state.adjust_pad_trim(false, i32::from(delta));
                    }
                    _ => {}
                },
                _ => {}
            }
            return Ok(());
        }
        let tempo_page =
            self.state.page == Page::Tempo || self.state.master_mode.as_deref() == Some("TEMPO");
        if tempo_page && (index == 0 || index == 1) {
            if let Some(value) = self.state.adjust_tempo(delta, self.state.shift) {
                audio
                    .send(AudioCommand::SetTempo(value))
                    .map_err(SessionError::AudioControl)?;
            }
            return Ok(());
        }
        if self.state.page == Page::RecordSettings {
            match index {
                1 => {
                    self.state.adjust_metronome_level(i32::from(delta));
                }
                4 => {
                    self.state.adjust_count_bars(i32::from(delta));
                }
                5 => {
                    self.state.set_record_quantize(delta > 0);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn start_count_in(&mut self, audio: &mut dyn AudioSink) -> Result<(), SessionError> {
        audio
            .send(AudioCommand::Panic)
            .map_err(SessionError::AudioControl)?;
        audio
            .send(AudioCommand::PlayWithCountIn)
            .map_err(SessionError::AudioControl)?;
        self.state.count_in_recording = true;
        self.state.recording = false;
        self.state.playing = false;
        self.state.count_in = true;
        self.state.tick = -f64::from(self.state.count_bars()) * 384.0;
        self.state.message = "COUNT IN".to_owned();
        Ok(())
    }

    fn cancel_count_in(&mut self, audio: &mut dyn AudioSink) -> Result<(), SessionError> {
        audio
            .send(AudioCommand::Stop)
            .map_err(SessionError::AudioControl)?;
        self.state.count_in = false;
        self.state.count_in_recording = false;
        self.state.playing = false;
        self.state.recording = false;
        self.state.tick = 0.0;
        self.state.message = "COUNT CANCELLED".to_owned();
        Ok(())
    }

    fn tap_mode(&mut self, name: &str, target: Page) {
        if self.state.page != target {
            self.state
                .mode_origins
                .insert(name.to_owned(), self.state.page);
            self.state.page = target;
        }
    }

    fn release_mode(&mut self, name: &str, target: Page) {
        if self.state.pinned_modes.contains(name) {
            return;
        }
        if let Some(origin) = self.state.mode_origins.remove(name)
            && self.state.page == target
        {
            self.state.page = origin;
        }
    }

    fn flush_plan(&mut self, audio: &mut dyn AudioSink) -> Result<(), SessionError> {
        if !self.state.plan_dirty {
            return Ok(());
        }
        match compile(&self.state.project, self.mode, self.state.scene) {
            Ok(plan) => {
                let plan = Arc::new(plan);
                audio
                    .set_plan(plan.clone())
                    .map_err(SessionError::AudioControl)?;
                self.plan = plan;
                self.state.plan_dirty = false;
            }
            Err(_) => {
                self.state.message = "PLAN UNAVAILABLE".to_owned();
                self.state.plan_dirty = false;
            }
        }
        Ok(())
    }

    fn flush_sampler(&mut self, audio: &mut dyn AudioSink) -> Result<(), SessionError> {
        if !self.state.sampler_dirty {
            return Ok(());
        }
        let (sampler, warnings) = machinista_audio::Sampler::load_project(
            &self.state.project,
            &self.state.path,
            audio.sample_rate(),
        );
        self.state.warnings = warnings;
        audio
            .set_sampler(Arc::new(sampler))
            .map_err(SessionError::AudioControl)?;
        self.state.sampler_dirty = false;
        Ok(())
    }

    fn assign_browser_sample(
        &mut self,
        name: &str,
        audio: &mut dyn AudioSink,
    ) -> Result<(), SessionError> {
        let relative = if self.state.browser_dir.is_empty() {
            name.to_owned()
        } else {
            format!("{}/{name}", self.state.browser_dir)
        };
        let path = match self.state.library.sample_file(&relative) {
            Ok(path) => path,
            Err(_) => {
                self.state.message = "SAMPLE UNAVAILABLE".to_owned();
                return Ok(());
            }
        };
        let decoded = match machinista_audio::load_wav(&path) {
            Ok(sample) => sample,
            Err(_) => {
                self.state.message = "SAMPLE UNREADABLE".to_owned();
                return Ok(());
            }
        };
        let resampled = match decoded.resample_to(audio.sample_rate()) {
            Ok(sample) => sample,
            Err(_) => {
                self.state.message = "SAMPLE UNREADABLE".to_owned();
                return Ok(());
            }
        };
        let stored = std::fs::canonicalize(&path)
            .unwrap_or(path)
            .to_string_lossy()
            .into_owned();
        if !self
            .state
            .assign_pad_sample(stored, resampled.frames() as u64)
        {
            self.state.message = "SAMPLE UNAVAILABLE".to_owned();
            return Ok(());
        }
        self.flush_sampler(audio)?;
        if self.state.warnings.is_empty() {
            self.state.message = "SAMPLE ASSIGNED".to_owned();
        } else {
            self.state.message = "SAMPLE ASSIGNED / WARNINGS".to_owned();
        }
        Ok(())
    }

    fn release_held(&mut self, audio: &mut dyn AudioSink) -> Result<(), SessionError> {
        for slot in self.state.held_slots.iter_mut() {
            if let Some(target) = slot.take() {
                audio
                    .send(AudioCommand::NoteOff { slot: target })
                    .map_err(SessionError::AudioControl)?;
            }
        }
        self.state.held_pads = [false; 16];
        Ok(())
    }

    /// Report that the controller was lost: release held notes and clear output caches.
    /// Audio keeps playing; no transport command is sent.
    pub fn controller_disconnected(
        &mut self,
        audio: &mut dyn AudioSink,
    ) -> Result<(), SessionError> {
        self.release_held(audio)?;
        self.state.held_buttons.clear();
        self.state.shift = false;
        self.reset_output();
        Ok(())
    }

    /// Report that a controller connected (or reconnected): the next service resends full frames.
    pub fn controller_connected(&mut self) {
        self.reset_output();
    }

    fn reset_output(&mut self) {
        self.encoder = Mk2DisplayEncoder::new();
        self.last_snapshot = None;
        self.last_sent_led = None;
        self.render_slot.clear();
        self.frame_slot.clear();
        self.led_slot.clear();
    }
}
