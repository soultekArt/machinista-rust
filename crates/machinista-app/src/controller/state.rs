//! The controller's project/session state.
//!
//! Everything here is plain owned data on the control thread: no file, audio or HID work happens
//! in these methods. Actions mutate the state and return audio commands (or the session sends
//! them), and [`ControllerState::screen_state`] projects the state into the immutable display
//! snapshot consumed by [`machinista_controller::mk2::screens::render`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use machinista_audio::SeqStatus;
use machinista_controller::mk2::screens::{
    BrowserEntry, BrowserView, Field, GroupCard, GroupStatus, PadStatus, Page, ScreenState, Tile,
    UtilityView,
};
use machinista_core::{
    Arrangement, Clip, Library, LibraryEntry, MAX_CLIP_TICKS, MAX_CLIPS, MAX_PATTERN_STEPS,
    NoteEvent, Pad, PresetEntry, PresetKind, ProjectDocument, RoutingSettings, Zone,
};
use machinista_seq::{pattern_steps, pattern_ticks};

/// One offer shown on the CONFIRM screen.
#[derive(Debug, Clone, PartialEq)]
pub enum ConfirmAction {
    /// Apply the preset at `path` to the focused group/pad.
    ApplyPreset {
        /// Preset document path.
        path: PathBuf,
        /// Expected preset kind.
        kind: PresetKind,
    },
    /// Delete one event in the EVENT screen.
    DeleteEvent {
        /// Group index.
        group: usize,
        /// Pattern index.
        pattern: usize,
        /// Pad/sound row.
        pad: usize,
        /// Step (24-tick) index.
        step: usize,
    },
    /// Delete selected grid events.
    DeleteGridEvents {
        /// Group index.
        group: usize,
        /// Pattern index.
        pattern: usize,
        /// Event identities (pad, tick).
        targets: Vec<(usize, u32)>,
    },
    /// Duplicate the current scene.
    DuplicateScene {
        /// Scene index.
        scene: usize,
    },
    /// Clear all clips in a scene.
    ClearScene {
        /// Scene index.
        scene: usize,
    },
    /// Remove one entry from the song list.
    RemoveSongEntry {
        /// Song list index.
        index: usize,
    },
    /// Delete one clip from the arrangement.
    DeleteClip {
        /// Clip identity.
        id: String,
    },
    /// Reload the saved project from disk (discarding unsaved edits).
    ReloadProject,
    /// Replace the clip arrangement from the current scene song.
    ArrangerFromSong,
}

/// Pending confirmation dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct Confirmation {
    /// Prompt shown on both screens.
    pub prompt: String,
    /// Action run when F2/YES is pressed.
    pub action: ConfirmAction,
    /// Page restored on cancel.
    pub origin: Page,
    /// Group captured when the dialog opened.
    pub group: usize,
    /// Pad captured when the dialog opened.
    pub pad: usize,
}

/// One pad press captured while recording, awaiting note-off for its gate length.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordPress {
    /// Start tick from the engine snapshot.
    pub start_tick: f64,
    /// Captured velocity (1..=127).
    pub velocity: u8,
    /// Group at press time.
    pub group: usize,
    /// Pattern at press time.
    pub pattern: usize,
}

/// Copied event notes for the SHIFT-pad copy/paste shortcuts.
#[derive(Debug, Clone, PartialEq)]
pub struct EventClipboard {
    /// Source group.
    pub group: usize,
    /// Source pattern.
    pub pattern: usize,
    /// Copied events keyed by (pad, tick).
    pub notes: Vec<(usize, u32, NoteEvent)>,
}

/// The controller session state owned by the control thread.
#[derive(Debug, Clone)]
pub struct ControllerState {
    /// The live project document.
    pub project: ProjectDocument,
    /// Where the project was loaded from (and where save writes in 0180).
    pub path: PathBuf,
    /// The visible page.
    pub page: Page,
    /// Selected group index (0-based).
    pub group: usize,
    /// Selected pad/sound index (0..15).
    pub pad: usize,
    /// Selected pattern index.
    pub pattern: usize,
    /// Selected scene index.
    pub scene: usize,
    /// Control scope: 0 master, 1 group, 2 sound.
    pub control_level: u8,
    /// Channel page index.
    pub channel_page: usize,
    /// Channel field index.
    pub channel_field: usize,
    /// SHIFT modifier.
    pub shift: bool,
    /// Transport playing (from the engine or optimistic after a transport key).
    pub playing: bool,
    /// Pattern recording armed or running.
    pub recording: bool,
    /// Count-in running.
    pub count_in: bool,
    /// Recording starts when the running count-in completes.
    pub count_in_recording: bool,
    /// Engine timeline tick (96 PPQ; negative during count-in).
    pub tick: f64,
    /// Transient status message.
    pub message: String,
    /// Unsaved changes exist.
    pub dirty: bool,
    /// Held controller buttons by name (LED full state).
    pub held_buttons: BTreeSet<String>,
    /// Held physical pads.
    pub held_pads: [bool; 16],
    /// Sampler slots for held pads; kept across group switches so release cannot stick notes.
    pub held_slots: [Option<u8>; 16],
    /// Selected pads bitmask (select view).
    pub selected_pads: u16,
    /// Step bank.
    pub bank: usize,
    /// Group bank.
    pub group_bank: usize,
    /// Pattern bank.
    pub pattern_bank: usize,
    /// Scene bank.
    pub scene_bank: usize,
    /// Active master mode (`VOLUME`, `SWING`, `TEMPO`) when held.
    pub master_mode: Option<String>,
    /// Library root (samples/presets/projects) used by BROWSE and preset loading.
    pub library: Library,
    /// Relative folder under the library's `samples/` shown by BROWSE.
    pub browser_dir: String,
    /// Current BROWSE entries.
    pub browser_entries: Vec<LibraryEntry>,
    /// Selected BROWSE entry.
    pub browser_index: usize,
    /// BROWSE prehear switch.
    pub browser_prehear: bool,
    /// BROWSE error text.
    pub browser_error: String,
    /// Whether BROWSE was opened at least once.
    pub browser_started: bool,
    /// Preset load kind (SOUND or GROUP).
    pub preset_kind: PresetKind,
    /// Selected preset list index.
    pub preset_index: usize,
    /// Preset entries for the current kind.
    pub preset_entries: Vec<PresetEntry>,
    /// Page restored when PRESET LOAD cancels.
    pub preset_origin: Option<Page>,
    /// Pending CONFIRM dialog.
    pub confirmation: Option<Confirmation>,
    /// Warnings from the last sampler preload.
    pub warnings: Vec<String>,
    /// The sampler must be rebuilt and swapped on the next event flush.
    pub sampler_dirty: bool,
    /// STEP fixed-velocity switch.
    pub fixed_velocity: bool,
    /// Step-entry velocity (1..=127).
    pub velocity_value: u8,
    /// STEP follow-playback switch.
    pub follow: bool,
    /// Optional base-key override used by new steps.
    pub step_base_note: Option<u8>,
    /// Bounded undo history (project snapshots before each edit).
    pub undo_stack: Vec<ProjectDocument>,
    /// Bounded redo history.
    pub redo_stack: Vec<ProjectDocument>,
    /// EVENT screen cursor step and field.
    pub event_step: usize,
    /// EVENT screen selected field (0 step, 1 velocity, 2 probability).
    pub event_field: usize,
    /// Pattern-grid cursor cell.
    pub grid_step: usize,
    /// Pattern-grid pitch view switch.
    pub grid_notes: bool,
    /// Pattern-grid selected pitch.
    pub grid_note: u8,
    /// Pattern-grid selected event identities.
    pub grid_selected: BTreeSet<(usize, u32)>,
    /// Pattern-grid follow-playback switch.
    pub grid_follow: bool,
    /// Pattern-grid edit field (0 step, 1 note, 2 velocity, 3 probability, 4 length).
    pub grid_field: usize,
    /// Pattern-grid first visible cell.
    pub grid_view_first: usize,
    /// Copied notes for paste shortcuts.
    pub event_clipboard: Option<EventClipboard>,
    /// Active pad presses captured for real-time recording.
    pub record_presses: [Option<RecordPress>; 16],
    /// One undo snapshot is held open for the current recording take.
    pub record_take_open: bool,
    /// ERASE+REC replace mode: clear the focused sound before recording.
    pub record_replace: bool,
    /// Pads already cleared for the current replace take.
    pub record_replace_cleared: BTreeSet<usize>,
    /// SONG screen selection and playback state.
    pub song_index: usize,
    /// Song playback active.
    pub song_playing: bool,
    /// Current song bar.
    pub song_bar: usize,
    /// Clip arranger selection/group/cursor/view.
    pub arranger_group: usize,
    /// Clip arranger cursor tick.
    pub arranger_cursor: i64,
    /// Selected clip id.
    pub arranger_id: Option<String>,
    /// Clip arranger selected field.
    pub arranger_field: usize,
    /// First visible tick.
    pub arranger_first: i64,
    /// Visible span in ticks.
    pub arranger_zoom: i64,
    /// Arranger grid in ticks.
    pub arranger_grid: i64,
    /// Follow clip transport/playhead.
    pub arranger_follow: bool,
    /// Clip transport playing.
    pub clip_transport: bool,
    /// Pages that temporary mode buttons return to on release.
    pub mode_origins: BTreeMap<String, Page>,
    /// Temporary modes kept open by PIN.
    pub pinned_modes: BTreeSet<String>,
    /// The compiled plan must be rebuilt and swapped on the next event service.
    pub plan_dirty: bool,
}

impl ControllerState {
    /// A fresh controller state for a loaded project.
    pub fn new(project: ProjectDocument, path: PathBuf) -> ControllerState {
        let library = Library::new(
            path.parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .unwrap_or_else(|| std::path::Path::new(".")),
        );
        ControllerState {
            project,
            path,
            page: Page::Pad,
            group: 0,
            pad: 0,
            pattern: 0,
            scene: 0,
            control_level: 0,
            channel_page: 0,
            channel_field: 0,
            shift: false,
            playing: false,
            recording: false,
            count_in: false,
            count_in_recording: false,
            tick: 0.0,
            message: String::new(),
            dirty: false,
            held_buttons: BTreeSet::new(),
            held_pads: [false; 16],
            held_slots: [None; 16],
            selected_pads: 0,
            bank: 0,
            group_bank: 0,
            pattern_bank: 0,
            scene_bank: 0,
            master_mode: None,
            library,
            browser_dir: String::new(),
            browser_entries: Vec::new(),
            browser_index: 0,
            browser_prehear: false,
            browser_error: String::new(),
            browser_started: false,
            preset_kind: PresetKind::Sound,
            preset_index: 0,
            preset_entries: Vec::new(),
            preset_origin: None,
            confirmation: None,
            warnings: Vec::new(),
            sampler_dirty: false,
            fixed_velocity: true,
            velocity_value: 100,
            follow: true,
            step_base_note: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            event_step: 0,
            event_field: 0,
            grid_step: 0,
            grid_notes: false,
            grid_note: 36,
            grid_selected: BTreeSet::new(),
            grid_follow: true,
            grid_field: 0,
            grid_view_first: 0,
            event_clipboard: None,
            record_presses: std::array::from_fn(|_| None),
            record_take_open: false,
            record_replace: false,
            record_replace_cleared: BTreeSet::new(),
            song_index: 0,
            song_playing: false,
            song_bar: 0,
            arranger_group: 0,
            arranger_cursor: 0,
            arranger_id: None,
            arranger_field: 0,
            arranger_first: 0,
            arranger_zoom: 1536,
            arranger_grid: 384,
            arranger_follow: true,
            clip_transport: false,
            mode_origins: BTreeMap::new(),
            pinned_modes: BTreeSet::new(),
            plan_dirty: false,
        }
    }

    /// Replace the library root used by BROWSE/preset screens.
    pub fn with_library(mut self, library: Library) -> ControllerState {
        self.library = library;
        self
    }

    /// Refresh BROWSE entries from the library's samples folder.
    pub fn refresh_browser(&mut self) {
        match self.library.list_samples(&self.browser_dir) {
            Ok(entries) => {
                self.browser_entries = entries;
                self.browser_error.clear();
                if self.browser_entries.is_empty() {
                    self.browser_index = 0;
                } else if self.browser_index >= self.browser_entries.len() {
                    self.browser_index = self.browser_entries.len() - 1;
                }
            }
            Err(error) => {
                let _ = error;
                self.browser_entries.clear();
                self.browser_index = 0;
                self.browser_error = "FOLDER UNAVAILABLE".to_owned();
                self.message = self.browser_error.clone();
            }
        }
    }

    /// The selected BROWSE entry, if any.
    pub fn browser_selected(&self) -> Option<&LibraryEntry> {
        self.browser_entries.get(self.browser_index)
    }

    /// Move the BROWSE selection by `delta`, clamped to the current listing.
    pub fn browser_select(&mut self, delta: i32) {
        if self.browser_entries.is_empty() {
            self.browser_index = 0;
            return;
        }
        let next = (self.browser_index as i64 + i64::from(delta))
            .clamp(0, self.browser_entries.len() as i64 - 1);
        self.browser_index = next as usize;
    }

    /// Open a folder under the current BROWSE directory.
    pub fn browser_enter_folder(&mut self, name: &str) {
        if self.browser_dir.is_empty() {
            self.browser_dir = name.to_owned();
        } else {
            self.browser_dir = format!("{}/{name}", self.browser_dir);
        }
        self.browser_index = 0;
        self.refresh_browser();
    }

    /// Go up one folder; returns false when already at the samples root.
    pub fn browser_up(&mut self) -> bool {
        let Some((parent, child)) = self.browser_dir.rsplit_once('/') else {
            if self.browser_dir.is_empty() {
                return false;
            }
            self.browser_dir.clear();
            self.browser_index = 0;
            self.refresh_browser();
            return true;
        };
        let child = child.to_owned();
        self.browser_dir = parent.to_owned();
        self.browser_index = 0;
        self.refresh_browser();
        if let Some(index) = self
            .browser_entries
            .iter()
            .position(|entry| entry.name == child)
        {
            self.browser_index = index;
        }
        true
    }

    /// Relative library path of the selected BROWSE file.
    pub fn browser_selected_relative(&self) -> Option<String> {
        let entry = self.browser_selected()?;
        if entry.folder {
            return None;
        }
        if self.browser_dir.is_empty() {
            Some(entry.name.clone())
        } else {
            Some(format!("{}/{}", self.browser_dir, entry.name))
        }
    }

    /// Refresh the preset list for the current preset kind.
    pub fn refresh_presets(&mut self) {
        self.preset_entries = self
            .library
            .list_presets()
            .into_iter()
            .filter(|entry| entry.kind == self.preset_kind)
            .collect();
        if self.preset_entries.is_empty() {
            self.preset_index = 0;
        } else if self.preset_index >= self.preset_entries.len() {
            self.preset_index = self.preset_entries.len() - 1;
        }
    }

    /// Open PRESET LOAD for `kind`.
    pub fn open_preset_load(&mut self, kind: PresetKind) {
        self.preset_origin = Some(self.page);
        self.preset_kind = kind;
        self.preset_index = 0;
        self.message.clear();
        self.refresh_presets();
        self.page = Page::PresetLoad;
    }

    /// Switch the PRESET LOAD kind (SOUND/GROUP) at the same origin.
    pub fn switch_preset_kind(&mut self, kind: PresetKind) {
        if self.preset_kind != kind {
            self.preset_kind = kind;
            self.preset_index = 0;
            self.refresh_presets();
        }
    }

    /// Move the preset selection by `delta`, clamped to the list.
    pub fn preset_select(&mut self, delta: i32) {
        if self.preset_entries.is_empty() {
            self.preset_index = 0;
            return;
        }
        self.preset_index = (self.preset_index as i64 + i64::from(delta))
            .clamp(0, self.preset_entries.len() as i64 - 1) as usize;
    }

    /// The selected preset entry.
    pub fn preset_selected(&self) -> Option<&PresetEntry> {
        self.preset_entries.get(self.preset_index)
    }

    /// Open CONFIRM for the selected preset; false when the list is empty.
    pub fn request_preset_confirm(&mut self) -> bool {
        let Some(entry) = self.preset_selected().cloned() else {
            self.message = "NO PRESETS".to_owned();
            return false;
        };
        self.confirmation = Some(Confirmation {
            prompt: format!("REPLACE {}?", self.preset_kind.as_str()),
            action: ConfirmAction::ApplyPreset {
                path: entry.path,
                kind: self.preset_kind,
            },
            origin: Page::PresetLoad,
            group: self.group,
            pad: self.pad,
        });
        self.page = Page::Confirm;
        true
    }

    /// Cancel the pending confirmation and return to its origin page.
    pub fn cancel_confirm(&mut self) -> bool {
        let Some(confirmation) = self.confirmation.take() else {
            return false;
        };
        self.page = confirmation.origin;
        self.message.clear();
        true
    }

    /// Tempo as a float (the project always validates 40..=240).
    pub fn tempo(&self) -> f64 {
        self.project.tempo.as_f64().unwrap_or(120.0)
    }

    /// Open the PROJECT screen.
    pub fn open_project(&mut self) {
        self.mode_origins.remove("SCENE");
        self.message.clear();
        self.page = Page::Project;
    }

    /// Attach startup sample warnings and report them on the controller when no other message is
    /// active.
    pub fn with_warnings(mut self, warnings: Vec<String>) -> Self {
        if !warnings.is_empty() && self.message.is_empty() {
            self.message = "MISSING SAMPLES".to_owned();
        }
        self.warnings = warnings;
        self
    }

    /// Mark the project as recovered from an autosave checkpoint at startup.
    pub fn with_recovered(mut self) -> Self {
        self.dirty = true;
        self.message = "AUTOSAVE RECOVERED".to_owned();
        self
    }

