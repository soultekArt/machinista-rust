//! MK3 `0x01` input and `0x02` pad reports.
//!
//! Ported from `app/mk3_protocol.py:53-91` (`Decoder`). Input: 42 bytes, 10 button bytes
//! little-endian, master nibble at 11, eight little-endian `u16` knobs at 12, strip `u16` at 30,
//! three pedal `u16` at 36. Pads: 64 bytes of triples from byte 1.

use crate::ControlEvent;
use crate::mk2::pads::PAD_SLOTS;

/// Input report id (`app/mk3_protocol.py:56`).
pub const INPUT_REPORT_ID: u8 = 0x01;
/// Input report length.
pub const INPUT_REPORT_LEN: usize = 42;
/// Pad report id (`app/mk3_protocol.py:72`).
pub const PAD_REPORT_ID: u8 = 0x02;
/// Pad report length.
pub const PAD_REPORT_LEN: usize = 64;
/// Master counter modulus (`app/mk3_protocol.py:59`).
pub const MASTER_MODULUS: u16 = 16;
/// Knob counter modulus.
pub const KNOB_MODULUS: u16 = 1000;
/// The strip clamps at 1024 (`app/mk3_protocol.py:66`).
pub const STRIP_MAX: u16 = 1024;
/// A pedal event needs more than 16 counts of movement (`app/mk3_protocol.py:69`).
pub const PEDAL_THRESHOLD: u16 = 16;

/// Named MK3 buttons: bit and label (`app/mk3_protocol.py:10`, sorted by bit).
pub const BUTTON_BITS: &[(u16, &str)] = &[
    (0, "MASTER PUSH"),
    (2, "MASTER UP"),
    (3, "MASTER RIGHT"),
    (4, "MASTER DOWN"),
    (5, "MASTER LEFT"),
    (6, "SHIFT"),
    (7, "DISPLAY 8"),
    (8, "GROUP A"),
    (9, "GROUP B"),
    (10, "GROUP C"),
    (11, "GROUP D"),
    (12, "GROUP E"),
    (13, "GROUP F"),
    (14, "GROUP G"),
    (15, "GROUP H"),
    (16, "NOTES"),
    (17, "VOLUME"),
    (18, "SWING"),
    (19, "TEMPO"),
    (20, "NOTE REPEAT"),
    (21, "LOCK"),
    (24, "PAD MODE"),
    (25, "KEYBOARD"),
    (26, "CHORDS"),
    (27, "STEP"),
    (28, "FIXED VEL"),
    (29, "SCENE"),
    (30, "PATTERN"),
    (31, "EVENTS"),
    (33, "VARIATION"),
    (34, "DUPLICATE"),
    (35, "SELECT"),
    (36, "SOLO"),
    (37, "MUTE"),
    (38, "PITCH"),
    (39, "MOD"),
    (40, "PERFORM"),
    (41, "RESTART"),
    (42, "ERASE"),
    (43, "TAP"),
    (44, "FOLLOW"),
    (45, "PLAY"),
    (46, "REC"),
    (47, "STOP"),
    (48, "MACRO"),
    (49, "SETTINGS"),
    (50, "PAGE RIGHT"),
    (51, "SAMPLING"),
    (52, "MIXER"),
    (53, "PLUG-IN"),
    (56, "CHANNEL"),
    (57, "ARRANGER"),
    (58, "BROWSE"),
    (59, "PAGE LEFT"),
    (60, "FILE"),
    (61, "AUTO"),
    (64, "DISPLAY 1"),
    (65, "DISPLAY 2"),
    (66, "DISPLAY 3"),
    (67, "DISPLAY 4"),
    (68, "DISPLAY 5"),
    (69, "DISPLAY 6"),
    (70, "DISPLAY 7"),
    (71, "MASTER TOUCH"),
    (72, "KNOB 8 TOUCH"),
    (73, "KNOB 7 TOUCH"),
    (74, "KNOB 6 TOUCH"),
    (75, "KNOB 5 TOUCH"),
    (76, "KNOB 4 TOUCH"),
    (77, "KNOB 3 TOUCH"),
    (78, "KNOB 2 TOUCH"),
    (79, "KNOB 1 TOUCH"),
];

/// The name for a raw button bit, if the MK3 names it.
pub fn button_name(control: u16) -> Option<&'static str> {
    BUTTON_BITS
        .iter()
        .find(|(bit, _)| *bit == control)
        .map(|(_, name)| *name)
}

/// The slot for a raw pad channel (`app/mk3_protocol.py:9`, same tuple as the MK2).
pub fn pad_slot(channel: u8) -> u8 {
    PAD_SLOTS
        .get(usize::from(channel))
        .copied()
        .unwrap_or(channel)
}

fn be16(data: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([data[offset], data[offset + 1]])
}

/// Signed counter delta; half a turn is ambiguous and dropped.
fn wrap_delta(value: u16, old: u16, modulus: u16) -> i16 {
    let modulus = i32::from(modulus);
    ((i32::from(value) - i32::from(old) + modulus + modulus / 2) % modulus - modulus / 2) as i16
}

/// MK3 button, encoder, strip and pedal decoder.
#[derive(Debug, Default, Clone)]
pub struct Mk3InputDecoder {
    buttons: u128,
    counters: Option<[u16; 9]>,
    strip: u16,
    pedals: Option<[u16; 3]>,
}

impl Mk3InputDecoder {
    /// A decoder with no counter or pedal baseline yet.
    pub fn new() -> Mk3InputDecoder {
        Mk3InputDecoder::default()
    }

