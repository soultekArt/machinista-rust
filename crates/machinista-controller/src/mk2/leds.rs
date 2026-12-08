//! MK2 LED encoders, from named lights (ticket 0130).
//!
//! Ported from `app/mk2_protocol.py:41` (`led_reports`): `0x82` mono button lights (31),
//! `0x81` eight group colours plus eight transport lights at 49..56, `0x80` sixteen pad colours in
//! `PAD_SLOTS` order. Brightness and colour channels are 0-127.

/// Button lights in report order (`app/mk2_protocol.py:15`).
pub const LED_BUTTONS: [&str; 31] = [
    "CONTROL",
    "STEP",
    "BROWSE",
    "SAMPLING",
    "PAGE LEFT",
    "PAGE RIGHT",
    "ALL",
    "AUTO",
    "DISPLAY 1",
    "DISPLAY 2",
    "DISPLAY 3",
    "DISPLAY 4",
    "DISPLAY 5",
    "DISPLAY 6",
    "DISPLAY 7",
    "DISPLAY 8",
    "SCENE",
    "PATTERN",
    "PAD MODE",
    "NAVIGATE",
    "DUPLICATE",
    "SELECT",
    "SOLO",
    "MUTE",
    "VOLUME",
    "SWING",
    "TEMPO",
    "MASTER LEFT",
    "MASTER RIGHT",
    "ENTER",
    "NOTE REPEAT",
];

/// Transport lights in report order (`app/mk2_protocol.py:16`).
pub const TRANSPORT: [&str; 8] = [
    "RESTART",
    "TRANSPORT LEFT",
    "TRANSPORT RIGHT",
    "GRID",
    "PLAY",
    "REC",
    "ERASE",
    "SHIFT",
];

/// The maximum brightness/colour value (`app/mk2_protocol.py:43`).
pub const MAX_VALUE: u8 = 127;

/// A named light nobody has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedError {
    UnknownLight,
    ValueOutOfRange(u16),
    UnknownGroup(char),
    UnknownPad(u8),
}

impl std::fmt::Display for LedError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LedError::UnknownLight => formatter.write_str("unknown MK2 LED name"),
            LedError::ValueOutOfRange(value) => {
                write!(formatter, "MK2 LED value {value} is not 0-127")
            }
            LedError::UnknownGroup(group) => write!(formatter, "unknown MK2 group {group}"),
            LedError::UnknownPad(slot) => write!(formatter, "unknown MK2 pad slot {slot}"),
        }
    }
}

impl std::error::Error for LedError {}

/// Every light on the MK2, by logical name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LedState {
    buttons: [u8; LED_BUTTONS.len()],
    transport: [u8; TRANSPORT.len()],
    groups: [[u8; 3]; 8],
    pads: [[u8; 3]; 16],
}

fn check(value: u8) -> Result<(), LedError> {
    if value > MAX_VALUE {
        Err(LedError::ValueOutOfRange(u16::from(value)))
    } else {
        Ok(())
    }
}

fn check_rgb(rgb: [u8; 3]) -> Result<(), LedError> {
    for value in rgb {
        check(value)?;
    }
    Ok(())
}

impl LedState {
    /// Every light off.
    pub fn dark() -> LedState {
        LedState::default()
    }

    /// Set one button light by its name.
    pub fn set_button(&mut self, name: &str, value: u8) -> Result<(), LedError> {
        check(value)?;
        let index = LED_BUTTONS
            .iter()
            .position(|known| *known == name)
            .ok_or(LedError::UnknownLight)?;
        self.buttons[index] = value;
        Ok(())
    }

    /// Set one transport light by its name.
    pub fn set_transport(&mut self, name: &str, value: u8) -> Result<(), LedError> {
        check(value)?;
        let index = TRANSPORT
            .iter()
            .position(|known| *known == name)
            .ok_or(LedError::UnknownLight)?;
        self.transport[index] = value;
        Ok(())
    }

    /// Set a group colour, A-H.
    pub fn set_group(&mut self, group: char, rgb: [u8; 3]) -> Result<(), LedError> {
        check_rgb(rgb)?;
        let upper = group.to_ascii_uppercase();
        if !('A'..='H').contains(&upper) {
            return Err(LedError::UnknownGroup(group));
        }
        self.groups[usize::from(upper as u8 - b'A')] = rgb;
        Ok(())
    }

    /// Set a pad colour by physical slot, 0-15.
    pub fn set_pad(&mut self, slot: u8, rgb: [u8; 3]) -> Result<(), LedError> {
        check_rgb(rgb)?;
        if usize::from(slot) >= 16 {
            return Err(LedError::UnknownPad(slot));
        }
        self.pads[usize::from(slot)] = rgb;
        Ok(())
    }

    /// The button light value, for diagnostics.
    pub fn button(&self, name: &str) -> Option<u8> {
        LED_BUTTONS
            .iter()
            .position(|known| *known == name)
            .map(|index| self.buttons[index])
    }

    /// The three reports: `(0x82 mono, 0x81 groups and transport, 0x80 pads)`.
    pub fn reports(&self) -> ([u8; 32], [u8; 57], [u8; 49]) {
        let mut mono = [0u8; 32];
        mono[0] = 0x82;
        mono[1..].copy_from_slice(&self.buttons);

        let mut group = [0u8; 57];
        group[0] = 0x81;
        for (index, rgb) in self.groups.iter().enumerate() {
            // The oracle duplicates each colour: `rgb*2` over six bytes.
            let start = 1 + index * 6;
            group[start..start + 3].copy_from_slice(rgb);
            group[start + 3..start + 6].copy_from_slice(rgb);
        }
        group[49..57].copy_from_slice(&self.transport);

        let mut pad = [0u8; 49];
        pad[0] = 0x80;
        for (raw, slot) in crate::mk2::pads::PAD_SLOTS.iter().enumerate() {
            let start = 1 + raw * 3;
            pad[start..start + 3].copy_from_slice(&self.pads[usize::from(*slot)]);
        }
        (mono, group, pad)
    }
}

/// One state per light: 31 button lights, 8 groups, 8 transport lights, 16 pads.
///
/// The probe walks these in order, so every named light is shown exactly once.
pub fn test_pattern() -> Vec<LedState> {
    let mut states = Vec::with_capacity(LED_BUTTONS.len() + TRANSPORT.len() + 8 + 16);
    for (index, name) in LED_BUTTONS.iter().enumerate() {
        let mut state = LedState::dark();
        state.buttons[index] = MAX_VALUE;
        debug_assert_eq!(state.button(name), Some(MAX_VALUE));
        states.push(state);
    }
    for index in 0..8 {
        let mut state = LedState::dark();
        state.groups[index] = [MAX_VALUE, 0, 0];
        states.push(state);
    }
    for (index, _) in TRANSPORT.iter().enumerate() {
        let mut state = LedState::dark();
        state.transport[index] = MAX_VALUE;
        states.push(state);
    }
    for slot in 0..16u8 {
        let mut state = LedState::dark();
        state.pads[usize::from(slot)] = [0, MAX_VALUE, 0];
        states.push(state);
    }
    states
}