    /// Validate and atomically save the project to its source path; failures keep memory edits.
    pub fn save_project(&mut self) -> Result<(), String> {
        if let Err(error) = self.project.validate("the project") {
            self.message = "PROJECT INVALID".to_owned();
            return Err(error.to_string());
        }
        if let Err(error) = self.project.save(&self.path) {
            self.message = match &error {
                machinista_core::ProjectError::Write { source, .. }
                    if source.kind() == std::io::ErrorKind::PermissionDenied
                        || source.kind() == std::io::ErrorKind::ReadOnlyFilesystem =>
                {
                    "SAVE FAILED: READ-ONLY".to_owned()
                }
                _ => "SAVE FAILED".to_owned(),
            };
            return Err(error.to_string());
        }
        super::persist::clear_autosave(&self.path, &self.project);
        self.dirty = false;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.message = "PROJECT SAVED".to_owned();
        Ok(())
    }

    /// Reload the source project file from disk, dropping unsaved in-memory edits.
    pub fn reload_project_from_disk(&mut self) -> Result<(), String> {
        if !self.path.is_file() {
            self.message = "NO SAVED PROJECT".to_owned();
            return Err(self.message.clone());
        }
        let project = match ProjectDocument::load(&self.path) {
            Ok(project) => project,
            Err(error) => {
                self.message = "LOAD FAILED".to_owned();
                return Err(error.to_string());
            }
        };
        self.project = project;
        self.dirty = false;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.plan_dirty = true;
        self.sampler_dirty = true;
        self.message = "PROJECT LOADED".to_owned();
        Ok(())
    }

    /// PROJECT screen snapshot.
    pub fn project_screen(&self) -> ScreenState {
        let mut state = self.common_screen(Page::Project);
        state.keys = ["SAVE", "LOAD", "MANAGE", "", "", "", "", ""]
            .iter()
            .map(|key| (*key).to_owned())
            .collect();
        state.headings = ("PROJECT".to_owned(), "PROJECT".to_owned());
        let count = super::persist::project_file_count(&self.library.projects_dir());
        state.utility = Some(UtilityView {
            header: format!("PROJECT {}:{:02}", self.group_label(), self.pad + 1),
            body: vec![
                self.project.name.clone(),
                if self.dirty {
                    "UNSAVED".to_owned()
                } else {
                    "SAVED".to_owned()
                },
                format!("{count} PROJECT FILES"),
            ],
            footer: self.message.clone(),
        });
        state.page_total = 1;
        state.message = self.message.clone();
        state
    }

    /// Whether the project's metronome is enabled.
    pub fn metronome(&self) -> bool {
        self.project
            .timing
            .as_ref()
            .is_some_and(machinista_core::TimingSettings::metronome)
    }

    /// Count-in bars from timing settings.
    pub fn count_bars(&self) -> u8 {
        self.project
            .timing
            .as_ref()
            .map(machinista_core::TimingSettings::count_bars_value)
            .unwrap_or(1)
    }

    /// Metronome level from timing settings.
    pub fn metronome_level(&self) -> u8 {
        self.project
            .timing
            .as_ref()
            .map(machinista_core::TimingSettings::metronome_level)
            .unwrap_or(35)
    }

    /// Recording quantize switch.
    pub fn record_quantize(&self) -> bool {
        self.project
            .timing
            .as_ref()
            .and_then(|timing| timing.record_quantize)
            .unwrap_or(true)
    }

    /// Current pattern length in steps (at least 1 for position math).
    pub fn pattern_steps(&self) -> usize {
        pattern_steps(&self.project, self.group, self.pattern).max(1)
    }

    /// Current pattern length in ticks (at least 1).
    pub fn pattern_ticks(&self) -> u32 {
        pattern_ticks(&self.project, self.group, self.pattern).max(1)
    }

    /// Group letter A-H for a group index.
    pub fn group_letter(index: usize) -> char {
        (b'A' + (index % 8) as u8) as char
    }

    /// Current group label (`A`..`H`, bank 1 shows the same letter per original).
    pub fn group_label(&self) -> char {
        Self::group_letter(self.group)
    }