    /// Decode one 42-byte report; returns `false` for a shape the controller never sends.
    pub fn decode(&mut self, report: &[u8], events: &mut Vec<ControlEvent>) -> bool {
        if report.len() != INPUT_REPORT_LEN || report[0] != INPUT_REPORT_ID {
            return false;
        }
        let mut buttons = 0u128;
        for (index, byte) in report[1..11].iter().enumerate() {
            buttons |= u128::from(*byte) << (index * 8);
        }
        let mut counters = [0u16; 9];
        counters[0] = u16::from(report[11] & 0x0f);
        for index in 0..8 {
            counters[index + 1] = be16(report, 12 + index * 2);
            if counters[index + 1] > KNOB_MODULUS - 1 {
                return false;
            }
        }

        for (bit, _) in BUTTON_BITS {
            let mask = 1u128 << bit;
            if (buttons ^ self.buttons) & mask != 0 {
                events.push(ControlEvent::Button {
                    control: *bit,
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
                let delta = wrap_delta(counters[index], previous[index], modulus);
                if delta != 0 && delta != -((modulus / 2) as i16) {
                    events.push(ControlEvent::Encoder {
                        index: index as u8,
                        delta,
                    });
                }
            }
        }
        self.counters = Some(counters);

        let strip = be16(report, 30);
        if strip != self.strip {
            self.strip = strip;
            events.push(ControlEvent::Strip {
                value: strip.min(STRIP_MAX),
            });
        }

        let pedals = [be16(report, 36), be16(report, 38), be16(report, 40)];
        if let Some(previous) = self.pedals {
            for index in 0..3 {
                if pedals[index].abs_diff(previous[index]) > PEDAL_THRESHOLD {
                    events.push(ControlEvent::Pedal {
                        index: index as u8,
                        value: pedals[index],
                    });
                }
            }
        }
        self.pedals = Some(pedals);
        true
    }
}

/// Scale a 0-2000 contact count to 1-127 (`app/mk3_protocol.py:82`).
fn contact_value(value: u16) -> u16 {
    let scaled = f64::from(value) * 127.0 / 2000.0;
    (scaled.round_ties_even() as u16).clamp(1, 127)
}

/// Scale a 0-4095 pressure count to 0-127 (`app/mk3_protocol.py:86`).
fn pressure_value(value: u16) -> u16 {
    let scaled = (f64::from(value) / 4095.0).powf(0.55) * 127.0;
    scaled.round_ties_even().min(127.0) as u16
}

/// MK3 pad decoder: contact, attack, release and pressure with the original scaling.
#[derive(Debug, Clone, Default)]
pub struct Mk3PadDecoder {
    active: [bool; 16],
    contacts: [bool; 16],
    idle_pressure: bool,
}

impl Mk3PadDecoder {
    /// A decoder with idle pressure events off (the oracle default).
    pub fn new() -> Mk3PadDecoder {
        Mk3PadDecoder::default()
    }

    /// Emit pressure for idle contacts too (`Decoder(idle_pressure=True)`).
    pub fn set_idle_pressure(&mut self, enabled: bool) {
        self.idle_pressure = enabled;
    }

    /// Decode one 64-byte pad report; the first all-zero triple ends the list.
    pub fn decode(&mut self, report: &[u8], events: &mut Vec<ControlEvent>) -> bool {
        if report.len() != PAD_REPORT_LEN || report[0] != PAD_REPORT_ID {
            return false;
        }
        for offset in (1..PAD_REPORT_LEN).step_by(3) {
            if offset + 3 > PAD_REPORT_LEN {
                break;
            }
            let raw = report[offset];
            let kind_byte = report[offset + 1];
            let low = u16::from(report[offset + 2]);
            if raw == 0 && kind_byte == 0 && low == 0 && offset > 1 {
                break;
            }
            if raw > 15 {
                continue;
            }
            let kind = kind_byte & 0xf0;
            let value = (u16::from(kind_byte & 0x0f) << 8) | low;
            let slot = pad_slot(raw);
            if kind == 0 && value == 0 {
                continue;
            }
            match kind {
                0x00 => {
                    self.contacts[usize::from(slot)] = true;
                    events.push(ControlEvent::PadContact {
                        slot,
                        pressure: contact_value(value),
                    });
                }
                0x10 => {
                    if self.active[usize::from(slot)] {
                        events.push(ControlEvent::PadOff { slot, peak: 0 });
                    }
                    self.active[usize::from(slot)] = true;
                    events.push(ControlEvent::PadOn {
                        slot,
                        pressure: contact_value(value),
                    });
                }
                0x20 | 0x30 => {
                    if self.active[usize::from(slot)] {
                        self.active[usize::from(slot)] = false;
                        events.push(ControlEvent::PadOff { slot, peak: 0 });
                    }
                    if self.contacts[usize::from(slot)] {
                        self.contacts[usize::from(slot)] = false;
                        events.push(ControlEvent::PadContactOff { slot });
                    }
                }
                0x40 => {
                    let known = self.active[usize::from(slot)] || self.contacts[usize::from(slot)];
                    if known {
                        events.push(ControlEvent::PadPressure {
                            slot,
                            pressure: pressure_value(value),
                        });
                    } else if self.idle_pressure {
                        events.push(ControlEvent::PadIdlePressure {
                            slot,
                            pressure: contact_value(value),
                        });
                    }
                }
                _ => {}
            }
        }
        true
    }
}
