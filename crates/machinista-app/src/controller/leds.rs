//! Live MK2 LED rules, ported from the original controller-core feedback contract.
//!
//! Button lights live in `0x82`, group/transport lights in `0x81` and pads in `0x80`. The rules
//! follow `SPEC/html/controller.html` (the approved LED table) and the original palette:
//! [LedState] carries logical 0-127 values, and unchanged reports are skipped by the session.

use machinista_controller::mk2::leds::{LedState, MAX_VALUE};

use super::state::ControllerState;
use machinista_controller::mk2::screens::{Page, ScreenState};

/// Group/pad palette from `app/mk2_display.py::PALETTE`.
pub const PALETTE: [[u8; 3]; 8] = [
    [100, 25, 0],
    [95, 0, 0],
    [95, 55, 0],
    [20, 90, 0],
    [0, 80, 45],
    [0, 40, 100],
    [60, 0, 100],
    [95, 0, 50],
];

/// Full button brightness (`app/mk2_display.py`).
pub const FULL: u8 = 85;
/// Dim button brightness.
pub const DIM: u8 = 8;
/// Available softkey brightness.
pub const SOFT: u8 = 25;
/// Page-left/right arrow brightness.
pub const PAGE: u8 = 35;
/// Count-in blink period in milliseconds (approximately 4 Hz).
pub const BLINK_MS: u64 = 250;

fn scale(rgb: [u8; 3], factor: f64) -> [u8; 3] {
    let channel = |value: u8| -> u8 {
        (f64::from(value) * factor)
            .round_ties_even()
            .clamp(0.0, f64::from(MAX_VALUE)) as u8
    };
    [channel(rgb[0]), channel(rgb[1]), channel(rgb[2])]
}

fn set_button(state: &mut LedState, name: &str, value: u8) {
    let _ = state.set_button(name, value);
}

fn set_transport(state: &mut LedState, name: &str, value: u8) {
    let _ = state.set_transport(name, value);
}