    /// The current sound name (pad name or `SOUND n`).
    pub fn sound_name(&self) -> String {
        self.project
            .groups
            .get(self.group)
            .and_then(|group| group.pads.get(self.pad))
            .and_then(|pad| pad.name.as_deref())
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("SOUND {}", self.pad + 1))
    }

    /// Current group title (group name or its letter).
    pub fn group_name(&self) -> String {
        self.project
            .groups
            .get(self.group)
            .and_then(|group| group.extra.get("name"))
            .and_then(serde_json::Value::as_str)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| self.group_label().to_string())
    }

    /// Apply the engine's sequencer snapshot to the live transport fields.
    pub fn apply_status(&mut self, status: SeqStatus) {
        self.tick = status.tick;
        self.playing = status.playing;
        self.count_in = status.count_in || status.tick < 0.0;
        if self.count_in {
            if self.count_in_recording {
                self.recording = false;
            }
        } else if self.count_in_recording && status.playing {
            self.recording = true;
            self.count_in_recording = false;
            self.ensure_record_take();
        }
        if !status.playing && self.record_take_open && !self.recording {
            self.finish_recording_take();
        }
        if !status.playing && self.recording && self.record_take_open {
            self.finish_recording_take();
        }
        if status.playing && self.recording && !self.count_in && !self.record_take_open {
            self.ensure_record_take();
        }
        if status.playing
            && self.grid_follow
            && matches!(self.page, Page::PatternGrid | Page::GridEdit)
            && let Some(Some(active)) = self
                .project
                .scenes
                .get(self.scene)
                .and_then(|scene| scene.get(self.group))
            && *active == self.pattern
        {
            let grid = self.grid_ticks().max(1);
            let phase = (status.tick.max(0.0) as u32) % self.pattern_ticks();
            let cell = (phase / grid) as usize;
            self.grid_view_first = (cell / 16) * 16;
        }
        if status.playing
            && self.follow
            && self.page == Page::Step
            && let Some(Some(active)) = self
                .project
                .scenes
                .get(self.scene)
                .and_then(|scene| scene.get(self.group))
            && *active == self.pattern
        {
            let grid = self.grid_ticks().max(1);
            let phase = (status.tick.max(0.0) as u32) % self.pattern_ticks();
            self.bank = (phase / grid / 16) as usize;
        }
        if self.song_playing
            && status.playing
            && let Some(song) = self.project.song.clone()
            && !song.is_empty()
        {
            let tick = status.tick.max(0.0);
            let mut cursor = 0.0f64;
            let mut bar = 0usize;
            for (entry, &scene_index) in song.iter().enumerate() {
                let span = f64::from(machinista_seq::scene_ticks(&self.project, scene_index));
                if entry > 0 && tick >= cursor {
                    bar = entry;
                }
                cursor += span;
            }
            let total = cursor;
            if total > 0.0 && tick >= total {
                self.song_playing = false;
                self.playing = false;
            } else {
                bar = bar.min(song.len() - 1);
                if bar != self.song_bar {
                    self.song_bar = bar;
                    let scene_index = song[bar];
                    self.set_scene_display(scene_index);
                }
            }
        }
        if self.clip_transport && status.playing {
            let total = self
                .arrangement_clips()
                .iter()
                .map(|clip| clip.start + clip.length)
                .max()
                .unwrap_or(0);
            if total > 0 && self.tick >= total as f64 {
                self.clip_transport = false;
                self.playing = false;
            } else if self.arranger_follow {
                self.arranger_cursor = self.tick.max(0.0) as i64;
                self.arranger_ensure_view();
            }
        }
    }

    fn set_scene_display(&mut self, index: usize) {
        if index >= self.project.scenes.len() {
            return;
        }
        self.mark_scene_created(index);
        self.scene = index;
        self.scene_bank = index / 16;
        let active = self
            .project
            .scenes
            .get(index)
            .and_then(|scene| scene.get(self.group))
            .copied()
            .flatten()
            .unwrap_or(0);
        self.pattern = active;
        self.pattern_bank = active / 16;
    }

    /// Update only the transport fields used by the live UI from an engine snapshot.
    pub fn sync_status(&mut self, status: SeqStatus) {
        self.apply_status(status);
    }

    /// Pattern-relative position `bar:beat:sixteenth`.
    pub fn position_text(&self) -> String {
        let ticks = i64::from(self.pattern_ticks());
        let tick = self.tick.max(0.0) as i64;
        let phase = tick.rem_euclid(ticks);
        format!(
            "{}:{}:{}",
            phase / 384 + 1,
            (phase % 384) / 96 + 1,
            (phase % 96) / 24 + 1
        )
    }

    /// Transport title matching the original `transport_title` format.
    pub fn transport_text(&self) -> String {
        if self.count_in {
            return "COUNT IN".to_owned();
        }
        let status = if self.playing && self.recording {
            "REC"
        } else if self.playing {
            "PLAY"
        } else if self.recording {
            "ARM"
        } else {
            "STOP"
        };
        let ticks = i64::from(self.pattern_ticks());
        let phase = (self.tick.max(0.0) as i64).rem_euclid(ticks);
        let bar = phase / 384 + 1;
        let total = format_g(self.pattern_steps() as f64 / 16.0);
        format!("{status} P{:02} {bar}/{total} BAR", self.pattern + 1)
    }

    /// The title-row detail: transport/record/count-in plus position.
    pub fn focus_detail(&self) -> String {
        let position = self.position_text();
        if self.count_in {
            format!("COUNT IN {position}")
        } else if self.recording {
            format!("REC {position}")
        } else if self.playing {
            format!("PLAY {position}")
        } else {
            position
        }
    }

    /// Sampler slot for a physical pad in the selected group (`group * 16 + pad`).
    pub fn pad_slot(&self, pad: u8) -> Option<u8> {
        if usize::from(pad) >= 16 || self.group >= self.project.groups.len() {
            return None;
        }
        let slot = self.group.checked_mul(16)?.checked_add(usize::from(pad))?;
        u8::try_from(slot).ok()
    }

    /// Whether a pad in the selected group has a playable sound (sample, MIDI source, plug-in
    /// or a MIDI target).
    pub fn pad_present(&self, pad: usize) -> bool {
        let Some(group) = self.project.groups.get(self.group) else {
            return false;
        };
        let Some(pad_ref) = group.pads.get(pad) else {
            return false;
        };
        pad_has_sound(pad_ref)
    }

    /// Whether a group has any sound/pattern content.
    pub fn group_loaded(&self, index: usize) -> bool {
        let Some(group) = self.project.groups.get(index) else {
            return false;
        };
        group.pads.iter().any(pad_has_sound)
            || group
                .patterns
                .iter()
                .any(|pattern| pattern.iter().any(|lane| lane.iter().any(|on| *on)))
    }

    /// Select a group if it exists.
    pub fn select_group(&mut self, index: usize) -> bool {
        if index < self.project.groups.len() && index < 16 {
            self.group = index;
            self.group_bank = index / 8;
            true
        } else {
            false
        }
    }

    /// Mutable timing settings with the original defaults materialized on first edit.
    pub fn timing_mut(&mut self) -> &mut machinista_core::TimingSettings {
        self.project
            .timing
            .get_or_insert_with(machinista_core::TimingSettings::default)
    }

    /// Toggle the metronome switch.
    pub fn toggle_metronome(&mut self) -> bool {
        let value = !self.metronome();
        self.remember();
        self.timing_mut().metro = Some(value);
        self.dirty = true;
        self.plan_dirty = true;
        value
    }

    /// Adjust the metronome level by `delta`, clamped to 0..=100.
    pub fn adjust_metronome_level(&mut self, delta: i32) -> u8 {
        let current = i32::from(self.metronome_level());
        let value = (current + delta).clamp(0, 100) as u8;
        if value != current as u8 {
            self.remember();
            self.timing_mut().metro_level = Some(value);
        }
        self.dirty = true;
        self.plan_dirty = true;
        value
    }

    /// Cycle count-in bars through 1, 2 and 4 by `delta`.
    pub fn adjust_count_bars(&mut self, delta: i32) -> u8 {
        const VALUES: [u8; 3] = [1, 2, 4];
        let current = self.count_bars();
        let index = VALUES
            .iter()
            .position(|value| *value == current)
            .unwrap_or(0) as i32;
        let next = VALUES[(index + delta).clamp(0, 2) as usize];
        if next != current {
            self.remember();
            self.timing_mut().count_bars = Some(next);
        }
        self.dirty = true;
        self.plan_dirty = true;
        next
    }

    /// Set the record-quantize switch.
    pub fn set_record_quantize(&mut self, value: bool) {
        if self.record_quantize() != value {
            self.remember();
            self.timing_mut().record_quantize = Some(value);
            self.dirty = true;
            self.plan_dirty = true;
        }
    }

    /// Adjust the project tempo in cents, rounded and clamped to 40..=240 BPM.
    ///
    /// A normal step is 1.00 BPM (100 cents); SHIFT is a fine 0.01 BPM step.
    pub fn adjust_tempo(&mut self, delta: i16, fine: bool) -> Option<f64> {
        let increment = if fine { 1i64 } else { 100i64 };
        let current = (self.tempo() * 100.0).round_ties_even() as i64;
        let cents = (current + i64::from(delta) * increment).clamp(4000, 24000);
        let value = cents as f64 / 100.0;
        if (value - self.tempo()).abs() < 1e-9 {
            return None;
        }
        self.remember();
        self.project.tempo =
            serde_json::Number::from_f64(value).unwrap_or_else(|| serde_json::Number::from(120));
        self.dirty = true;
        self.plan_dirty = true;
        Some(value)
    }

    /// Whether a physical pad in the current group is audible under mute/solo rules.
    pub fn pad_audible(&self, pad: usize) -> bool {
        let Some(group) = self.project.groups.get(self.group) else {
            return false;
        };
        let Some(track) = group.pads.get(pad) else {
            return false;
        };
        let any_group_solo = self
            .project
            .groups
            .iter()
            .any(|group| group.solo.unwrap_or(false));
        let group_muted =
            group.mute.unwrap_or(false) || (any_group_solo && !group.solo.unwrap_or(false));
        let any_pad_solo = group.pads.iter().any(Pad::soloed);
        !group_muted && !track.muted() && (!any_pad_solo || track.soloed())
    }

    /// Whether a group is audible under group mute/solo rules.
    pub fn group_audible(&self, index: usize) -> bool {
        let Some(group) = self.project.groups.get(index) else {
            return false;
        };
        let any_group_solo = self
            .project
            .groups
            .iter()
            .any(|group| group.solo.unwrap_or(false));
        !group.mute.unwrap_or(false) && (!any_group_solo || group.solo.unwrap_or(false))
    }

    /// Mark a scene index as created in `scene_created`.
    pub fn mark_scene_created(&mut self, index: usize) {
        if self.project.scene_created.is_none() {
            let mut items = Vec::new();
            for candidate in 0..self.project.scenes.len() {
                if self.scene_created(candidate) {
                    items.push(serde_json::Value::from(candidate));
                }
            }
            self.project.scene_created = Some(serde_json::Value::Array(items));
        }
        if let Some(serde_json::Value::Array(items)) = &mut self.project.scene_created
            && !items.iter().any(|item| item.as_u64() == Some(index as u64))
        {
            items.push(serde_json::Value::from(index));
        }
    }

    /// Whether a scene index is marked created.
    pub fn scene_created(&self, index: usize) -> bool {
        match &self.project.scene_created {
            Some(serde_json::Value::Array(items)) => {
                items.iter().any(|item| item.as_u64() == Some(index as u64))
            }
            _ => {
                index == 0
                    || self
                        .project
                        .scenes
                        .get(index)
                        .is_some_and(|scene| scene.iter().any(Option::is_some))
            }
        }
    }

    /// Whether a pattern index in the current group is marked created or has notes.
    pub fn pattern_created(&self, group: usize, index: usize) -> bool {
        let Some(group_ref) = self.project.groups.get(group) else {
            return false;
        };
        match &group_ref.pattern_created {
            Some(serde_json::Value::Array(items)) => {
                items.iter().any(|item| item.as_u64() == Some(index as u64))
            }
            _ => {
                index == 0
                    || group_ref
                        .patterns
                        .get(index)
                        .is_some_and(|pattern| pattern.iter().any(|lane| lane.iter().any(|on| *on)))
            }
        }
    }

    /// Toggle a pad's mute flag (used by the MUTE view).
    pub fn toggle_pad_mute(&mut self, pad: usize) -> bool {
        let Some(track) = self
            .project
            .groups
            .get_mut(self.group)
            .and_then(|group| group.pads.get_mut(pad))
        else {
            return false;
        };
        let value = !track.muted();
        self.remember();
        if let Some(track) = self
            .project
            .groups
            .get_mut(self.group)
            .and_then(|group| group.pads.get_mut(pad))
        {
            track.mute = Some(value);
        }
        self.dirty = true;
        self.plan_dirty = true;
        value
    }

    /// Toggle a pad's solo flag (used by the SOLO view).
    pub fn toggle_pad_solo(&mut self, pad: usize) -> bool {
        let Some(track) = self
            .project
            .groups
            .get_mut(self.group)
            .and_then(|group| group.pads.get_mut(pad))
        else {
            return false;
        };
        let value = !track.soloed();
        self.remember();
        if let Some(track) = self
            .project
            .groups
            .get_mut(self.group)
            .and_then(|group| group.pads.get_mut(pad))
        {
            track.solo = Some(value);
        }
        self.dirty = true;
        self.plan_dirty = true;
        value
    }

    /// Toggle a group's mute flag (MUTE view + GROUP buttons).
    pub fn toggle_group_mute(&mut self, index: usize) -> bool {
        let Some(group) = self.project.groups.get_mut(index) else {
            return false;
        };
        let value = !group.mute.unwrap_or(false);
        self.remember();
        if let Some(group) = self.project.groups.get_mut(index) {
            group.mute = Some(value);
        }
        self.dirty = true;
        self.plan_dirty = true;
        value
    }

    /// Toggle a group's solo flag (SOLO view + GROUP buttons).
    pub fn toggle_group_solo(&mut self, index: usize) -> bool {
        let Some(group) = self.project.groups.get_mut(index) else {
            return false;
        };
        let value = !group.solo.unwrap_or(false);
        self.remember();
        if let Some(group) = self.project.groups.get_mut(index) {
            group.solo = Some(value);
        }
        self.dirty = true;
        self.plan_dirty = true;
        value
    }

    /// Select a scene (0-based) and follow its active pattern for the current group.
    pub fn select_scene(&mut self, index: usize) -> bool {
        if index >= self.project.scenes.len() {
            return false;
        }
        self.mark_scene_created(index);
        self.scene = index;
        self.scene_bank = index / 16;
        let active = self
            .project
            .scenes
            .get(index)
            .and_then(|scene| scene.get(self.group))
            .copied()
            .flatten()
            .unwrap_or(0);
        self.pattern = active;
        self.pattern_bank = active / 16;
        self.plan_dirty = true;
        true
    }

    /// Set one group's pattern slot in the active scene (`None` clears it to empty).
    pub fn set_scene_slot(&mut self, group: usize, pattern: Option<usize>) -> bool {
        let Some(scene) = self.project.scenes.get(self.scene) else {
            return false;
        };
        if group >= self.project.groups.len() || group >= scene.len() {
            return false;
        }
        if let Some(pattern) = pattern
            && !self
                .project
                .groups
                .get(group)
                .is_some_and(|candidate| pattern < candidate.patterns.len())
        {
            return false;
        }
        if scene[group] == pattern {
            return true;
        }
        self.remember();
        self.project.scenes[self.scene][group] = pattern;
        if let Some(pattern) = pattern
            && group == self.group
        {
            if let Some(group_ref) = self.project.groups.get_mut(group) {
                let created = group_ref
                    .pattern_created
                    .get_or_insert_with(|| serde_json::Value::Array(Vec::new()));
                if let serde_json::Value::Array(items) = created
                    && !items
                        .iter()
                        .any(|item| item.as_u64() == Some(pattern as u64))
                {
                    items.push(serde_json::Value::from(pattern));
                }
            }
            self.pattern = pattern;
            self.pattern_bank = pattern / 16;
        } else if group == self.group && pattern.is_none() {
            self.pattern = 0;
            self.pattern_bank = 0;
        }
        self.dirty = true;
        self.plan_dirty = true;
        true
    }

    /// Select a scene pattern for the current group in the active scene.
    pub fn select_scene_pattern(&mut self, pattern: usize) -> bool {
        if !self.set_scene_slot(self.group, Some(pattern)) {
            return false;
        }
        self.message = "SCENE PATTERN SET".to_owned();
        true
    }

    /// Change the active scene length in steps (coarse 16 steps, fine SHIFT 1 step).
    pub fn adjust_scene_length(&mut self, delta: i32, fine: bool) -> usize {
        let current = machinista_seq::scene_steps(&self.project, self.scene);
        let unit = if fine { 1 } else { 16 };
        let target =
            (current as i64 + i64::from(delta) * unit).clamp(1, MAX_PATTERN_STEPS as i64) as usize;
        if target != current {
            self.remember();
            let mut object = match self.project.scene_lengths.take() {
                Some(serde_json::Value::Object(map)) => map,
                _ => serde_json::Map::new(),
            };
            object.insert(self.scene.to_string(), serde_json::Value::from(target));
            self.project.scene_lengths = Some(serde_json::Value::Object(object));
            self.dirty = true;
            self.plan_dirty = true;
        }
        target
    }

    /// Page the scene bank, extending scene slots in 16-scene banks as needed.
    pub fn ensure_scene_bank(&mut self, bank: usize) -> bool {
        if (bank + 1) * 16 > 1024 {
            self.message = "SCENE BANK LIMIT".to_owned();
            return false;
        }
        let count = (bank + 1) * 16;
        if count > self.project.scenes.len() {
            self.remember();
            let groups = self.project.groups.len();
            while self.project.scenes.len() < count {
                self.project.scenes.push(vec![None; groups]);
            }
            self.dirty = true;
        }
        self.scene_bank = bank;
        true
    }

    /// Group status rows for the current group bank.
    pub fn group_status_rows(&self) -> Vec<GroupStatus> {
        let first = self.group_bank * 8;
        (first..self.project.groups.len().min(first + 8))
            .map(|index| {
                let group = &self.project.groups[index];
                GroupStatus {
                    label: group_display_name(index),
                    muted: group.mute.unwrap_or(false),
                    solo: group.solo.unwrap_or(false),
                    focused: index == self.group,
                    audible: self.group_audible(index),
                }
            })
            .collect()
    }

    /// Project the current state into the display renderer snapshot.
    pub fn screen_state(&self) -> ScreenState {
        match self.page {
            Page::Tempo => self.tempo_screen(),
            Page::RecordSettings => self.record_settings_screen(),
            Page::Group => self.group_screen(),
            Page::Mute | Page::Solo => self.pad_select_screen(),
            Page::Scene => self.scene_screen(),
            Page::Pattern => self.pattern_screen(),
            Page::Browse => self.browse_screen(),
            Page::PresetLoad => self.preset_load_screen(),
            Page::Confirm => self.confirm_screen(),
            Page::Step => self.step_screen(),
            Page::Song => self.song_screen(),
            Page::ClipArranger => self.clip_arranger_screen(),
            Page::Event => self.event_screen(),
            Page::PatternGrid => self.grid_screen(false),
            Page::GridEdit => self.grid_screen(true),
            Page::Project => self.project_screen(),
            _ => self.control_screen(),
        }
    }

    fn common_screen(&self, page: Page) -> ScreenState {
        ScreenState {
            page,
            group: self.group,
            project: self.project.name.clone(),
            tempo: self.tempo(),
            position: self.position_text(),
            transport: self.transport_text(),
            playing: self.playing,
            recording: self.recording,
            count_in: self.count_in,
            metronome: self.metronome(),
            settings_page: false,
            pattern: self.pattern,
            pad: self.pad,
            scene: self.scene,
            title: self.sound_name(),
            detail: self.focus_detail(),
            keys: vec![String::new(); 8],
            group_status: self.group_status_rows(),
            ..ScreenState::default()
        }
    }

    fn control_screen(&self) -> ScreenState {
        let page = self.page;
        let mut state = self.common_screen(page);
        state.title = match self.control_level {
            0 => self.project.name.clone(),
            1 => self.group_name(),
            _ => self.sound_name(),
        };
        state.keys = match self.control_level {
            0 => [
                "MASTER", "GROUP", "SOUND", "", "CHANNEL", "PLUG-IN", "<", ">",
            ]
            .iter()
            .map(|key| (*key).to_owned())
            .collect(),
            1 => [
                "MASTER", "GROUP", "SOUND", "", "CHANNEL", "PLUG-IN", "<", ">",
            ]
            .iter()
            .map(|key| (*key).to_owned())
            .collect(),
            _ => [
                "MASTER", "GROUP", "SOUND", "", "CHANNEL", "PLUG-IN", "<", ">",
            ]
            .iter()
            .map(|key| (*key).to_owned())
            .collect(),
        };
        state.active_left = vec![usize::from(self.control_level)];
        state.active_right = vec![0];
        state.choice = Some("OUTPUT".to_owned());
        let scope = match self.control_level {
            0 => "MASTER".to_owned(),
            1 => format!("GROUP {}", self.group_label()),
            _ => format!("SOUND {}", self.pad + 1),
        };
        let (gain, pan, dest) = self.scope_mix();
        let routing = self.scope_routing();
        let (headings, fields, route_dest) = if self.control_level == 2 && self.channel_page == 4 {
            let pad = self
                .project
                .groups
                .get(self.group)
                .and_then(|group| group.pads.get(self.pad));
            let start = pad.map(Pad::start_frame).unwrap_or(0);
            let end = pad.map(Pad::end_frame).unwrap_or(0);
            (
                "TRIM",
                vec![
                    Some(Field::new("START", start.to_string())),
                    Some(Field::new("END", end.to_string())),
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                ],
                None,
            )
        } else {
            match self.channel_page {
                1 => {
                    let aux_dest = routing
                        .and_then(|routing| routing.aux1_dest.clone())
                        .unwrap_or_else(|| "NONE".to_owned());
                    let level = routing
                        .and_then(|routing| routing.aux1_level.as_ref())
                        .and_then(serde_json::Number::as_f64)
                        .unwrap_or(0.0);
                    let pre = routing
                        .and_then(|routing| routing.aux1_pre)
                        .unwrap_or(false);
                    (
                        "AUX 1",
                        vec![
                            Some(Field::new("aux1 dest", aux_dest.clone())),
                            Some(Field::new("aux1 level", format_gain(level))),
                            Some(Field::new("aux1 pre", if pre { "ON" } else { "OFF" })),
                            None,
                            None,
                            None,
                            None,
                            None,
                        ],
                        Some(aux_dest),
                    )
                }
                2 => {
                    let aux_dest = routing
                        .and_then(|routing| routing.aux2_dest.clone())
                        .unwrap_or_else(|| "NONE".to_owned());
                    let level = routing
                        .and_then(|routing| routing.aux2_level.as_ref())
                        .and_then(serde_json::Number::as_f64)
                        .unwrap_or(0.0);
                    let pre = routing
                        .and_then(|routing| routing.aux2_pre)
                        .unwrap_or(false);
                    (
                        "AUX 2",
                        vec![
                            Some(Field::new("aux2 dest", aux_dest.clone())),
                            Some(Field::new("aux2 level", format_gain(level))),
                            Some(Field::new("aux2 pre", if pre { "ON" } else { "OFF" })),
                            None,
                            None,
                            None,
                            None,
                            None,
                        ],
                        Some(aux_dest),
                    )
                }
                3 if self.control_level == 2 => {
                    let pad = self
                        .project
                        .groups
                        .get(self.group)
                        .and_then(|group| group.pads.get(self.pad));
                    let midi_target = routing
                        .and_then(|routing| routing.midi_target.clone())
                        .unwrap_or_else(|| "NONE".to_owned());
                    let midi_send = routing
                        .and_then(|routing| routing.midi_send)
                        .unwrap_or(false);
                    let note = pad
                        .and_then(Pad::midi_note)
                        .unwrap_or((36 + self.pad as u8).min(127));
                    let channel = pad.map(Pad::midi_channel).unwrap_or(1);
                    (
                        "MIDI",
                        vec![
                            Some(Field::new("INTERNAL TO", midi_target)),
                            Some(Field::new("EXT MIDI", if midi_send { "ON" } else { "OFF" })),
                            Some(Field::new("note", format_note_name(note))),
                            Some(Field::new("channel", channel.to_string())),
                            None,
                            None,
                            None,
                            None,
                        ],
                        Some("MIDI".to_owned()),
                    )
                }
                _ => (
                    ["AUDIO", "AUX 1", "AUX 2", "MIDI"][self.channel_page.min(3)],
                    vec![
                        Some(Field::new("DEST.", dest.clone())),
                        None,
                        Some(Field::new("LEVEL", format_gain(gain))),
                        Some(Field::new("pan", format_pan(pan))),
                        None,
                        None,
                        None,
                        None,
                    ],
                    Some(dest),
                ),
            }
        };
        state.headings = (headings.to_owned(), String::new());
        state.fields = fields;
        state.has_channel_art = self.channel_page == 0;
        state.channel_modules = Some(if self.control_level == 0 {
            vec!["OUTPUT".to_owned(), "GROOVE".to_owned(), "MACRO".to_owned()]
        } else {
            vec![
                "INPUT".to_owned(),
                "OUTPUT".to_owned(),
                "GROOVE".to_owned(),
                "MACRO".to_owned(),
            ]
        });
        state.channel_module = Some("OUTPUT".to_owned());
        state.signal_route = route_dest.map(|dest| (scope, dest));
        state.page_index = self.channel_page;
        state.page_total = if self.control_level == 2 {
            if self.channel_page >= 4 { 5 } else { 4 }
        } else {
            3
        };
        state.message = self.message.clone();
        state
    }

    fn scope_routing(&self) -> Option<&RoutingSettings> {
        match self.control_level {
            0 => self.project.routing.as_ref(),
            1 => self
                .project
                .groups
                .get(self.group)
                .and_then(|group| group.routing.as_ref()),
            _ => self
                .project
                .groups
                .get(self.group)
                .and_then(|group| group.pads.get(self.pad))
                .and_then(|pad| pad.routing.as_ref()),
        }
    }

    fn pad_mut(&mut self) -> Option<&mut Pad> {
        self.project
            .groups
            .get_mut(self.group)?
            .pads
            .get_mut(self.pad)
    }

    /// Edit the focused pad gain (0..=100) by `delta`.
    pub fn adjust_pad_gain(&mut self, delta: i32) -> Option<f64> {
        let current = self
            .project
            .groups
            .get(self.group)
            .and_then(|group| group.pads.get(self.pad))
            .map(Pad::gain_percent)
            .unwrap_or(80.0);
        let value = (current + f64::from(delta)).clamp(0.0, 100.0);
        let pad = self.pad_mut()?;
        pad.gain = Some(serde_json::Number::from(value as i64));
        self.dirty = true;
        self.sampler_dirty = true;
        Some(value)
    }

    /// Edit the focused pad pan (-100..=100) by `delta`.
    pub fn adjust_pad_pan(&mut self, delta: i32) -> Option<f64> {
        let current = self
            .pad_ref()
            .and_then(|pad| pad.routing.as_ref())
            .and_then(|routing| routing.pan.as_ref())
            .and_then(serde_json::Number::as_f64)
            .unwrap_or(0.0);
        let value = (current + f64::from(delta)).clamp(-100.0, 100.0);
        let pad = self.pad_mut()?;
        let routing = pad.routing.get_or_insert_with(RoutingSettings::default);
        routing.pan = Some(serde_json::Number::from_f64(value)?);
        self.dirty = true;
        self.sampler_dirty = true;
        Some(value)
    }

    /// Edit the focused pad MIDI note (0..=127) by `delta`.
    pub fn adjust_pad_note(&mut self, delta: i32) -> Option<u8> {
        let current = i32::from(
            self.pad_ref()
                .and_then(Pad::midi_note)
                .unwrap_or((36 + self.pad as u8).min(127)),
        );
        let value = (current + delta).clamp(0, 127) as u8;
        let pad = self.pad_mut()?;
        pad.note = Some(serde_json::Number::from(value));
        self.dirty = true;
        self.plan_dirty = true;
        self.sampler_dirty = true;
        Some(value)
    }

    /// Edit the focused pad MIDI channel (1..=16) by `delta`.
    pub fn adjust_pad_channel(&mut self, delta: i32) -> Option<u8> {
        let current = i32::from(self.pad_ref().map(Pad::midi_channel).unwrap_or(1));
        let value = (current + delta).clamp(1, 16) as u8;
        let pad = self.pad_mut()?;
        pad.channel = Some(serde_json::Number::from(value));
        self.dirty = true;
        self.sampler_dirty = true;
        Some(value)
    }

    /// Edit the focused pad main routing destination by cycling safe choices.
    pub fn adjust_pad_dest(&mut self, delta: i32) -> Option<String> {
        const CHOICES: [&str; 4] = ["NONE", "PARENT", "MASTER", "CUE"];
        let current = self
            .scope_routing()
            .and_then(|routing| routing.dest.as_deref())
            .unwrap_or("PARENT");
        let index = CHOICES
            .iter()
            .position(|choice| *choice == current)
            .unwrap_or(1) as i32;
        let next = CHOICES[(index + delta).clamp(0, 3) as usize];
        let pad = self.pad_mut()?;
        let routing = pad.routing.get_or_insert_with(RoutingSettings::default);
        routing.dest = Some(next.to_owned());
        self.dirty = true;
        Some(next.to_owned())
    }

    /// Edit the focused pad loop/aux/MIDI send switches.
    pub fn set_pad_midi_send(&mut self, value: bool) -> bool {
        let Some(pad) = self.pad_mut() else {
            return false;
        };
        let routing = pad.routing.get_or_insert_with(RoutingSettings::default);
        routing.midi_send = Some(value);
        self.dirty = true;
        self.sampler_dirty = true;
        true
    }

    /// Edit the focused pad sample trim start/end by encoder steps (100 frames each).
    pub fn adjust_pad_trim(&mut self, start: bool, steps: i32) -> bool {
        const STEP: i64 = 100;
        let Some(pad) = self.pad_ref() else {
            return false;
        };
        if pad.sample_path().is_none() {
            self.message = "NO SAMPLE".to_owned();
            return false;
        }
        let mut first = pad.start_frame() as i64;
        let mut last = pad.end_frame() as i64;
        if last <= first {
            last = first + STEP;
        }
        if start {
            first = (first + i64::from(steps) * STEP).clamp(0, last - 1);
        } else {
            last = (last + i64::from(steps) * STEP).max(first + 1);
        }
        let pad = self.pad_mut().expect("pad exists");
        pad.start = Some(serde_json::Number::from(first));
        pad.end = Some(serde_json::Number::from(last));
        if let Some(zones) = &mut pad.zones {
            for zone in zones {
                zone.start = Some(serde_json::Number::from(first));
                zone.end = Some(serde_json::Number::from(last));
                zone.loop_start = Some(serde_json::Number::from(first));
                zone.loop_end = Some(serde_json::Number::from(last));
            }
        }
        self.dirty = true;
        self.sampler_dirty = true;
        true
    }

    /// Start the single undo transaction for the current recording take.
    pub fn ensure_record_take(&mut self) {
        if !self.record_take_open {
            self.remember();
            self.record_take_open = true;
        }
    }

    /// Whether pad hits should be written to the current pattern right now.
    pub fn is_recording_live(&self) -> bool {
        self.playing && self.recording && !self.count_in
    }

    /// Begin ERASE+REC replace mode: old events are cleared per pad when its first hit lands.
    pub fn begin_replace_recording(&mut self) {
        self.ensure_record_take();
        self.record_replace = true;
        self.record_replace_cleared.clear();
        self.message = "REPLACE".to_owned();
    }

    /// Cancel replace mode back to overdub.
    pub fn cancel_replace(&mut self) {
        self.record_replace = false;
        self.record_replace_cleared.clear();
        self.message = "OVERDUB".to_owned();
    }

    /// Capture a pad press start while recording; returns false when not live.
    pub fn record_press_start(&mut self, pad: usize, velocity: u8) -> bool {
        if !self.is_recording_live() {
            return false;
        }
        self.ensure_record_take();
        if self.record_presses[pad].is_some() {
            let tick = self.tick;
            self.finish_record_press(pad, tick);
        }
        self.record_presses[pad] = Some(RecordPress {
            start_tick: self.tick,
            velocity: velocity.clamp(1, 127),
            group: self.group,
            pattern: self.pattern,
        });
        true
    }

    /// Capture a pad release, quantizing its start and deriving gate length from hold time.
    pub fn record_press_end(&mut self, pad: usize) -> bool {
        let tick = self.tick;
        if self.record_presses[pad].is_none() {
            return false;
        }
        self.finish_record_press(pad, tick);
        true
    }

    fn finish_record_press(&mut self, pad: usize, end_tick: f64) {
        let Some(press) = self.record_presses[pad].take() else {
            return;
        };
        let group = press.group;
        let pattern = press.pattern;
        let pattern_ticks = machinista_seq::pattern_ticks(&self.project, group, pattern).max(1);
        let grid_ticks = machinista_seq::grid_ticks(&self.project).max(1);
        let grid_on = self
            .project
            .timing
            .as_ref()
            .and_then(|timing| timing.grid_on)
            .unwrap_or(true);
        let quantize = self.record_quantize() && grid_on;
        let start = if quantize {
            let units = ((press.start_tick.max(0.0) / f64::from(grid_ticks)) + 0.5).floor();
            (units as u32).saturating_mul(grid_ticks)
        } else {
            press.start_tick.max(0.0).round() as u32
        };
        let start = start % pattern_ticks;
        let elapsed = (end_tick - press.start_tick).max(1.0);
        let length = (elapsed.round() as u32).clamp(1, pattern_ticks);
        if self.record_replace && !self.record_replace_cleared.contains(&pad) {
            let old_targets: Vec<(usize, u32)> = self
                .all_events_for(group, pattern)
                .keys()
                .filter(|(row, _)| *row == pad)
                .copied()
                .collect();
            if !old_targets.is_empty() {
                self.delete_events(group, pattern, &old_targets);
            }
            self.record_replace_cleared.insert(pad);
        }
        let event = NoteEvent {
            velocity: press.velocity.clamp(1, 127),
            probability: 100,
            length: Some(length),
            note: None,
            poly: None,
            chord: None,
            extra: serde_json::Map::new(),
        };
        if self.write_event_at_in(group, pattern, pad, start, event) {
            self.message = "RECORDING".to_owned();
        }
    }

    fn write_event_at_in(
        &mut self,
        group_index: usize,
        pattern: usize,
        pad: usize,
        tick: u32,
        event: NoteEvent,
    ) -> bool {
        let Some(group) = self.project.groups.get_mut(group_index) else {
            return false;
        };
        let inserted = if tick.is_multiple_of(24) {
            let step = (tick / 24) as usize;
            let Some(lane) = group
                .patterns
                .get_mut(pattern)
                .and_then(|pattern| pattern.get_mut(pad))
            else {
                return false;
            };
            if step >= lane.len() {
                return false;
            }
            lane[step] = true;
            group
                .events
                .get_or_insert_with(BTreeMap::new)
                .insert(format!("{pattern}:{pad}:{step}"), event);
            true
        } else {
            group
                .extra_events
                .get_or_insert_with(BTreeMap::new)
                .insert(format!("{pattern}:{pad}:{tick}"), event);
            true
        };
        if inserted {
            let old_group = self.group;
            let old_pattern = self.pattern;
            self.group = group_index;
            self.pattern = pattern;
            self.mark_pattern_created(pattern);
            self.group = old_group;
            self.pattern = old_pattern;
            self.dirty = true;
            self.plan_dirty = true;
        }
        inserted
    }

    /// Finalize all held recording presses and close the take transaction.
    pub fn finish_recording_take(&mut self) {
        let tick = self.tick;
        for pad in 0..16 {
            if self.record_presses[pad].is_some() {
                self.finish_record_press(pad, tick.max(1.0));
            }
        }
        if self.record_take_open || self.record_replace || self.recording {
            self.plan_dirty = true;
        }
        self.record_take_open = false;
        self.record_replace = false;
        self.record_replace_cleared.clear();
        self.recording = false;
        self.count_in_recording = false;
    }

    /// Panic: drop active recording presses without writing new events.
    pub fn cancel_recording(&mut self) {
        self.record_presses = std::array::from_fn(|_| None);
        self.record_take_open = false;
        self.record_replace = false;
        self.record_replace_cleared.clear();
        self.recording = false;
        self.count_in_recording = false;
    }

    /// Save a bounded project snapshot before an edit (max 16 entries).
    pub fn remember(&mut self) {
        self.redo_stack.clear();
        self.undo_stack.push(self.project.clone());
        if self.undo_stack.len() > 16 {
            self.undo_stack.remove(0);
        }
        self.dirty = true;
    }

    /// Restore the previous project snapshot and mark live plan/sampler stale.
    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo_stack.pop() else {
            self.message = "NOTHING TO UNDO".to_owned();
            return false;
        };
        self.redo_stack.push(self.project.clone());
        if self.redo_stack.len() > 16 {
            self.redo_stack.remove(0);
        }
        self.project = previous;
        self.after_history_restore();
        self.message = "UNDO".to_owned();
        true
    }

    /// Reapply the next redo snapshot.
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            self.message = "NOTHING TO REDO".to_owned();
            return false;
        };
        self.undo_stack.push(self.project.clone());
        if self.undo_stack.len() > 16 {
            self.undo_stack.remove(0);
        }
        self.project = next;
        self.after_history_restore();
        self.message = "REDO".to_owned();
        true
    }

    fn after_history_restore(&mut self) {
        self.dirty = true;
        self.plan_dirty = true;
        self.sampler_dirty = true;
        let max_group = self.project.groups.len().saturating_sub(1);
        self.group = self.group.min(max_group);
        self.group_bank = self.group / 8;
        self.pad = self.pad.min(15);
        let max_scene = self.project.scenes.len().saturating_sub(1);
        self.scene = self.scene.min(max_scene);
        let pattern_count = self
            .project
            .groups
            .get(self.group)
            .map(|group| group.patterns.len())
            .unwrap_or(1);
        self.pattern = self.pattern.min(pattern_count.saturating_sub(1));
        let steps = self.pattern_steps();
        self.event_step = self.event_step.min(steps.saturating_sub(1));
        let cells = self.step_cell_count();
        self.grid_step = self.grid_step.min(cells.saturating_sub(1));
        self.bank = self.bank.min(cells.saturating_sub(1) / 16);
        self.grid_selected.clear();
    }

    /// Lane length for the EVENT screen / step-event cursor.
    pub fn lane_len_for_step_event(&self) -> usize {
        self.lane_len()
    }

    fn lane_len(&self) -> usize {
        self.project
            .groups
            .get(self.group)
            .and_then(|group| group.patterns.get(self.pattern))
            .and_then(|pattern| pattern.get(self.pad))
            .map(Vec::len)
            .unwrap_or(1)
            .max(1)
    }

    /// The EVENT-screen cursor step clamped to the current lane.
    pub fn current_event_step(&self) -> usize {
        self.event_step.min(self.lane_len().saturating_sub(1))
    }

    /// The event at `(pad, tick)` in the current group/pattern, if the lane is on.
    pub fn event_at(&self, pad: usize, tick: u32) -> Option<NoteEvent> {
        let group = self.project.groups.get(self.group)?;
        if !tick.is_multiple_of(24) {
            return group
                .extra_events
                .as_ref()
                .and_then(|extra| extra.get(&format!("{}:{pad}:{tick}", self.pattern)))
                .cloned();
        }
        let step = (tick / 24) as usize;
        let on = group
            .patterns
            .get(self.pattern)
            .and_then(|pattern| pattern.get(pad))
            .and_then(|lane| lane.get(step))
            .copied()
            .unwrap_or(false);
        if !on {
            return None;
        }
        Some(
            group
                .events
                .as_ref()
                .and_then(|events| events.get(&format!("{}:{pad}:{step}", self.pattern)))
                .cloned()
                .unwrap_or_else(default_note_event),
        )
    }

    /// All active events in the current pattern keyed by (pad, tick).
    pub fn all_events(&self) -> BTreeMap<(usize, u32), NoteEvent> {
        self.all_events_for(self.group, self.pattern)
    }

    /// All active events in a specific group/pattern keyed by (pad, tick).
    pub fn all_events_for(
        &self,
        group_index: usize,
        pattern: usize,
    ) -> BTreeMap<(usize, u32), NoteEvent> {
        let mut result = BTreeMap::new();
        let Some(group) = self.project.groups.get(group_index) else {
            return result;
        };
        let steps = machinista_seq::pattern_steps(&self.project, group_index, pattern);
        if let Some(pattern_ref) = group.patterns.get(pattern) {
            for (pad, lane) in pattern_ref.iter().enumerate() {
                for (step, on) in lane.iter().enumerate().take(steps) {
                    if !*on {
                        continue;
                    }
                    let key = format!("{pattern}:{pad}:{step}");
                    let event = group
                        .events
                        .as_ref()
                        .and_then(|events| events.get(&key))
                        .cloned()
                        .unwrap_or_else(default_note_event);
                    result.insert((pad, step as u32 * 24), event);
                }
            }
        }
        let pattern_ticks = machinista_seq::pattern_ticks(&self.project, group_index, pattern);
        if let Some(extra) = &group.extra_events {
            for (key, event) in extra {
                if let Some((pat, pad, tick)) = parse_event_key(key)
                    && pat == pattern
                    && tick < pattern_ticks
                {
                    result.insert((pad, tick), event.clone());
                }
            }
        }
        result
    }

    /// Insert or replace one event at `(pad, tick)` in the current group/pattern.
    pub fn write_event_at(&mut self, pad: usize, tick: u32, event: NoteEvent) -> bool {
        let group = self.group;
        let pattern = self.pattern;
        self.write_event_at_in(group, pattern, pad, tick, event)
    }

    /// Remove one event at `(pad, tick)` from the current pattern; returns true when present.
    pub fn remove_event_at(&mut self, pad: usize, tick: u32) -> bool {
        let pattern = self.pattern;
        let Some(group) = self.project.groups.get_mut(self.group) else {
            return false;
        };
        let mut removed = false;
        if tick.is_multiple_of(24) {
            let step = (tick / 24) as usize;
            if let Some(lane) = group
                .patterns
                .get_mut(pattern)
                .and_then(|pattern| pattern.get_mut(pad))
                && let Some(on) = lane.get_mut(step)
            {
                if *on {
                    removed = true;
                }
                *on = false;
            }
            if let Some(events) = group.events.as_mut()
                && events.remove(&format!("{pattern}:{pad}:{step}")).is_some()
            {
                removed = true;
            }
        } else if let Some(extra) = group.extra_events.as_mut()
            && extra.remove(&format!("{pattern}:{pad}:{tick}")).is_some()
        {
            removed = true;
        }
        if removed {
            self.dirty = true;
            self.plan_dirty = true;
        }
        removed
    }

    /// Delete events by identity from a specific group/pattern (used by confirmations).
    pub fn delete_events(
        &mut self,
        group: usize,
        pattern: usize,
        targets: &[(usize, u32)],
    ) -> usize {
        let Some(group_ref) = self.project.groups.get_mut(group) else {
            return 0;
        };
        let mut count = 0;
        for (pad, tick) in targets {
            let pad = *pad;
            let tick = *tick;
            let mut removed = false;
            if tick.is_multiple_of(24) {
                let step = (tick / 24) as usize;
                if let Some(lane) = group_ref
                    .patterns
                    .get_mut(pattern)
                    .and_then(|pattern| pattern.get_mut(pad))
                    && let Some(on) = lane.get_mut(step)
                {
                    if *on {
                        removed = true;
                    }
                    *on = false;
                }
                if let Some(events) = group_ref.events.as_mut()
                    && events.remove(&format!("{pattern}:{pad}:{step}")).is_some()
                {
                    removed = true;
                }
            } else if let Some(extra) = group_ref.extra_events.as_mut()
                && extra.remove(&format!("{pattern}:{pad}:{tick}")).is_some()
            {
                removed = true;
            }
            if removed {
                count += 1;
            }
        }
        if count > 0 {
            self.dirty = true;
            self.plan_dirty = true;
        }
        count
    }

    /// Delete the EVENT-screen event at `(pad, step)` for group/pattern.
    pub fn delete_event_step(
        &mut self,
        group: usize,
        pattern: usize,
        pad: usize,
        step: usize,
    ) -> bool {
        self.delete_events(group, pattern, &[(pad, step as u32 * 24)]) > 0
    }

    /// Edit the EVENT screen's selected field with the master encoder.
    pub fn adjust_event_field(&mut self, field: usize, delta: i32) -> bool {
        match field {
            0 => {
                let max = self.lane_len().saturating_sub(1) as i64;
                self.event_step =
                    (self.current_event_step() as i64 + i64::from(delta)).clamp(0, max) as usize;
                false
            }
            1 => {
                self.remember();
                let pattern = self.pattern;
                let pad = self.pad;
                let step = self.current_event_step();
                if let Some(group) = self.project.groups.get_mut(self.group) {
                    let key = format!("{pattern}:{pad}:{step}");
                    let event = group
                        .events
                        .get_or_insert_with(BTreeMap::new)
                        .entry(key)
                        .or_insert_with(default_note_event);
                    event.velocity = (i32::from(event.velocity) + delta).clamp(1, 127) as u8;
                }
                self.plan_dirty = true;
                true
            }
            _ => {
                self.remember();
                let pattern = self.pattern;
                let pad = self.pad;
                let step = self.current_event_step();
                if let Some(group) = self.project.groups.get_mut(self.group) {
                    let key = format!("{pattern}:{pad}:{step}");
                    let event = group
                        .events
                        .get_or_insert_with(BTreeMap::new)
                        .entry(key)
                        .or_insert_with(default_note_event);
                    event.probability = (i32::from(event.probability) + delta).clamp(0, 100) as u8;
                }
                self.plan_dirty = true;
                true
            }
        }
    }

    /// Scene duplicate (inserts a copy after `scene` and selects it).
    pub fn duplicate_scene(&mut self, scene: usize) -> bool {
        if scene >= self.project.scenes.len() || self.project.scenes.len() >= 1024 {
            self.message = "SCENE LIMIT".to_owned();
            return false;
        }
        if self.project.validate("the project").is_err() {
            return false;
        }
        let cloned = self.project.scenes[scene].clone();
        self.mark_scene_created(scene);
        self.remember();
        self.project.scenes.insert(scene + 1, cloned);
        while !self.project.scenes.len().is_multiple_of(16) {
            self.project
                .scenes
                .push(vec![None; self.project.groups.len()]);
        }
        if let Some(serde_json::Value::Array(items)) = self.project.scene_created.as_mut() {
            for item in items.iter_mut() {
                if let Some(index) = item.as_u64()
                    && index > scene as u64
                {
                    *item = serde_json::Value::from(index + 1);
                }
            }
            items.push(serde_json::Value::from(scene + 1));
        }
        if let Some(serde_json::Value::Object(map)) = self.project.scene_lengths.as_mut() {
            let mut shifted = serde_json::Map::new();
            for (key, value) in map.iter() {
                if let Ok(index) = key.parse::<usize>() {
                    let next = if index > scene { index + 1 } else { index };
                    shifted.insert(next.to_string(), value.clone());
                }
            }
            if let Some(value) = map.get(&scene.to_string()) {
                shifted.insert((scene + 1).to_string(), value.clone());
            }
            *map = shifted;
        }
        if let Some(song) = self.project.song.as_mut() {
            for entry in song.iter_mut() {
                if *entry > scene {
                    *entry += 1;
                }
            }
        }
        self.select_scene(scene + 1);
        self.dirty = true;
        true
    }

    /// Clear all clips in one scene.
    pub fn clear_scene(&mut self, scene: usize) -> bool {
        if scene >= self.project.scenes.len() {
            return false;
        }
        self.remember();
        self.project.scenes[scene] = vec![None; self.project.groups.len()];
        self.dirty = true;
        self.plan_dirty = true;
        if self.scene == scene {
            self.pattern = 0;
            self.pattern_bank = 0;
        }
        self.message = "SCENE CLIPS CLEARED".to_owned();
        true
    }

    /// Insert the current scene into the song list.
    pub fn song_insert(&mut self) -> bool {
        let song = self.project.song.get_or_insert_with(Vec::new);
        if song.len() >= 1024 {
            self.message = "SONG FULL".to_owned();
            return false;
        }
        let index = (self.song_index + if self.shift { 0 } else { 1 }).min(song.len());
        self.remember();
        let song = self.project.song.get_or_insert_with(Vec::new);
        song.insert(index, self.scene);
        self.song_index = index;
        self.song_bar = self.song_bar.min(song.len().saturating_sub(1));
        self.plan_dirty = true;
        true
    }

    /// Remove a song entry.
    pub fn song_remove(&mut self, index: usize) -> bool {
        let Some(song) = self.project.song.as_ref() else {
            return false;
        };
        if index >= song.len() {
            return false;
        }
        self.remember();
        if let Some(song) = self.project.song.as_mut() {
            song.remove(index);
        }
        let len = self.project.song.as_ref().map(Vec::len).unwrap_or(0);
        self.song_index = self.song_index.min(len.saturating_sub(1));
        self.song_bar = self.song_bar.min(len.saturating_sub(1));
        self.plan_dirty = true;
        true
    }

    /// Move the selected song entry by `delta` positions (for SHIFT + master/E8 reordering).
    pub fn song_move_selected(&mut self, delta: i32) -> bool {
        let Some(song) = self.project.song.as_ref() else {
            return false;
        };
        let len = song.len();
        if len < 2 || delta == 0 {
            return false;
        }
        let from = self.song_index.min(len - 1);
        let to = (from as i64 + i64::from(delta)).clamp(0, len as i64 - 1) as usize;
        if to == from {
            return false;
        }
        self.remember();
        if let Some(song) = self.project.song.as_mut() {
            let item = song.remove(from);
            song.insert(to, item);
        }
        self.song_index = to;
        self.song_bar = to;
        self.dirty = true;
        self.plan_dirty = true;
        true
    }

    /// Select a song entry with the master encoder.
    pub fn song_select(&mut self, delta: i32) {
        let len = self.project.song.as_ref().map(Vec::len).unwrap_or(0);
        if len == 0 {
            self.song_index = 0;
            self.song_bar = 0;
            return;
        }
        self.song_index =
            (self.song_index as i64 + i64::from(delta)).clamp(0, len as i64 - 1) as usize;
        self.song_bar = self.song_index;
    }

    /// SONG screen snapshot.
    pub fn song_screen(&self) -> ScreenState {
        let mut state = self.common_screen(Page::Song);
        state.keys = ["INSERT", "PLAY", "DELETE", "", "", "", "", "CLIPS"]
            .iter()
            .map(|key| (*key).to_owned())
            .collect();
        state.headings = ("SONG".to_owned(), "SONG".to_owned());
        state.fields = vec![
            Some(Field::new("SELECT", (self.song_index + 1).to_string())),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        let song = self.project.song.clone().unwrap_or_default();
        state.arrangement = Some(machinista_controller::mk2::screens::ArrangementView {
            song: song.clone(),
            index: self.song_index,
            play: if self.song_playing {
                Some(self.song_bar)
            } else {
                None
            },
        });
        let body = vec![
            format!("{} SCENES", song.len()),
            if song.is_empty() {
                "EMPTY ARRANGEMENT".to_owned()
            } else {
                let index = self.song_index.min(song.len() - 1);
                format!("POS {} SCENE {}", index + 1, song[index] + 1)
            },
            if self.song_playing {
                "PLAY SONG".to_owned()
            } else {
                "STOP SONG".to_owned()
            },
        ];
        state.utility = Some(machinista_controller::mk2::screens::UtilityView {
            header: format!("SONG {}:{:02}", self.group_label(), self.pad + 1),
            body,
            footer: self.message.clone(),
        });
        state.page_total = 1;
        state.message = self.message.clone();
        state
    }

    /// Clip arranger clips from the current arrangement.
    pub fn arrangement_clips(&self) -> Vec<Clip> {
        self.project
            .arrangement
            .as_ref()
            .and_then(|arrangement| arrangement.clips.clone())
            .unwrap_or_default()
    }

    /// Tick position text (`bar:beat:sixteenth`).
    pub fn tick_position_text(tick: i64) -> String {
        let tick = tick.max(0);
        format!(
            "{}:{}:{}",
            tick / 384 + 1,
            (tick % 384) / 96 + 1,
            (tick % 96) / 24 + 1
        )
    }

    /// Tick duration text (`N BAR` or `N BEAT`).
    pub fn tick_duration_text(tick: i64) -> String {
        if tick % 384 == 0 {
            format!("{} BAR", format_g(tick as f64 / 384.0))
        } else {
            format!("{} BEAT", format_g(tick as f64 / 96.0))
        }
    }

    /// Selected clip in the arrangement.
    pub fn selected_clip(&self) -> Option<Clip> {
        let id = self.arranger_id.as_ref()?;
        self.arrangement_clips()
            .into_iter()
            .find(|clip| clip.id == *id)
    }

    /// Sync arranger selection id to the clip at the cursor in the arranger group.
    pub fn arranger_sync_selection(&mut self) {
        if let Some(clip) = self.selected_clip()
            && clip.group as usize == self.arranger_group
        {
            return;
        }
        let found = self
            .arrangement_clips()
            .into_iter()
            .find(|clip| {
                clip.group as usize == self.arranger_group
                    && clip.start <= self.arranger_cursor
                    && self.arranger_cursor < clip.start + clip.length
            })
            .map(|clip| clip.id);
        self.arranger_id = found;
    }

    /// Open CLIP ARRANGER for the current group/cursor.
    pub fn arranger_open(&mut self) {
        self.arranger_group = self.group;
        self.page = Page::ClipArranger;
        self.message.clear();
        self.arranger_sync_selection();
    }

    /// Keep the arranger cursor within the visible window.
    pub fn arranger_ensure_view(&mut self) {
        if self.arranger_cursor < self.arranger_first
            || self.arranger_cursor >= self.arranger_first + self.arranger_zoom
        {
            self.arranger_first =
                (self.arranger_cursor / self.arranger_zoom.max(1)) * self.arranger_zoom.max(1);
        }
    }

    /// Rows shown in the arranger footer.
    pub fn arranger_rows(&self) -> Vec<Field> {
        let selected = self.selected_clip();
        let clips: Vec<Clip> = self
            .arrangement_clips()
            .into_iter()
            .filter(|clip| clip.group as usize == self.arranger_group)
            .collect();
        let index = selected
            .as_ref()
            .and_then(|clip| clips.iter().position(|item| item.id == clip.id))
            .map(|index| index + 1)
            .unwrap_or(0);
        let active_pattern = self
            .project
            .scenes
            .get(self.scene)
            .and_then(|scene| scene.get(self.arranger_group))
            .copied()
            .flatten()
            .unwrap_or(if self.arranger_group == self.group {
                self.pattern
            } else {
                0
            });
        let group_name = self
            .project
            .groups
            .get(self.arranger_group)
            .map(|group| {
                group
                    .extra
                    .get("name")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .unwrap_or_else(|| group_display_name(self.arranger_group))
            })
            .unwrap_or_else(|| group_display_name(self.arranger_group));
        let grid_label = match self.arranger_grid {
            24 => "1/16",
            48 => "1/8",
            96 => "1/4",
            192 => "1/2",
            _ => "1 BAR",
        };
        vec![
            Field::new("GROUP", group_name),
            Field::new(
                "CLIP",
                format!(
                    "{}/{}",
                    if selected.is_some() {
                        index.to_string()
                    } else {
                        "NEW".to_owned()
                    },
                    clips.len()
                ),
            ),
            Field::new(
                "START",
                Self::tick_position_text(
                    selected
                        .as_ref()
                        .map_or(self.arranger_cursor, |clip| clip.start),
                ),
            ),
            Field::new(
                "LENGTH",
                selected
                    .as_ref()
                    .map(|clip| Self::tick_duration_text(clip.length))
                    .unwrap_or_else(|| "-".to_owned()),
            ),
            Field::new(
                "PATTERN",
                (selected
                    .as_ref()
                    .map(|clip| clip.pattern as usize + 1)
                    .unwrap_or(active_pattern + 1))
                .to_string(),
            ),
            Field::new(
                "OFFSET",
                Self::tick_position_text(selected.as_ref().map_or(0, |clip| clip.offset)),
            ),
            Field::new("GRID", grid_label),
            Field::new("ZOOM", Self::tick_duration_text(self.arranger_zoom)),
        ]
    }

    /// CLIP ARRANGER snapshot.
    pub fn clip_arranger_screen(&self) -> ScreenState {
        let mut state = self.common_screen(Page::ClipArranger);
        state.keys = [
            "BACK",
            "ADD",
            "COPY",
            "DELETE",
            "PLAY",
            "FOLLOW",
            "SCENES",
            "FROM SONG",
        ]
        .iter()
        .map(|key| (*key).to_owned())
        .collect();
        state.headings = ("CLIP ARRANGER".to_owned(), "CLIP ARRANGER".to_owned());
        state.active_right = if self.arranger_follow {
            vec![1]
        } else {
            Vec::new()
        };
        let first = self.arranger_first;
        let last = first + self.arranger_zoom;
        let group_first = (self.arranger_group / 8) * 8;
        let group_end = (group_first + 8).min(self.project.groups.len());
        let groups: Vec<(usize, String)> = (group_first..group_end)
            .map(|index| (index, group_display_name(index)))
            .collect();
        let all_clips = self.arrangement_clips();
        let clips: Vec<(usize, f64, f64, String, bool)> = all_clips
            .iter()
            .filter(|clip| {
                let group = clip.group as usize;
                group >= group_first
                    && group < group_first + 8
                    && clip.start < last
                    && clip.start + clip.length > first
            })
            .map(|clip| {
                (
                    clip.group as usize,
                    clip.start as f64,
                    clip.length as f64,
                    clip.id.clone(),
                    self.arranger_id.as_deref() == Some(clip.id.as_str()),
                )
            })
            .collect();
        let selected = self.selected_clip();
        let selected_summary = selected.as_ref().map(|clip| {
            let links = all_clips
                .iter()
                .filter(|other| other.group == clip.group && other.pattern == clip.pattern)
                .count();
            machinista_controller::mk2::screens::ClipSummary {
                group: clip.group as usize,
                pattern: clip.pattern as usize,
                start: clip.start as f64,
                length: clip.length as f64,
                offset: clip.offset as f64,
                links,
            }
        });
        let rows = self.arranger_rows();
        state.fields = rows.iter().cloned().map(Some).collect();
        let selected_start = selected
            .as_ref()
            .map(|clip| Self::tick_position_text(clip.start))
            .unwrap_or_else(|| Self::tick_position_text(self.arranger_cursor));
        state.utility = Some(machinista_controller::mk2::screens::UtilityView {
            header: format!("CLIP ARRANGER  {}:{:02}", self.group_label(), self.pad + 1),
            body: vec![
                if selected.is_some() {
                    "START".to_owned()
                } else {
                    "ADD AT".to_owned()
                },
                selected_start,
                "ARROWS: FIELD".to_owned(),
            ],
            footer: "ENC CHANGE / PUSH EDIT".to_owned(),
        });
        state.clip_arranger = Some(machinista_controller::mk2::screens::ClipArrangerView {
            first: first as f64,
            last: last as f64,
            groups,
            clips,
            selected: selected_summary,
            group: self.arranger_group,
            cursor: self.arranger_cursor as f64,
            phase: if self.clip_transport {
                Some(self.tick.max(0.0))
            } else {
                None
            },
            follow: self.arranger_follow,
            rows,
            field: self.arranger_field,
        });
        state.page_total = 1;
        state.message = self.message.clone();
        state
    }

    fn fresh_clip_id(existing: &[Clip]) -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos() as u64)
            .unwrap_or(0);
        loop {
            let value = nanos
                ^ COUNTER
                    .fetch_add(1, Ordering::Relaxed)
                    .wrapping_mul(0x9e37_79b9_7f4a_7c15);
            let id = format!("{value:032x}");
            if !existing.iter().any(|clip| clip.id == id) {
                return id;
            }
        }
    }

    fn commit_clips(&mut self, clips: Vec<Clip>, mode: &str) -> bool {
        let mut candidate = self.project.clone();
        let arrangement = candidate.arrangement.get_or_insert_with(|| Arrangement {
            mode: None,
            clips: None,
            extra: serde_json::Map::new(),
        });
        arrangement.mode = Some(mode.to_owned());
        arrangement.clips = Some(clips);
        if let Err(error) = candidate.validate("the project") {
            self.message = error.to_string().to_uppercase();
            return false;
        }
        self.remember();
        self.project.arrangement = candidate.arrangement;
        self.plan_dirty = true;
        true
    }

    /// Add a clip at the arranger cursor using the active pattern for the group.
    pub fn arranger_add(&mut self) -> bool {
        let clips = self.arrangement_clips();
        if clips.len() >= MAX_CLIPS {
            self.message = "CLIP LIMIT".to_owned();
            return false;
        }
        let pattern = self
            .project
            .scenes
            .get(self.scene)
            .and_then(|scene| scene.get(self.arranger_group))
            .copied()
            .flatten()
            .unwrap_or(if self.arranger_group == self.group {
                self.pattern
            } else {
                0
            });
        let length =
            machinista_seq::pattern_ticks(&self.project, self.arranger_group, pattern) as i64;
        let id = Self::fresh_clip_id(&clips);
        let clip = Clip {
            id: id.clone(),
            group: self.arranger_group as i64,
            pattern: pattern as i64,
            start: self.arranger_cursor,
            length: length.max(24),
            offset: 0,
            extra: serde_json::Map::new(),
        };
        let mut next = clips;
        next.push(clip);
        if self.commit_clips(next, "CLIPS") {
            self.arranger_id = Some(id);
            self.message = "CLIP ADDED".to_owned();
            return true;
        }
        false
    }

    /// Duplicate the selected clip after its end (bumping past overlaps).
    pub fn arranger_duplicate(&mut self) -> bool {
        let Some(clip) = self.selected_clip() else {
            self.message = "SELECT A CLIP".to_owned();
            return false;
        };
        let mut clips = self.arrangement_clips();
        if clips.len() >= MAX_CLIPS {
            self.message = "CLIP LIMIT".to_owned();
            return false;
        }
        let mut start = clip.start + clip.length;
        let mut others: Vec<&Clip> = clips
            .iter()
            .filter(|other| other.group == clip.group)
            .collect();
        others.sort_by_key(|other| other.start);
        for other in others {
            if start < other.start + other.length && start + clip.length > other.start {
                start = other.start + other.length;
            }
        }
        let id = Self::fresh_clip_id(&clips);
        let new_clip = Clip {
            id: id.clone(),
            group: clip.group,
            pattern: clip.pattern,
            start,
            length: clip.length,
            offset: clip.offset,
            extra: clip.extra.clone(),
        };
        clips.push(new_clip);
        if self.commit_clips(clips, "CLIPS") {
            self.arranger_id = Some(id);
            self.arranger_cursor = start;
            self.arranger_ensure_view();
            self.message = "CLIP DUPLICATED".to_owned();
            return true;
        }
        false
    }

    /// Delete the selected clip.
    pub fn arranger_delete_clip(&mut self, id: &str) -> bool {
        let mut clips = self.arrangement_clips();
        let before = clips.len();
        clips.retain(|clip| clip.id != id);
        if clips.len() == before {
            return false;
        }
        if self.commit_clips(clips, "CLIPS") {
            self.arranger_id = None;
            self.message = "CLIP DELETED".to_owned();
            return true;
        }
        false
    }

    /// Edit a field of the selected clip by `delta` grid/tick steps.
    pub fn arranger_adjust_clip(&mut self, field: usize, delta: i32, fine: bool) -> bool {
        let Some(selected) = self.selected_clip() else {
            if field == 0 {
                let unit = if fine { 24 } else { self.arranger_grid };
                self.arranger_cursor =
                    (self.arranger_cursor + i64::from(delta) * unit).clamp(0, MAX_CLIP_TICKS - 1);
                self.arranger_ensure_view();
                return true;
            }
            return false;
        };
        let mut clips = self.arrangement_clips();
        let Some(index) = clips.iter().position(|clip| clip.id == selected.id) else {
            return false;
        };
        let unit = if fine { 24 } else { self.arranger_grid };
        let group = selected.group as usize;
        let pattern = selected.pattern as usize;
        let pattern_ticks = machinista_seq::pattern_ticks(&self.project, group, pattern) as i64;
        let pattern_count = self
            .project
            .groups
            .get(group)
            .map(|group| group.patterns.len())
            .unwrap_or(1) as i64;
        let clip = &mut clips[index];
        let next = match field {
            0 => {
                let value =
                    (clip.start + i64::from(delta) * unit).clamp(0, MAX_CLIP_TICKS - clip.length);
                clip.start = value;
                true
            }
            1 => {
                let value =
                    (clip.length + i64::from(delta) * unit).clamp(24, MAX_CLIP_TICKS - clip.start);
                clip.length = value;
                true
            }
            2 => {
                let value = (clip.pattern + i64::from(delta)).clamp(0, pattern_count - 1);
                clip.pattern = value;
                true
            }
            3 => {
                let value = (clip.offset + i64::from(delta) * unit)
                    .clamp(0, pattern_ticks.saturating_sub(1).max(0));
                clip.offset = value;
                true
            }
            _ => false,
        };
        if !next || clips[index] == selected {
            return false;
        }
        let new_start = clips[index].start;
        if self.commit_clips(clips, "CLIPS") {
            self.arranger_cursor = new_start;
            self.arranger_ensure_view();
            true
        } else {
            false
        }
    }

    /// Select the previous/next clip in the arranger group.
    pub fn arranger_select_clip(&mut self, delta: i32) {
        let mut clips: Vec<Clip> = self
            .arrangement_clips()
            .into_iter()
            .filter(|clip| clip.group as usize == self.arranger_group)
            .collect();
        clips.sort_by_key(|clip| clip.start);
        if clips.is_empty() {
            self.arranger_id = None;
            return;
        }
        let current = self
            .arranger_id
            .as_ref()
            .and_then(|id| clips.iter().position(|clip| clip.id == *id))
            .map(|index| index as i32)
            .unwrap_or(-1);
        let next = (current + delta).clamp(0, clips.len() as i32 - 1) as usize;
        self.arranger_id = Some(clips[next].id.clone());
        self.arranger_cursor = clips[next].start;
        self.arranger_ensure_view();
    }

    /// Select the arranger group.
    pub fn arranger_select_group(&mut self, delta: i32) {
        let max = self.project.groups.len().saturating_sub(1) as i64;
        self.arranger_group =
            (self.arranger_group as i64 + i64::from(delta)).clamp(0, max) as usize;
        self.arranger_id = None;
        self.arranger_sync_selection();
    }

    /// Build a clip arrangement from the current scene song.
    pub fn arranger_from_song(&mut self) -> bool {
        let song = self.project.song.clone().unwrap_or_default();
        if song.is_empty() {
            self.message = "SCENE SONG IS EMPTY".to_owned();
            return false;
        }
        let mut existing = Vec::new();
        let mut cursor = 0i64;
        for scene in song {
            let Some(slots) = self.project.scenes.get(scene) else {
                continue;
            };
            let span = i64::from(machinista_seq::scene_ticks(&self.project, scene));
            for (group, pattern) in slots.iter().enumerate() {
                if let Some(pattern) = pattern {
                    let id = Self::fresh_clip_id(&existing);
                    let clip = Clip {
                        id: id.clone(),
                        group: group as i64,
                        pattern: *pattern as i64,
                        start: cursor,
                        length: span.max(24),
                        offset: 0,
                        extra: serde_json::Map::new(),
                    };
                    existing.push(clip);
                }
            }
            cursor += span;
        }
        if existing.is_empty() {
            self.message = "SCENE SONG IS EMPTY".to_owned();
            return false;
        }
        if self.commit_clips(existing, "CLIPS") {
            self.arranger_cursor = 0;
            self.arranger_first = 0;
            self.arranger_id = None;
            self.arranger_sync_selection();
            self.message = "SCENE SONG COPIED".to_owned();
            true
        } else {
            false
        }
    }

    /// EVENT screen snapshot.
    pub fn event_screen(&self) -> ScreenState {
        let mut state = self.common_screen(Page::Event);
        state.keys = ["PREV", "NEXT", "DELETE", "", "", "", "", ""]
            .iter()
            .map(|key| (*key).to_owned())
            .collect();
        state.headings = ("EVENT".to_owned(), "EVENT".to_owned());
        let step = self.current_event_step();
        let on = self
            .project
            .groups
            .get(self.group)
            .and_then(|group| group.patterns.get(self.pattern))
            .and_then(|pattern| pattern.get(self.pad))
            .and_then(|lane| lane.get(step))
            .copied()
            .unwrap_or(false);
        let event = self
            .project
            .groups
            .get(self.group)
            .and_then(|group| group.events.as_ref())
            .and_then(|events| events.get(&format!("{}:{}:{step}", self.pattern, self.pad)))
            .cloned()
            .unwrap_or_else(default_note_event);
        let mut body = Vec::new();
        let step_line = format!("STEP {} {}", step + 1, if on { "ON" } else { "OFF" });
        let vel_line = format!("VEL {}", event.velocity);
        let prob_line = format!("PROB {}%", event.probability);
        for (index, line) in [step_line, vel_line, prob_line].into_iter().enumerate() {
            body.push(format!(
                "{}{}",
                if index == self.event_field { ">" } else { " " },
                line
            ));
        }
        state.utility = Some(UtilityView {
            header: format!("EVENT {}:{:02}", self.group_label(), self.pad + 1),
            body,
            footer: String::new(),
        });
        state.page_total = 1;
        state
    }

    /// Cursor tick in the pattern grid.
    pub fn grid_cursor_tick(&self) -> u32 {
        self.grid_step as u32 * self.grid_ticks()
    }

    /// Event identities under the current grid cursor (empty when no event there).
    pub fn grid_cursor_targets(&self) -> Vec<(usize, u32)> {
        let tick = self.grid_cursor_tick();
        if self.event_at(self.pad, tick).is_some() {
            vec![(self.pad, tick)]
        } else {
            Vec::new()
        }
    }

    /// Current edit targets: selected events, else the event under the cursor, else the EVENT row.
    pub fn grid_targets(&self) -> Vec<(usize, u32)> {
        if !self.grid_selected.is_empty() {
            let events = self.all_events();
            return self
                .grid_selected
                .iter()
                .copied()
                .filter(|identity| events.contains_key(identity))
                .collect();
        }
        let cursor = self.grid_cursor_targets();
        if !cursor.is_empty() {
            return cursor;
        }
        if self.page == Page::Event {
            let tick = self.current_event_step() as u32 * 24;
            if self.event_at(self.pad, tick).is_some() {
                return vec![(self.pad, tick)];
            }
        }
        Vec::new()
    }

    /// Open PATTERN GRID from the PATTERN page, placing the cursor on the first event step.
    pub fn open_pattern_grid(&mut self) {
        let unit = self.grid_ticks();
        let cells = self.step_cell_count();
        let step = (self.event_step * 24 / unit as usize).min(cells.saturating_sub(1));
        self.grid_step = step;
        self.grid_selected.clear();
        self.grid_view_first = 0;
        self.grid_step = self.grid_step.min(cells.saturating_sub(1));
        self.grid_note = self
            .event_at(self.pad, self.grid_cursor_tick())
            .and_then(|event| event.note)
            .unwrap_or_else(|| self.pad_note(self.pad));
        self.message.clear();
        self.page = Page::PatternGrid;
    }

    /// Move the grid cursor by `delta` cells and keep the view on it.
    pub fn grid_move_step(&mut self, delta: i32) {
        let cells = self.step_cell_count() as i64;
        self.grid_step =
            (self.grid_step as i64 + i64::from(delta)).clamp(0, (cells - 1).max(0)) as usize;
        let count = 16usize;
        if self.grid_step < self.grid_view_first {
            self.grid_view_first = self.grid_step;
        } else if self.grid_step >= self.grid_view_first + count {
            self.grid_view_first = self.grid_step + 1 - count;
        }
        if self.grid_notes {
            self.grid_note = self
                .event_at(self.pad, self.grid_cursor_tick())
                .and_then(|event| event.note)
                .unwrap_or_else(|| self.pad_note(self.pad));
        }
        self.grid_follow = false;
    }

    /// Move the focused row up/down (`delta` 1 = next pad or higher pitch).
    pub fn grid_shift_row(&mut self, delta: i32) {
        self.grid_follow = false;
        if self.grid_notes {
            self.grid_note = (i32::from(self.grid_note) + delta).clamp(0, 127) as u8;
        } else {
            self.pad = (self.pad as i32 + delta).clamp(0, 15) as usize;
        }
    }

    /// Toggle pattern-grid follow playback.
    pub fn grid_toggle_follow(&mut self) {
        self.grid_follow = !self.grid_follow;
        if self.grid_follow && self.playing {
            let cell =
                (self.tick.max(0.0) as u32 % self.pattern_ticks() / self.grid_ticks()) as usize;
            self.grid_view_first = (cell / 16) * 16;
        }
    }

    /// Toggle selection of the event under the cursor.
    pub fn grid_select_cursor(&mut self) -> bool {
        let targets = self.grid_cursor_targets();
        if targets.is_empty() {
            return false;
        }
        let all_selected = targets
            .iter()
            .all(|target| self.grid_selected.contains(target));
        if all_selected {
            for target in targets {
                self.grid_selected.remove(&target);
            }
        } else {
            for target in targets {
                self.grid_selected.insert(target);
            }
        }
        self.grid_follow = false;
        true
    }

    /// Select every visible event in the current pattern.
    pub fn grid_select_all(&mut self) {
        self.grid_selected.clear();
        for (pad, tick) in self.all_events().keys() {
            if !self.grid_notes || *pad == self.pad {
                self.grid_selected.insert((*pad, *tick));
            }
        }
        self.grid_follow = false;
    }

    /// Clear the grid selection.
    pub fn grid_select_none(&mut self) {
        self.grid_selected.clear();
    }

    /// Open GRID EDIT for the cursor event, creating an event at the cursor if empty.
    pub fn grid_edit_cursor(&mut self) -> bool {
        let tick = self.grid_cursor_tick();
        if tick >= self.pattern_ticks() {
            self.message = "STEP OUT OF RANGE".to_owned();
            return false;
        }
        if self.event_at(self.pad, tick).is_none() {
            self.remember();
            let event = NoteEvent {
                velocity: self.velocity_value,
                probability: 100,
                length: Some(self.grid_ticks()),
                note: if self.grid_notes {
                    Some(self.grid_note)
                } else {
                    self.step_base_note
                },
                poly: None,
                chord: None,
                extra: serde_json::Map::new(),
            };
            if !self.write_event_at(self.pad, tick, event) {
                return false;
            }
            self.message = "EVENT ADDED".to_owned();
        } else if let Some(note) = self.event_at(self.pad, tick).and_then(|event| event.note)
            && self.grid_notes
        {
            self.grid_note = note;
        }
        self.grid_selected.clear();
        self.page = Page::GridEdit;
        true
    }

    /// Edit the selected/cursor event field (`0` position, `1` pitch, `2` velocity,
    /// `3` probability, `4` length) by `delta`.
    pub fn grid_adjust_field(&mut self, field: usize, delta: i32, fine: bool) -> bool {
        let targets = self.grid_targets();
        if targets.is_empty() || delta == 0 {
            return false;
        }
        if field == 0 {
            let unit = if fine {
                self.project
                    .timing
                    .as_ref()
                    .and_then(|timing| timing.nudge.as_deref())
                    .and_then(machinista_seq::rate_ticks)
                    .unwrap_or_else(|| self.grid_ticks())
            } else {
                self.grid_ticks()
            };
            let mut shift = i64::from(delta) * i64::from(unit);
            let pattern_ticks = i64::from(self.pattern_ticks());
            let min_tick = targets
                .iter()
                .map(|(_, tick)| i64::from(*tick))
                .min()
                .unwrap_or(0);
            let max_tick = targets
                .iter()
                .map(|(_, tick)| i64::from(*tick))
                .max()
                .unwrap_or(0);
            shift = shift.clamp(-min_tick, (pattern_ticks - 1 - max_tick).max(0));
            if shift == 0 {
                return false;
            }
            let events = self.all_events();
            let destination: Vec<(usize, u32)> = targets
                .iter()
                .map(|(pad, tick)| (*pad, (i64::from(*tick) + shift) as u32))
                .collect();
            if destination
                .iter()
                .any(|identity| events.contains_key(identity) && !targets.contains(identity))
            {
                self.message = "TARGET OCCUPIED".to_owned();
                return false;
            }
            self.remember();
            let payload: Vec<(usize, u32, NoteEvent)> = targets
                .iter()
                .filter_map(|identity| {
                    events
                        .get(identity)
                        .map(|event| (identity.0, identity.1, event.clone()))
                })
                .collect();
            for identity in &targets {
                self.remove_event_at(identity.0, identity.1);
            }
            for (pad, tick, event) in payload {
                self.write_event_at(pad, (i64::from(tick) + shift) as u32, event);
            }
            if !self.grid_selected.is_empty() {
                self.grid_selected = destination.iter().copied().collect();
            }
            if let Some((_, tick)) = destination.first() {
                self.grid_step = (*tick / self.grid_ticks()) as usize;
            }
            self.grid_follow = false;
            return true;
        }
        let events = self.all_events();
        self.remember();
        for (pad, tick) in targets {
            let Some(mut event) = events.get(&(pad, tick)).cloned() else {
                continue;
            };
            match field {
                1 => {
                    let current = i32::from(event.note.unwrap_or_else(|| self.pad_note(pad)));
                    let value = (current + delta).clamp(0, 127) as u8;
                    event.note = Some(value);
                    if self.grid_notes && self.grid_selected.is_empty() {
                        self.grid_note = value;
                    }
                }
                2 => {
                    event.velocity = (i32::from(event.velocity) + delta).clamp(1, 127) as u8;
                }
                3 => {
                    event.probability = (i32::from(event.probability) + delta).clamp(0, 100) as u8;
                }
                4 => {
                    let current = event.length.unwrap_or_else(|| self.grid_ticks());
                    event.length = Some(
                        (i64::from(current) + i64::from(delta))
                            .clamp(1, i64::from(self.pattern_ticks()))
                            as u32,
                    );
                }
                _ => return false,
            }
            self.write_event_at(pad, tick, event);
        }
        self.grid_follow = false;
        true
    }

    /// Delete selected (or cursor) grid events; returns how many were removed.
    pub fn grid_delete_targets(&mut self) -> usize {
        let targets = self.grid_targets();
        if targets.is_empty() {
            self.message = "NO EVENTS".to_owned();
            return 0;
        }
        self.remember();
        let group = self.group;
        let pattern = self.pattern;
        let removed = self.delete_events(group, pattern, &targets);
        self.grid_selected.clear();
        self.page = Page::PatternGrid;
        self.message = if removed == 1 {
            "EVENT DELETED".to_owned()
        } else {
            "EVENTS DELETED".to_owned()
        };
        removed
    }

    /// Delete every event for `pad` in the current pattern without touching other rows.
    pub fn erase_pad_events(&mut self, pad: usize) -> usize {
        let targets: Vec<(usize, u32)> = self
            .all_events()
            .keys()
            .filter(|(row, _)| *row == pad)
            .copied()
            .collect();
        if targets.is_empty() {
            self.message = "NO EVENTS".to_owned();
            return 0;
        }
        self.remember();
        let group = self.group;
        let pattern = self.pattern;
        let removed = self.delete_events(group, pattern, &targets);
        self.grid_selected.retain(|(row, _)| *row != pad);
        self.message = format!("{removed} NOTES CLEARED");
        removed
    }

    /// Copy the selected/cursor events to the event clipboard.
    pub fn copy_events(&mut self) -> usize {
        let targets = self.grid_targets();
        let events = self.all_events();
        let notes: Vec<(usize, u32, NoteEvent)> = targets
            .iter()
            .filter_map(|identity| {
                events
                    .get(identity)
                    .map(|event| (identity.0, identity.1, event.clone()))
            })
            .collect();
        if notes.is_empty() {
            self.event_clipboard = None;
            self.message = "NO EVENTS".to_owned();
            return 0;
        }
        let count = notes.len();
        self.event_clipboard = Some(EventClipboard {
            group: self.group,
            pattern: self.pattern,
            notes,
        });
        self.message = format!("{count} NOTES COPIED");
        count
    }

    /// Paste clipboard events starting at the grid cursor / current pad.
    pub fn paste_events(&mut self) -> usize {
        let Some(clip) = self.event_clipboard.clone() else {
            self.message = "COPY FIRST".to_owned();
            return 0;
        };
        if clip.notes.is_empty() {
            self.message = "COPY FIRST".to_owned();
            return 0;
        }
        let first_tick = clip
            .notes
            .iter()
            .map(|(_, tick, _)| *tick)
            .min()
            .unwrap_or(0);
        let first_pad = clip.notes.iter().map(|(pad, _, _)| *pad).min().unwrap_or(0);
        let cursor_tick = i64::from(self.grid_cursor_tick());
        let offset = cursor_tick - i64::from(first_tick);
        let row_offset = self.pad as i64 - first_pad as i64;
        let pattern_ticks = i64::from(self.pattern_ticks());
        let mut payload = Vec::new();
        for (pad, tick, event) in clip.notes {
            let new_pad = pad as i64 + row_offset;
            let new_tick = i64::from(tick) + offset;
            if !(0..16).contains(&new_pad) || new_tick < 0 || new_tick >= pattern_ticks {
                self.message = "PASTE OUT OF RANGE".to_owned();
                return 0;
            }
            payload.push((new_pad as usize, new_tick as u32, event));
        }
        let events = self.all_events();
        if payload
            .iter()
            .any(|(pad, tick, _)| events.contains_key(&(*pad, *tick)))
        {
            self.message = "TARGET OCCUPIED".to_owned();
            return 0;
        }
        self.remember();
        let count = payload.len();
        let mut selected = BTreeSet::new();
        let mut first = None;
        for (pad, tick, event) in payload {
            if self.write_event_at(pad, tick, event) {
                selected.insert((pad, tick));
                first.get_or_insert(tick);
            }
        }
        self.grid_selected = selected;
        if let Some(tick) = first {
            self.grid_step = (tick / self.grid_ticks()) as usize;
        }
        self.message = format!("{count} NOTES PASTED");
        count
    }

    /// Move selected events by `delta_ticks` and/or transpose by `transpose` semitones.
    pub fn move_events(&mut self, delta_ticks: i32, transpose: i32) -> bool {
        let targets = self.grid_targets();
        if targets.is_empty() {
            self.message = "NO EVENTS".to_owned();
            return false;
        }
        let events = self.all_events();
        let pattern_ticks = i64::from(self.pattern_ticks());
        let mut delta = i64::from(delta_ticks);
        if delta != 0 {
            let min_tick = targets
                .iter()
                .map(|(_, tick)| i64::from(*tick))
                .min()
                .unwrap_or(0);
            let max_tick = targets
                .iter()
                .map(|(_, tick)| i64::from(*tick))
                .max()
                .unwrap_or(0);
            delta = delta.clamp(-min_tick, (pattern_ticks - 1 - max_tick).max(0));
        }
        let mut transpose = transpose;
        if transpose != 0 {
            let pitches: Vec<i32> = targets
                .iter()
                .filter_map(|identity| events.get(identity))
                .map(|event| i32::from(event.note.unwrap_or(0)))
                .collect();
            if pitches.is_empty() {
                return false;
            }
            let min_pitch = pitches.iter().copied().min().unwrap_or(0);
            let max_pitch = pitches.iter().copied().max().unwrap_or(0);
            transpose = transpose.clamp(-min_pitch, 127 - max_pitch);
        }
        if delta == 0 && transpose == 0 {
            return false;
        }
        let destination: Vec<(usize, u32)> = targets
            .iter()
            .map(|(pad, tick)| (*pad, (i64::from(*tick) + delta).max(0) as u32))
            .collect();
        if destination
            .iter()
            .any(|identity| events.contains_key(identity) && !targets.contains(identity))
        {
            self.message = "TARGET OCCUPIED".to_owned();
            return false;
        }
        self.remember();
        let mut payload = Vec::new();
        let mut selected = BTreeSet::new();
        let mut first = None;
        for ((pad, tick), (_, target_tick)) in targets.iter().zip(destination.iter()) {
            let Some(mut event) = events.get(&(*pad, *tick)).cloned() else {
                continue;
            };
            if transpose != 0 {
                let current = i32::from(event.note.unwrap_or_else(|| self.pad_note(*pad)));
                event.note = Some((current + transpose).clamp(0, 127) as u8);
            }
            payload.push((*pad, *target_tick, event));
        }
        for (pad, tick) in &targets {
            self.remove_event_at(*pad, *tick);
        }
        for (pad, tick, event) in payload {
            if self.write_event_at(pad, tick, event) {
                if !self.grid_selected.is_empty() {
                    selected.insert((pad, tick));
                }
                first.get_or_insert(tick);
            }
        }
        if !selected.is_empty() {
            self.grid_selected = selected;
        }
        if let Some(tick) = first {
            self.grid_step = (tick / self.grid_ticks()) as usize;
        }
        self.message = if transpose != 0 {
            "NOTES TRANSPOSED".to_owned()
        } else {
            "NOTES NUDGED".to_owned()
        };
        true
    }

    /// Pattern-grid snapshot builder shared by PATTERN GRID and GRID EDIT.
    pub fn grid_screen(&self, edit: bool) -> ScreenState {
        let page = if edit {
            Page::GridEdit
        } else {
            Page::PatternGrid
        };
        let mut state = self.common_screen(page);
        state.keys = if edit {
            ["BACK", "DELETE", "DONE", "", "", "", "", ""]
                .iter()
                .map(|key| (*key).to_owned())
                .collect()
        } else {
            ["SELECT", "EDIT", "FOLLOW", "", "UP", "DOWN", "ALL", "NONE"]
                .iter()
                .map(|key| (*key).to_owned())
                .collect()
        };
        state.headings = (String::new(), String::new());
        let unit = self.grid_ticks().max(1);
        let length = self.step_cell_count();
        let count = 16usize.min(length.max(1));
        let start = self.grid_view_first.min(length.saturating_sub(1));
        let columns = count.clamp(1, 16);
        let events = self.all_events();
        let mut values = Vec::new();
        if self.grid_notes {
            let top = (i32::from(self.grid_note) + 2).clamp(4, 127);
            for row in 0..5 {
                values.push((top - row).clamp(0, 127));
            }
        } else {
            let first = (self.pad as i32 + 2).clamp(4, 15);
            for row in 0..5 {
                values.push((first - row).max(0));
            }
        }
        let focused_value = if self.grid_notes {
            i32::from(self.grid_note)
        } else {
            self.pad as i32
        };
        let mut visible: BTreeMap<(usize, usize), (bool, bool)> = BTreeMap::new();
        for ((pad, tick), event) in &events {
            let cell = (*tick / unit) as usize;
            if cell < start || cell >= (start + count).min(length) {
                continue;
            }
            if self.grid_notes && *pad != self.pad {
                continue;
            }
            let value = if self.grid_notes {
                i32::from(event.note.unwrap_or_else(|| self.pad_note(*pad)))
            } else {
                *pad as i32
            };
            let Some(row) = values.iter().position(|candidate| *candidate == value) else {
                continue;
            };
            let col = (cell - start) * columns / count.max(1);
            if col >= columns {
                continue;
            }
            let selected = self.grid_selected.contains(&(*pad, *tick));
            let entry = visible.entry((row, col)).or_insert((false, false));
            entry.0 = true;
            entry.1 |= selected;
        }
        let mut rows = Vec::new();
        for (row, value) in values.iter().enumerate() {
            let focused = *value == focused_value;
            let mut cells = Vec::new();
            for col in 0..columns {
                let step = start + col * count / columns.max(1);
                let last = start + (col + 1) * count / columns.max(1);
                let (present, selected) =
                    visible.get(&(row, col)).copied().unwrap_or((false, false));
                cells.push(machinista_controller::mk2::screens::GridCell {
                    valid: step < length,
                    present,
                    selected,
                    cursor: focused
                        && step <= self.grid_step
                        && self.grid_step < last.max(step + 1),
                });
            }
            rows.push(machinista_controller::mk2::screens::GridRow {
                caption: if self.grid_notes {
                    format_note_name(*value as u8)
                } else {
                    format!("{:02}", *value + 1)
                },
                focused,
                cells,
            });
        }
        let cursor_tick = self.grid_step as u32 * unit;
        let cursor_event = self.event_at(self.pad, cursor_tick);
        let pitch = if self.grid_notes {
            self.grid_note
        } else {
            cursor_event
                .as_ref()
                .and_then(|event| event.note)
                .unwrap_or_else(|| self.pad_note(self.pad))
        };
        let footer = format!(
            "{:02} {} S{:02} SEL:{}",
            self.pad + 1,
            format_note_name(pitch),
            self.grid_step + 1,
            self.grid_selected.len()
        );
        let playhead = self.grid_playhead();
        state.grid = Some(machinista_controller::mk2::screens::GridView {
            footer,
            rows,
            first: start + 1,
            last: (start + count).min(length),
            follow: self.grid_follow,
            columns,
            playhead,
        });
        let default_event = default_note_event();
        let target = cursor_event.as_ref().unwrap_or(&default_event);
        let event_length = target.length.unwrap_or(unit);
        let event_pitch = target.note.unwrap_or_else(|| self.pad_note(self.pad));
        state.fields = vec![
            Some(Field::new("EVENT", (self.grid_step + 1).to_string())),
            Some(Field::new("SOUND", (self.pad + 1).to_string())),
            Some(Field::new(
                "PROBABILITY",
                format!("{}%", target.probability),
            )),
            None,
            Some(Field::new("POSITION", cursor_tick.to_string())),
            Some(Field::new("LENGTH", event_length.to_string())),
            Some(Field::new("PITCH", event_pitch.to_string())),
            Some(Field::new("VELOCITY", target.velocity.to_string())),
        ];
        let selected_cursor = self
            .grid_cursor_targets()
            .iter()
            .any(|target| self.grid_selected.contains(target));
        if selected_cursor {
            state.active_left.push(0);
        }
        if edit {
            state.active_left.push(1);
        }
        if self.grid_follow {
            state.active_left.push(2);
        }
        state.page_total = 1;
        state.message = self.message.clone();
        state
    }

    fn grid_playhead(&self) -> Option<f64> {
        let active = self
            .project
            .scenes
            .get(self.scene)
            .and_then(|scene| scene.get(self.group))
            .copied()
            .flatten()
            == Some(self.pattern);
        if !active {
            return None;
        }
        let unit = self.grid_ticks();
        let phase = (self.tick.max(0.0) as u32) % self.pattern_ticks();
        let offset = phase as i64 - (self.grid_view_first as u32 * unit) as i64;
        let span = 16 * unit;
        if offset >= 0 && offset < span as i64 {
            Some((29 + (offset * 96 / span as i64)) as f64)
        } else {
            None
        }
    }

    fn pad_note(&self, pad: usize) -> u8 {
        self.project
            .groups
            .get(self.group)
            .and_then(|group| group.pads.get(pad))
            .and_then(Pad::midi_note)
            .unwrap_or((36 + pad as u8).min(127))
    }

    /// Current grid resolution in ticks (`1/16` -> 24).
    pub fn grid_ticks(&self) -> u32 {
        machinista_seq::grid_ticks(&self.project).max(1)
    }

    /// Number of grid cells in the current pattern.
    pub fn step_cell_count(&self) -> usize {
        self.pattern_ticks().div_ceil(self.grid_ticks()).max(1) as usize
    }

    /// Whether the current pad has any event whose tick lies inside `cell`.
    pub fn pad_cell_has_note(&self, pad: usize, cell: usize) -> bool {
        let grid = self.grid_ticks();
        let start = cell as u32 * grid;
        let end = (start + grid).min(self.pattern_ticks());
        let Some(group) = self.project.groups.get(self.group) else {
            return false;
        };
        if let Some(lane) = group
            .patterns
            .get(self.pattern)
            .and_then(|pattern| pattern.get(pad))
        {
            let steps = self.pattern_steps();
            for (step, on) in lane.iter().enumerate().take(steps) {
                let tick = step as u32 * 24;
                if *on && tick >= start && tick < end {
                    return true;
                }
            }
        }
        if let Some(extra) = &group.extra_events {
            for key in extra.keys() {
                if let Some((pattern, row, tick)) = parse_event_key(key)
                    && pattern == self.pattern
                    && row == pad
                    && tick >= start
                    && tick < end
                {
                    return true;
                }
            }
        }
        false
    }

    /// Toggle one step cell for `pad` (or remove all events in the cell if it is on).
    pub fn toggle_step_cell(&mut self, pad: usize, cell: usize, velocity: u8) -> bool {
        let grid = self.grid_ticks();
        let pattern_ticks = self.pattern_ticks();
        let start = cell as u32 * grid;
        if cell >= self.step_cell_count() || start >= pattern_ticks {
            self.message = "STEP OUT OF RANGE".to_owned();
            return false;
        }
        let end = (start + grid).min(pattern_ticks);
        let pattern_index = self.pattern;
        let pattern_steps = self.pattern_steps();
        let mut remove_steps = Vec::new();
        let mut remove_extra = Vec::new();
        if let Some(group) = self.project.groups.get(self.group) {
            if let Some(lane) = group
                .patterns
                .get(pattern_index)
                .and_then(|pattern| pattern.get(pad))
            {
                for (step, on) in lane.iter().enumerate().take(pattern_steps) {
                    let tick = step as u32 * 24;
                    if *on && tick >= start && tick < end {
                        remove_steps.push(step);
                    }
                }
            }
            if let Some(extra) = &group.extra_events {
                for key in extra.keys() {
                    if let Some((pattern, row, tick)) = parse_event_key(key)
                        && pattern == pattern_index
                        && row == pad
                        && tick >= start
                        && tick < end
                    {
                        remove_extra.push(tick);
                    }
                }
            }
        }
        let added = remove_steps.is_empty() && remove_extra.is_empty();
        self.remember();
        let note = self.step_base_note;
        if added {
            let event = NoteEvent {
                velocity: velocity.clamp(1, 127),
                probability: 100,
                length: Some(grid),
                note,
                poly: None,
                chord: None,
                extra: serde_json::Map::new(),
            };
            let Some(group) = self.project.groups.get_mut(self.group) else {
                return false;
            };
            if start.is_multiple_of(24) {
                let step = (start / 24) as usize;
                let Some(lane) = group
                    .patterns
                    .get_mut(pattern_index)
                    .and_then(|pattern| pattern.get_mut(pad))
                else {
                    self.message = "STEP OUT OF RANGE".to_owned();
                    return false;
                };
                if step >= lane.len() {
                    self.message = "STEP OUT OF RANGE".to_owned();
                    return false;
                }
                lane[step] = true;
                group
                    .events
                    .get_or_insert_with(BTreeMap::new)
                    .insert(format!("{pattern_index}:{pad}:{step}"), event);
            } else {
                group
                    .extra_events
                    .get_or_insert_with(BTreeMap::new)
                    .insert(format!("{pattern_index}:{pad}:{start}"), event);
            }
        } else {
            let Some(group) = self.project.groups.get_mut(self.group) else {
                return false;
            };
            if let Some(lane) = group
                .patterns
                .get_mut(pattern_index)
                .and_then(|pattern| pattern.get_mut(pad))
            {
                for step in &remove_steps {
                    if let Some(slot) = lane.get_mut(*step) {
                        *slot = false;
                    }
                }
            }
            if let Some(events) = group.events.as_mut() {
                for step in &remove_steps {
                    events.remove(&format!("{pattern_index}:{pad}:{step}"));
                }
            }
            if let Some(extra) = group.extra_events.as_mut() {
                for tick in &remove_extra {
                    extra.remove(&format!("{pattern_index}:{pad}:{tick}"));
                }
            }
        }
        self.mark_pattern_created(pattern_index);
        self.dirty = true;
        self.plan_dirty = true;
        self.message.clear();
        added
    }

    fn mark_pattern_created(&mut self, pattern: usize) {
        let Some(group) = self.project.groups.get_mut(self.group) else {
            return;
        };
        let created = group
            .pattern_created
            .get_or_insert_with(|| serde_json::Value::Array(Vec::new()));
        if let serde_json::Value::Array(items) = created
            && !items
                .iter()
                .any(|item| item.as_u64() == Some(pattern as u64))
        {
            items.push(serde_json::Value::from(pattern));
        }
    }

    /// Double the current pattern's length and repeat its events into the second half.
    pub fn double_pattern(&mut self) -> bool {
        let length = self.pattern_steps();
        if length * 2 > MAX_PATTERN_STEPS {
            self.message = "MAX LENGTH 256 BARS".to_owned();
            return false;
        }
        let pattern_index = self.pattern;
        if !self
            .project
            .groups
            .get(self.group)
            .and_then(|group| group.patterns.get(pattern_index))
            .is_some()
        {
            return false;
        }
        self.remember();
        let Some(group) = self.project.groups.get_mut(self.group) else {
            return false;
        };
        let Some(pattern) = group.patterns.get_mut(pattern_index) else {
            return false;
        };
        let new_len = pattern.first().map(Vec::len).unwrap_or(0).max(length * 2);
        for lane in pattern.iter_mut() {
            if lane.len() < new_len {
                lane.resize(new_len, false);
            }
            let first: Vec<bool> = lane[..length].to_vec();
            for (offset, on) in first.into_iter().enumerate() {
                lane[length + offset] = on;
            }
        }
        if let Some(events) = group.events.as_mut() {
            let additions: Vec<(String, NoteEvent)> = events
                .iter()
                .filter_map(|(key, event)| {
                    let (pattern, pad, step) = parse_event_key(key)?;
                    if pattern == pattern_index
                        && step < length as u32
                        && step as usize + length < MAX_PATTERN_STEPS
                    {
                        Some((
                            format!("{pattern_index}:{pad}:{}", step as usize + length),
                            event.clone(),
                        ))
                    } else {
                        None
                    }
                })
                .collect();
            for (key, event) in additions {
                events.insert(key, event);
            }
        }
        if let Some(extra) = group.extra_events.as_mut() {
            let additions: Vec<(String, NoteEvent)> = extra
                .iter()
                .filter_map(|(key, event)| {
                    let (pattern, pad, tick) = parse_event_key(key)?;
                    if pattern == pattern_index && tick < length as u32 * 24 {
                        Some((
                            format!("{pattern_index}:{pad}:{}", tick as usize + length * 24),
                            event.clone(),
                        ))
                    } else {
                        None
                    }
                })
                .collect();
            for (key, event) in additions {
                extra.insert(key, event);
            }
        }
        group
            .pattern_lengths
            .get_or_insert_with(BTreeMap::new)
            .insert(pattern_index.to_string(), length * 2);
        self.mark_pattern_created(pattern_index);
        self.dirty = true;
        self.plan_dirty = true;
        true
    }

    /// Edit the current pattern length with E1 (whole bars normally, fine steps with SHIFT).
    pub fn adjust_pattern_length(&mut self, delta: i32, fine: bool) -> usize {
        let current = self.pattern_steps() as i32;
        let target = if fine {
            current + delta
        } else if delta > 0 {
            (current / 16 + delta) * 16
        } else if delta < 0 {
            ((current + 15) / 16 + delta) * 16
        } else {
            current
        };
        let target = target.clamp(1, MAX_PATTERN_STEPS as i32) as usize;
        if target != current as usize {
            self.remember();
            let pattern_index = self.pattern;
            if let Some(group) = self.project.groups.get_mut(self.group) {
                if let Some(pattern) = group.patterns.get_mut(pattern_index) {
                    let lane_len = pattern.first().map(Vec::len).unwrap_or(0).max(target);
                    for lane in pattern.iter_mut() {
                        if lane.len() < lane_len {
                            lane.resize(lane_len, false);
                        }
                    }
                }
                group
                    .pattern_lengths
                    .get_or_insert_with(BTreeMap::new)
                    .insert(pattern_index.to_string(), target);
            }
            self.dirty = true;
            self.plan_dirty = true;
            self.bank = self.bank.min(self.step_cell_count().saturating_sub(1) / 16);
        }
        target
    }

    /// Edit the grid rate with E2.
    pub fn adjust_grid(&mut self, delta: i32) -> String {
        const RATES: [&str; 11] = [
            "1/1", "1/2", "1/4", "1/8", "1/16", "1/32", "1/64", "1/4T", "1/8T", "1/16T", "1/32T",
        ];
        let current = self
            .project
            .timing
            .as_ref()
            .map(|timing| timing.grid_rate().to_owned())
            .unwrap_or_else(|| "1/16".to_owned());
        let index = RATES.iter().position(|rate| *rate == current).unwrap_or(4) as i32;
        let next = RATES[(index + delta).clamp(0, RATES.len() as i32 - 1) as usize];
        self.timing_mut().grid = Some(next.to_owned());
        self.dirty = true;
        self.plan_dirty = true;
        self.bank = self.bank.min(self.step_cell_count().saturating_sub(1) / 16);
        next.to_owned()
    }

    /// The current base key shown on STEP (override or the pad's note).
    pub fn step_input_note(&self) -> u8 {
        self.step_base_note.unwrap_or_else(|| {
            self.pad_ref()
                .and_then(Pad::midi_note)
                .unwrap_or((36 + self.pad as u8).min(127))
        })
    }

    /// Edit the base key override with E3.
    pub fn adjust_step_note(&mut self, delta: i32) -> u8 {
        let value = (i32::from(self.step_input_note()) + delta).clamp(0, 127) as u8;
        self.step_base_note = Some(value);
        value
    }

    /// Edit the step-entry velocity with E4.
    pub fn adjust_velocity(&mut self, delta: i32) -> u8 {
        let value = (i32::from(self.velocity_value) + delta).clamp(1, 127) as u8;
        self.velocity_value = value;
        value
    }

    /// Toggle the fixed-velocity switch.
    pub fn toggle_fixed_velocity(&mut self) -> bool {
        self.fixed_velocity = !self.fixed_velocity;
        self.fixed_velocity
    }

    /// Toggle the follow-playback switch.
    pub fn toggle_follow(&mut self) -> bool {
        self.follow = !self.follow;
        self.follow
    }

    /// Move the 16-step bank by `delta`, clamped to the current pattern.
    pub fn step_bank(&mut self, delta: i32) {
        let max = (self.step_cell_count().saturating_sub(1) / 16) as i64;
        self.bank = (self.bank as i64 + i64::from(delta)).clamp(0, max) as usize;
    }

    /// Current playing grid cell (or none when stopped).
    pub fn step_play_cell(&self) -> Option<usize> {
        if !self.playing {
            return None;
        }
        let phase = (self.tick.max(0.0) as u32) % self.pattern_ticks();
        Some((phase / self.grid_ticks()) as usize)
    }

    fn step_screen(&self) -> ScreenState {
        let mut state = self.common_screen(Page::Step);
        state.keys = ["PIN", "", "DOUBLE", "FIX VEL", "FOLLOW", "", "<", ">"]
            .iter()
            .map(|key| (*key).to_owned())
            .collect();
        state.headings = (
            "PATTERN                        EVENTS".to_owned(),
            String::new(),
        );
        state.active_left = if self.fixed_velocity {
            vec![3]
        } else {
            Vec::new()
        };
        state.active_right = if self.follow { vec![0] } else { Vec::new() };
        let cells = self.step_cell_count();
        state.steps = Some(
            (0..16)
                .map(|offset| {
                    let cell = self.bank * 16 + offset;
                    cell < cells && self.pad_cell_has_note(self.pad, cell)
                })
                .collect(),
        );
        state.step_bank = self.bank;
        state.step_cell_count = cells;
        state.step_play_cell = self.step_play_cell();
        state.fixed_velocity = self.fixed_velocity;
        state.follow = self.follow;
        let bars = self.pattern_steps() as f64 / 16.0;
        let grid = self
            .project
            .timing
            .as_ref()
            .map(|timing| timing.grid_rate().to_owned())
            .unwrap_or_else(|| "1/16".to_owned());
        state.fields = vec![
            Some(Field::new("LENGTH", format!("{} BAR", format_g(bars)))),
            Some(Field::new("GRID", grid)),
            Some(Field::new("BASE KEY", self.step_input_note().to_string())),
            Some(Field::new("VELOCITY", self.velocity_value.to_string())),
            None,
            None,
            None,
            None,
        ];
        state.page_total = 1;
        state
    }

    fn pad_ref(&self) -> Option<&Pad> {
        self.project
            .groups
            .get(self.group)
            .and_then(|group| group.pads.get(self.pad))
    }

    /// Assign a decoded sample to the focused pad, updating sample/zones while preserving
    /// unknown fields on the pad.
    pub fn assign_pad_sample(&mut self, stored: String, frames: u64) -> bool {
        let pad_index = self.pad;
        let Some(pad) = self.pad_mut() else {
            return false;
        };
        let root = pad.midi_note().unwrap_or((36 + pad_index as u8).min(127));
        let zero = serde_json::Number::from(0);
        let end = serde_json::Number::from(frames);
        pad.sample = Some(serde_json::Value::String(stored.clone()));
        pad.start = Some(zero.clone());
        pad.end = Some(end.clone());
        pad.source = Some("SAMPLE".to_owned());
        pad.slices = None;
        pad.slice_source = None;
        pad.slice_mode = None;
        pad.slice_options = None;
        let zone = Zone {
            sample: stored,
            start: Some(zero.clone()),
            end: Some(end.clone()),
            r#loop: Some(false),
            loop_start: Some(zero),
            loop_end: Some(end),
            xfade: Some(serde_json::Number::from(0)),
            tune: Some(serde_json::Number::from(0)),
            gain: Some(serde_json::Number::from(100)),
            pan: Some(serde_json::Number::from(0)),
            root: Some(serde_json::Number::from(root)),
            attack: Some(serde_json::Number::from(0)),
            decay: Some(serde_json::Number::from(0)),
            key_lo: Some(serde_json::Number::from(0)),
            key_hi: Some(serde_json::Number::from(127)),
            vel_lo: Some(serde_json::Number::from(1)),
            vel_hi: Some(serde_json::Number::from(127)),
            extra: serde_json::Map::new(),
        };
        pad.zones = Some(vec![zone]);
        if let Some(routing) = pad.routing.as_mut()
            && routing
                .midi_target
                .as_deref()
                .is_some_and(|target| target != "NONE")
        {
            routing.midi_target = Some("NONE".to_owned());
        }
        self.dirty = true;
        self.sampler_dirty = true;
        true
    }

    fn scope_mix(&self) -> (f64, f64, String) {
        match self.control_level {
            0 => {
                let gain = self
                    .project
                    .gain
                    .as_ref()
                    .and_then(serde_json::Number::as_f64)
                    .unwrap_or(100.0);
                let routing = self.project.routing.as_ref();
                let pan = routing
                    .and_then(|routing| routing.pan.as_ref())
                    .and_then(serde_json::Number::as_f64)
                    .unwrap_or(0.0);
                let dest = routing
                    .and_then(|routing| routing.dest.clone())
                    .unwrap_or_else(|| "PARENT".to_owned());
                (gain, pan, dest)
            }
            1 => {
                let group = self.project.groups.get(self.group);
                let gain = group
                    .and_then(|group| group.extra.get("gain"))
                    .and_then(serde_json::Value::as_f64)
                    .unwrap_or(100.0);
                let routing = group.and_then(|group| group.routing.as_ref());
                let pan = routing
                    .and_then(|routing| routing.pan.as_ref())
                    .and_then(serde_json::Number::as_f64)
                    .unwrap_or(0.0);
                let dest = routing
                    .and_then(|routing| routing.dest.clone())
                    .unwrap_or_else(|| "PARENT".to_owned());
                (gain, pan, dest)
            }
            _ => {
                let pad = self
                    .project
                    .groups
                    .get(self.group)
                    .and_then(|group| group.pads.get(self.pad));
                let gain = pad.map(Pad::gain_percent).unwrap_or(80.0);
                let routing = pad.and_then(|pad| pad.routing.as_ref());
                let pan = routing
                    .and_then(|routing| routing.pan.as_ref())
                    .and_then(serde_json::Number::as_f64)
                    .unwrap_or(0.0);
                let dest = routing
                    .and_then(|routing| routing.dest.clone())
                    .unwrap_or_else(|| "PARENT".to_owned());
                (gain, pan, dest)
            }
        }
    }

    fn preset_load_screen(&self) -> ScreenState {
        let mut state = self.common_screen(Page::PresetLoad);
        state.keys = ["BACK", "LOAD", "BACK", "", "", "", "", ""]
            .iter()
            .map(|key| (*key).to_owned())
            .collect();
        state.headings = ("PRESET LOAD".to_owned(), "PRESET LOAD".to_owned());
        state.fields = vec![
            Some(Field::new("SELECT", (self.preset_index + 1).to_string())),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        let body = if self.preset_entries.is_empty() {
            vec!["EMPTY".to_owned()]
        } else {
            let first = self
                .preset_index
                .saturating_sub(1)
                .min(self.preset_entries.len().saturating_sub(3));
            self.preset_entries
                .iter()
                .enumerate()
                .skip(first)
                .take(3)
                .map(|(index, entry)| {
                    format!(
                        "{}{}",
                        if index == self.preset_index { ">" } else { "" },
                        entry.name
                    )
                })
                .collect()
        };
        state.utility = Some(UtilityView {
            header: format!("LOAD {}", self.preset_kind.as_str()),
            body,
            footer: "ENTER LOAD".to_owned(),
        });
        state.page_total = 1;
        state.message = self.message.clone();
        state
    }

    fn confirm_screen(&self) -> ScreenState {
        let mut state = self.common_screen(Page::Confirm);
        state.keys = ["CANCEL", "YES", "NO", "", "", "", "", ""]
            .iter()
            .map(|key| (*key).to_owned())
            .collect();
        state.headings = ("CONFIRM".to_owned(), "CONFIRM".to_owned());
        let prompt = self
            .confirmation
            .as_ref()
            .map(|confirmation| confirmation.prompt.clone())
            .unwrap_or_default();
        state.utility = Some(UtilityView {
            header: format!("CONFIRM {}:{:02}", self.group_label(), self.pad + 1),
            body: vec![prompt, "F2 YES".to_owned(), "F1 OR F3 CANCEL".to_owned()],
            footer: String::new(),
        });
        state.page_total = 1;
        state.message = self.message.clone();
        state
    }

    fn browse_screen(&self) -> ScreenState {
        let mut state = self.common_screen(Page::Browse);
        state.keys = ["BACK", "", "", "PREHEAR", "", "", "", "LOAD"]
            .iter()
            .map(|key| (*key).to_owned())
            .collect();
        state.headings = ("FOLDERS".to_owned(), "FILES".to_owned());
        if self.browser_prehear {
            state.active_left = vec![3];
        }
        state.fields = vec![
            Some(Field::new(
                "SELECT",
                (if self.browser_entries.is_empty() {
                    0
                } else {
                    self.browser_index + 1
                })
                .to_string(),
            )),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        state.browser = Some(BrowserView {
            title: if self.browser_dir.is_empty() {
                "SD CARD".to_owned()
            } else {
                self.browser_dir.clone()
            },
            entries: self
                .browser_entries
                .iter()
                .map(|entry| BrowserEntry {
                    label: entry.name.clone(),
                    folder: entry.folder,
                })
                .collect(),
            index: self.browser_index,
            prehear: self.browser_prehear,
            sample_target: format!("{}:{:02}", self.group_label(), self.pad + 1),
            error: self.browser_error.clone(),
        });
        state.page_total = 1;
        state.message = self.message.clone();
        state
    }

    fn group_screen(&self) -> ScreenState {
        let mut state = self.common_screen(Page::Group);
        state.keys = ["GROUP", "MIXER", "MIDI", "", "", "", "", ""]
            .iter()
            .map(|key| (*key).to_owned())
            .collect();
        state.headings = ("GROUP".to_owned(), "GROUP".to_owned());
        state.page_total = 1;
        let first = self.group_bank * 8;
        let count = self.project.groups.len().saturating_sub(first).min(8);
        state.group_cards = Some(
            (0..count)
                .map(|offset| {
                    let index = first + offset;
                    let present = self
                        .project
                        .groups
                        .get(index)
                        .is_some_and(|group| group.pads.iter().any(pad_has_sound));
                    GroupCard {
                        label: index_label(index),
                        present,
                        selected: index == self.group,
                    }
                })
                .collect(),
        );
        state.utility = Some(UtilityView {
            header: format!("GROUP  {}:{:02}", self.group_label(), self.pad + 1),
            body: vec![
                format!("GROUP {}", self.group_label()),
                "PADS 13 TO 16 A TO D".to_owned(),
                "PADS 9 TO 12 E TO H".to_owned(),
            ],
            footer: "F1 SAVE F3 PAD".to_owned(),
        });
        state
    }

    fn pad_select_screen(&self) -> ScreenState {
        let page = self.page;
        let mut state = self.common_screen(page);
        state.keys = ["ALL ON", "NONE", "-", "", "", "", "", ""]
            .iter()
            .map(|key| (*key).to_owned())
            .collect();
        let name = page.as_str().to_owned();
        state.headings = (name.clone(), name);
        state.page_total = 1;
        let group = self.project.groups.get(self.group);
        let any_pad_solo = group.is_some_and(|group| group.pads.iter().any(Pad::soloed));
        let group_audible = self.group_audible(self.group);
        state.tiles = Some(
            (0..16)
                .map(|index| {
                    Tile::new(
                        (index + 1).to_string(),
                        self.pad_present(index),
                        index == self.pad,
                    )
                })
                .collect(),
        );
        state.pad_status = Some(
            (0..16)
                .map(|index| {
                    let pad = group.and_then(|group| group.pads.get(index));
                    let selected = pad.is_some_and(|pad| match page {
                        Page::Mute => pad.muted(),
                        Page::Solo => pad.soloed(),
                        _ => false,
                    });
                    let audible = group_audible
                        && pad.is_some_and(|pad| !pad.muted() && (!any_pad_solo || pad.soloed()));
                    PadStatus {
                        selected,
                        focused: index == self.pad,
                        audible,
                        held: self.held_pads[index],
                    }
                })
                .collect(),
        );
        state
    }

    fn scene_screen(&self) -> ScreenState {
        let mut state = self.common_screen(Page::Scene);
        state.keys = ["ALL", "DUPL", "DELETE", "", "", "", "BANK-", "BANK+"]
            .iter()
            .map(|key| (*key).to_owned())
            .collect();
        state.headings = ("SCENE".to_owned(), "SCENE".to_owned());
        let first = self.scene_bank * 16;
        state.tiles = Some(
            (0..16)
                .map(|offset| {
                    let index = first + offset;
                    Tile::new(
                        (index + 1).to_string(),
                        index < self.project.scenes.len() && self.scene_created(index),
                        index == self.scene,
                    )
                })
                .collect(),
        );
        let steps = machinista_seq::scene_steps(&self.project, self.scene);
        let bars = steps as f64 / 16.0;
        state.fields = vec![
            Some(Field::new("SCENE", format!("{} BAR", python_float(bars)))),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        state.page_total = 1;
        state.metronome = self.metronome();
        state.message = self.message.clone();
        state
    }

    fn pattern_screen(&self) -> ScreenState {
        let mut state = self.common_screen(Page::Pattern);
        state.keys = ["PIN", "REMOVE", "DOUBLE", "DUPL", "EDITOR", "", "<", ">"]
            .iter()
            .map(|key| (*key).to_owned())
            .collect();
        state.headings = ("PATTERN".to_owned(), "PATTERN".to_owned());
        let first = self.pattern_bank * 16;
        state.tiles = Some(
            (0..16)
                .map(|offset| {
                    let index = first + offset;
                    Tile::new(
                        (index + 1).to_string(),
                        self.pattern_created(self.group, index),
                        index == self.pattern,
                    )
                })
                .collect(),
        );
        let bars = self.pattern_steps() as f64 / 16.0;
        let grid = self
            .project
            .timing
            .as_ref()
            .map(|timing| timing.grid_rate().to_owned())
            .unwrap_or_else(|| "1/16".to_owned());
        state.fields = vec![
            Some(Field::new("LENGTH", format!("{} BAR", format_g(bars)))),
            Some(Field::new("GRID", grid)),
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        state.page_total = 1;
        state
    }

    fn tempo_screen(&self) -> ScreenState {
        let mut state = self.common_screen(Page::Tempo);
        state.keys = ["AUDIO", "MIDI", "SYSTEM", "BACK", "", "", "", ""]
            .iter()
            .map(|key| (*key).to_owned())
            .collect();
        state.headings = ("TEMPO".to_owned(), "TEMPO".to_owned());
        state.fields = vec![
            Some(Field::new("TEMPO", format!("{:.2}", self.tempo()))),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        state.utility = Some(UtilityView {
            header: format!("TEMPO  {}:{:02}", self.group_label(), self.pad + 1),
            body: vec![format!("{:.2} BPM", self.tempo())],
            footer: "ENC CHANGE ENTER BACK".to_owned(),
        });
        state.settings_page = true;
        state.page_total = 1;
        state
    }

    fn record_settings_screen(&self) -> ScreenState {
        let mut state = self.common_screen(Page::RecordSettings);
        state.keys = ["METRO", "COUNT", "BACK", "", "", "", "", ""]
            .iter()
            .map(|key| (*key).to_owned())
            .collect();
        state.headings = ("RECORD SETTINGS".to_owned(), "RECORD SETTINGS".to_owned());
        state.fields = vec![
            Some(Field::new(
                "metro level",
                self.metronome_level().to_string(),
            )),
            None,
            None,
            Some(Field::new("count bars", self.count_bars().to_string())),
            Some(Field::new(
                "record quantize",
                if self.record_quantize() { "ON" } else { "OFF" },
            )),
            None,
            None,
            None,
        ];
        state.utility = Some(UtilityView {
            header: "RECORD SETUP".to_owned(),
            body: vec![
                format!("COUNT {} BAR", self.count_bars()),
                format!(
                    "QUANTIZE {}",
                    if self.record_quantize() { "ON" } else { "OFF" }
                ),
            ],
            footer: "METRONOME / COUNT-IN".to_owned(),
        });
        state.page_total = 1;
        state
    }
}

fn index_label(index: usize) -> String {
    group_display_name(index)
}

fn group_display_name(index: usize) -> String {
    let letter = ControllerState::group_letter(index);
    if index >= 8 {
        format!("{}{}", letter, index / 8 + 1)
    } else {
        letter.to_string()
    }
}

fn python_float(value: f64) -> String {
    if (value.fract()).abs() < 1e-9 {
        format!("{value:.1}")
    } else {
        format_g(value)
    }
}

fn format_note_name(note: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!("{}{}", NAMES[usize::from(note % 12)], note as i32 / 12 - 2)
}

fn default_note_event() -> NoteEvent {
    NoteEvent {
        velocity: 100,
        probability: 100,
        length: None,
        note: None,
        poly: None,
        chord: None,
        extra: serde_json::Map::new(),
    }
}

fn parse_event_key(key: &str) -> Option<(usize, usize, u32)> {
    let mut parts = key.split(':');
    let pattern = parts.next()?.parse().ok()?;
    let pad = parts.next()?.parse().ok()?;
    let tick = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((pattern, pad, tick))
}

fn pad_has_sound(pad: &Pad) -> bool {
    pad.sample_path().is_some_and(|path| !path.is_empty())
        || pad.source_kind() == "MIDI"
        || pad
            .plugins
            .as_ref()
            .is_some_and(|plugins| !plugins.is_empty())
        || pad
            .routing
            .as_ref()
            .and_then(|routing| routing.midi_target.as_deref())
            .is_some_and(|target| target != "NONE")
}

/// Format a float like Python's `:g` for the small integer/fraction values used here.
fn format_g(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    if (value.fract()).abs() < 1e-9 {
        return format!("{}", value as i64);
    }
    let text = format!("{value}");
    text
}

fn format_gain(percent: f64) -> String {
    if percent <= 0.0 {
        "-INF DB".to_owned()
    } else {
        format!("{:.1} DB", 20.0 * (percent / 100.0).log10())
    }
}

fn format_pan(pan: f64) -> String {
    if pan == 0.0 {
        "CENTER".to_owned()
    } else {
        let side = if pan < 0.0 { "L" } else { "R" };
        format!("{} % {side}", format_g(pan.abs()))
    }
}
