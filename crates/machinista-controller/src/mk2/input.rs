//! MK2 `0x01` input report: buttons, master encoder and eight knobs.
//!
//! Ported from the oracle: `app/mk2_protocol.py:59` (`ButtonsDecoder`) and
//! `src/controller/maschine_mk2.cpp:17` (`MaschineMk2Decoder::decode`). Layout: id, 7 button bytes
//! little-endian (48 bits), master counter nibble, eight little-endian `u16` knobs. This module is
//! the button/encoder half only; the pad report is [`crate::mk2::pads`].

use crate::ControlEvent;

/// Report id for the combined button/encoder frame (`app/mk2_protocol.py:64`).
pub const REPORT_ID: u8 = 0x01;

/// Fixed report length (`src/controller/maschine_mk2.cpp:19`).
pub const REPORT_LEN: usize = 25;

/// The 48 button names, bit 0 first (`app/mk2_protocol.py:9`, `maschine_mk2.cpp:4`).
pub const BUTTONS: [&str; 48] = [
    "DISPLAY 1",
    "DISPLAY 2",
    "DISPLAY 3",
    "DISPLAY 4",
    "DISPLAY 5",
    "DISPLAY 6",
    "DISPLAY 7",
    "DISPLAY 8",
    "CONTROL",
    "STEP",
    "BROWSE",
    "SAMPLING",
    "PAGE LEFT",
    "PAGE RIGHT",
    "ALL",
    "AUTO",
    "VOLUME",
    "SWING",
    "TEMPO",
    "MASTER LEFT",
    "MASTER RIGHT",
    "ENTER",
    "NOTE REPEAT",
    "MASTER PUSH",
    "GROUP A",
    "GROUP B",
    "GROUP C",
    "GROUP D",
    "GROUP E",
    "GROUP F",
    "GROUP G",
    "GROUP H",
    "RESTART",
    "TRANSPORT LEFT",
    "TRANSPORT RIGHT",
    "GRID",
    "PLAY",
    "REC",
    "ERASE",
    "SHIFT",
    "SCENE",
    "PATTERN",
    "PAD MODE",
    "NAVIGATE",
    "DUPLICATE",
    "SELECT",
    "SOLO",
    "MUTE",
];

/// The master encoder wraps at 16; the knobs at 1000 (`maschine_mk2.cpp:22`).
pub const MASTER_MODULUS: u16 = 16;
/// A knob's counter range (`maschine_mk2.cpp:23`).
pub const KNOB_MODULUS: u16 = 1000;

/// The button name for a raw bit; `UNMAPPED` outside the 48 controls.
pub fn button_name(control: u16) -> &'static str {
    BUTTONS
        .get(usize::from(control))
        .copied()
        .unwrap_or("UNMAPPED")
}

/// MK2 button and encoder decoder. The first valid report is the baseline.
#[derive(Debug, Default, Clone)]
pub struct Mk2InputDecoder {
    buttons: u64,
    counters: Option<[u16; 9]>,
}

impl Mk2InputDecoder {
    /// A decoder with no baseline yet.
    pub fn new() -> Mk2InputDecoder {
        Mk2InputDecoder::default()
    }

    /// Decode one report into `events`. Returns `false` and changes nothing when the report is
    /// malformed: short, wrong id, a nibble above 15 or a knob count above 999.
    pub fn decode(&mut self, report: &[u8], events: &mut Vec<ControlEvent>) -> bool {
        if report.len() != REPORT_LEN || report[0] != REPORT_ID || report[8] > 15 {
            return false;
        }
        let mut next = [0u16; 9];
        next[0] = u16::from(report[8]);
        for index in 0..8 {
            let low = u16::from(report[9 + index * 2]);
            let high = u16::from(report[10 + index * 2]);
            let value = low | (high << 8);
            if value >= KNOB_MODULUS {
                return false;
            }
            next[index + 1] = value;
        }

        let buttons = u64::from_le_bytes([
            report[1], report[2], report[3], report[4], report[5], report[6], report[7], 0,
        ]);
        for bit in 0..48u16 {
            let mask = 1u64 << bit;
            if (buttons ^ self.buttons) & mask != 0 {
                events.push(ControlEvent::Button {
                    control: bit,
                    pressed: buttons & mask != 0,
                });
            }
        }
        self.buttons = buttons;

        if let Some(previous) = self.counters {
            for index in 0..9 {
                let modulus = if index == 0 {
                    MASTER_MODULUS
                } else {
                    KNOB_MODULUS
                };
                let delta = wrap_delta(next[index], previous[index], modulus);
                if delta != 0 && delta != -((modulus / 2) as i16) {
                    events.push(ControlEvent::Encoder {
                        index: index as u8,
                        delta,
                    });
                }
            }
        }
        self.counters = Some(next);
        true
    }
}

/// Signed counter delta, `(value - old + m/2) mod m - m/2` (`maschine_mk2.cpp:26`).
fn wrap_delta(value: u16, old: u16, modulus: u16) -> i16 {
    let modulus = i32::from(modulus);
    let value = i32::from(value);
    let old = i32::from(old);
    let delta = (value - old + modulus + modulus / 2) % modulus - modulus / 2;
    delta as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_button_has_a_name() {
        for bit in 0..BUTTONS.len() as u16 {
            assert_ne!(button_name(bit), "UNMAPPED");
        }
        assert_eq!(button_name(48), "UNMAPPED");
    }

    #[test]
    fn the_delta_math_wraps_in_both_directions() {
        assert_eq!(wrap_delta(1, 0, 16), 1);
        assert_eq!(wrap_delta(0, 15, 16), 1);
        assert_eq!(wrap_delta(999, 0, 1000), -1);
        assert_eq!(wrap_delta(0, 999, 1000), 1);
        assert_eq!(wrap_delta(8, 0, 16), -8, "half a turn is ambiguous");
    }
}