/// Build the live LED state for the current controller state and display snapshot.
///
/// `now_ms` drives the count-in blink; tests pass deterministic values.
pub fn render(state: &ControllerState, snapshot: &ScreenState, now_ms: u64) -> LedState {
    let mut leds = LedState::dark();
    let page = state.page;

    // Mode buttons: full on the matching page, dim otherwise.
    let mode = |active: bool| if active { FULL } else { DIM };
    set_button(&mut leds, "CONTROL", mode(page == Page::Pad));
    set_button(&mut leds, "STEP", mode(page == Page::Step));
    set_button(
        &mut leds,
        "BROWSE",
        mode(matches!(page, Page::Browse | Page::PresetLoad)),
    );
    set_button(
        &mut leds,
        "SCENE",
        mode(matches!(page, Page::Scene | Page::Song)),
    );
    set_button(
        &mut leds,
        "PATTERN",
        mode(matches!(
            page,
            Page::Pattern | Page::PatternGrid | Page::GridEdit
        )),
    );
    set_button(&mut leds, "GROUP", mode(page == Page::Group));
    set_button(&mut leds, "MUTE", mode(page == Page::Mute));
    set_button(&mut leds, "SOLO", mode(page == Page::Solo));
    set_button(&mut leds, "SELECT", mode(page == Page::Event));
    for name in ["SAMPLING", "PAD MODE", "NAVIGATE", "DUPLICATE"] {
        set_button(&mut leds, name, mode(state.held_buttons.contains(name)));
    }
    let (left, right) = page_directions(snapshot);
    set_button(&mut leds, "PAGE LEFT", if left { PAGE } else { 0 });
    set_button(&mut leds, "PAGE RIGHT", if right { PAGE } else { 0 });
    set_button(&mut leds, "ALL", mode(state.selected_pads == 0xffff));
    set_button(&mut leds, "AUTO", mode(state.held_buttons.contains("AUTO")));
    for name in ["VOLUME", "SWING", "TEMPO"] {
        set_button(
            &mut leds,
            name,
            mode(state.master_mode.as_deref() == Some(name)),
        );
    }
    set_button(&mut leds, "MASTER LEFT", DIM);
    set_button(&mut leds, "MASTER RIGHT", DIM);
    set_button(
        &mut leds,
        "ENTER",
        mode(state.held_buttons.contains("ENTER")),
    );
    set_button(
        &mut leds,
        "NOTE REPEAT",
        mode(state.held_buttons.contains("NOTE REPEAT")),
    );

    // Display 1-8 match the eight softkeys: full active, dim available, off blank/disabled.
    let active = softkey_active(snapshot);
    for (index, active) in active.iter().enumerate() {
        let key = snapshot.keys.get(index).map(String::as_str).unwrap_or("");
        let value = if key.is_empty() || key == "-" {
            0
        } else if *active {
            FULL
        } else {
            SOFT
        };
        set_button(&mut leds, &format!("DISPLAY {}", index + 1), value);
    }

    // Transport lights.
    let held = |name: &str| state.held_buttons.contains(name);
    set_transport(&mut leds, "RESTART", mode(held("RESTART")));
    set_transport(&mut leds, "TRANSPORT LEFT", mode(held("TRANSPORT LEFT")));
    set_transport(&mut leds, "TRANSPORT RIGHT", mode(held("TRANSPORT RIGHT")));
    set_transport(
        &mut leds,
        "GRID",
        mode(held("GRID") || matches!(page, Page::Options | Page::RecordSettings)),
    );
    set_transport(&mut leds, "PLAY", if state.playing { FULL } else { DIM });
    let rec = if state.count_in {
        if (now_ms / BLINK_MS).is_multiple_of(2) {
            FULL
        } else {
            0
        }
    } else if state.recording {
        FULL
    } else {
        DIM
    };
    set_transport(&mut leds, "REC", rec);
    set_transport(&mut leds, "ERASE", mode(held("ERASE")));
    set_transport(&mut leds, "SHIFT", if state.shift { FULL } else { DIM });

    // Groups A-H: current group full, loaded groups dim, muted/soloed groups adjusted.
    let any_group_solo = state
        .project
        .groups
        .iter()
        .any(|group| group.solo.unwrap_or(false));
    for index in 0..8 {
        if index >= state.project.groups.len() {
            let _ = leds.set_group(ControllerState::group_letter(index), [0, 0, 0]);
            continue;
        }
        let group = &state.project.groups[index];
        let rgb = if group.mute.unwrap_or(false) {
            [0, 0, 0]
        } else if any_group_solo && !group.solo.unwrap_or(false) {
            scale(PALETTE[index], 0.04)
        } else if matches!(page, Page::Mute | Page::Solo) {
            if index == state.group {
                PALETTE[index]
            } else {
                scale(PALETTE[index], 0.55)
            }
        } else if index == state.group {
            PALETTE[index]
        } else if state.group_loaded(index) {
            scale(PALETTE[index], 0.12)
        } else {
            [0, 0, 0]
        };
        let _ = leds.set_group(ControllerState::group_letter(index), rgb);
    }

    // Pads 1-16 in the current group's palette.
    let palette = PALETTE[state.group % 8];
    let group_audible = state.group_audible(state.group);
    for slot in 0..16usize {
        let present = state.pad_present(slot);
        let audible = state.pad_audible(slot);
        let focused = slot == state.pad;
        let held_pad = state.held_pads[slot];
        let value = match page {
            Page::Mute | Page::Solo => {
                if present {
                    if audible { 1.0 } else { 0.13 }
                } else {
                    0.0
                }
            }
            Page::Group => 0.0,
            Page::Scene => {
                let index = state.scene_bank * 16 + slot;
                if index == state.scene {
                    1.0
                } else if index < state.project.scenes.len() && state.scene_created(index) {
                    0.25
                } else {
                    0.0
                }
            }
            Page::Pattern => {
                let index = state.pattern_bank * 16 + slot;
                if index == state.pattern {
                    1.0
                } else if state.pattern_created(state.group, index) {
                    0.25
                } else {
                    0.0
                }
            }
            _ => {
                if !present {
                    0.0
                } else if audible && group_audible {
                    if held_pad || focused { 1.0 } else { 0.25 }
                } else {
                    0.13
                }
            }
        };
        let rgb = scale(palette, value);
        let _ = leds.set_pad(slot as u8, rgb);
    }
    leds
}

fn softkey_active(snapshot: &ScreenState) -> [bool; 8] {
    let mut active = [false; 8];
    for index in &snapshot.active_left {
        if *index < 4 {
            active[*index] = true;
        }
    }
    for index in &snapshot.active_right {
        if *index < 4 {
            active[4 + *index] = true;
        }
    }
    active
}

fn page_directions(snapshot: &ScreenState) -> (bool, bool) {
    (
        snapshot.page_index > 0,
        snapshot.page_total > 1 && snapshot.page_index + 1 < snapshot.page_total,
    )
}
