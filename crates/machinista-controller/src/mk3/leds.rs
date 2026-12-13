//! MK3 LED encoding: 103 brightness values split across `0x80` and `0x81`.
//!
//! Ported from `app/mk3_protocol.py:49` (`led_reports`). The first 62 names are the `LED_NAMES`
//! the oracle exposes; the remaining 41 entries are unnamed in the original.

/// The 62 named MK3 lights (`app/mk3_protocol.py:11`).
pub const LED_NAMES: [&str; 62] = [
    "CHANNEL",
    "PLUG-IN",
    "ARRANGER",
    "MIXER",
    "BROWSE",
    "SAMPLING",
    "PAGE LEFT",
    "PAGE RIGHT",
    "FILE",
    "SETTINGS",
    "AUTO",
    "MACRO",
    "DISPLAY 1",
    "DISPLAY 2",
    "DISPLAY 3",
    "DISPLAY 4",
    "DISPLAY 5",
    "DISPLAY 6",
    "DISPLAY 7",
    "DISPLAY 8",
    "VOLUME",
    "SWING",
    "NOTE REPEAT",
    "TEMPO",
    "LOCK",
    "PITCH",
    "MOD",
    "PERFORM",
    "NOTES",
    "GROUP A",
    "GROUP B",
    "GROUP C",
    "GROUP D",
    "GROUP E",
    "GROUP F",
    "GROUP G",
    "GROUP H",
    "RESTART",
    "ERASE",
    "TAP",
    "FOLLOW",
    "PLAY",
    "REC",
    "STOP",
    "SHIFT",
    "FIXED VEL",
    "PAD MODE",
    "KEYBOARD",
    "CHORDS",
    "STEP",
    "SCENE",
    "PATTERN",
    "EVENTS",
    "VARIATION",
    "DUPLICATE",
    "SELECT",
    "SOLO",
    "MUTE",
    "MASTER UP",
    "MASTER LEFT",
    "MASTER RIGHT",
    "MASTER DOWN",
];

/// Brightness values 0-127 (`app/mk3_protocol.py:50`).
pub const MAX_VALUE: u8 = 127;
/// The 0x80 report carries the first 62 values.
pub const FIRST_REPORT: u8 = 0x80;
/// The 0x81 report carries the remaining 41.
pub const SECOND_REPORT: u8 = 0x81;
/// Total values the controller takes.
pub const VALUE_COUNT: usize = 103;

/// The LED value list was not 103 values in 0-127.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mk3LedError {
    WrongLength(usize),
    ValueOutOfRange(u16),
}

impl std::fmt::Display for Mk3LedError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Mk3LedError::WrongLength(length) => {
                write!(formatter, "MK3 LEDs need 103 values, got {length}")
            }
            Mk3LedError::ValueOutOfRange(value) => {
                write!(formatter, "MK3 LED value {value} is not 0-127")
            }
        }
    }
}

impl std::error::Error for Mk3LedError {}

/// The two LED reports: `(0x80, 63 bytes)` and `(0x81, 42 bytes)`.
pub fn led_reports(values: &[u8]) -> Result<([u8; 63], [u8; 42]), Mk3LedError> {
    if values.len() != VALUE_COUNT {
        return Err(Mk3LedError::WrongLength(values.len()));
    }
    if let Some(value) = values.iter().find(|value| **value > MAX_VALUE) {
        return Err(Mk3LedError::ValueOutOfRange(u16::from(*value)));
    }
    let mut first = [0u8; 63];
    first[0] = FIRST_REPORT;
    first[1..].copy_from_slice(&values[..62]);
    let mut second = [0u8; 42];
    second[0] = SECOND_REPORT;
    second[1..].copy_from_slice(&values[62..]);
    Ok((first, second))
}

/// A dark state: 103 zero values.
pub fn dark() -> [u8; VALUE_COUNT] {
    [0u8; VALUE_COUNT]
}

/// Set one named light, returning the updated list.
pub fn with_light(
    mut values: [u8; VALUE_COUNT],
    name: &str,
    value: u8,
) -> Option<[u8; VALUE_COUNT]> {
    let index = LED_NAMES.iter().position(|known| *known == name)?;
    values[index] = value;
    Some(values)
}
