//! The controller surface: models, transports and display/LED frames.
//!
//! Protocol modules live per model: `mk2` from ticket 0127, `mk3` from ticket 0131. The
//! [`Controller`] trait is the seam a transport implements (DESIGN.md section 5.4); raw HID report
//! bytes never leave the driver.

use std::time::Duration;

pub mod mk2;
pub mod mk3;

/// Which Maschine surface is attached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControllerKind {
    Mk2,
    Mk3,
}

impl ControllerKind {
    /// The USB identity of this surface, as the udev rule and the probes match it.
    pub fn usb_id(self) -> (u16, Vec<u16>) {
        match self {
            ControllerKind::Mk2 => (0x17cc, vec![0x1140]),
            ControllerKind::Mk3 => (0x17cc, vec![0x1600, 0x1820]),
        }
    }

    /// The model name used in messages.
    pub fn as_str(self) -> &'static str {
        match self {
            ControllerKind::Mk2 => "MK2",
            ControllerKind::Mk3 => "MK3",
        }
    }
}

/// A decoded control action. Raw HID report bytes never leave the driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlEvent {
    /// A button edge; `control` is the model's raw bit.
    Button { control: u16, pressed: bool },
    /// An encoder step; `index` 0 is the master, 1-8 the knobs on both models.
    Encoder { index: u8, delta: i16 },
    /// A pad attack with the raw model pressure.
    PadOn { slot: u8, pressure: u16 },
    /// A held pad whose pressure changed.
    PadPressure { slot: u8, pressure: u16 },
    /// A pad release; `peak` is the held peak pressure.
    PadOff { slot: u8, peak: u16 },
    /// MK3 contact (finger resting, not yet an attack).
    PadContact { slot: u8, pressure: u16 },
    /// MK3 contact ended.
    PadContactOff { slot: u8 },
    /// MK3 idle pressure while no attack is active.
    PadIdlePressure { slot: u8, pressure: u16 },
    /// The touch strip moved.
    Strip { value: u16 },
    /// A pedal moved past the report threshold.
    Pedal { index: u8, value: u16 },
    /// The device went away.
    Disconnected,
}

/// One screen's pixels: mono for MK2, RGB565 for MK3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisplayFrame {
    Mono {
        width: u16,
        height: u16,
        pixels: Vec<u8>,
    },
    Rgb565 {
        width: u16,
        height: u16,
        pixels: Vec<u8>,
    },
}

/// The driver seam: real HID and replay transports implement the same trait.
pub trait Controller {
    fn kind(&self) -> ControllerKind;
    fn poll(&mut self, timeout: Duration) -> Result<Vec<ControlEvent>, ControllerError>;
    fn submit_frame(&mut self, frame: DisplayFrame) -> Result<(), ControllerError>;
}

/// A controller failure that can be shown to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControllerError {
    NotFound(ControllerKind),
    PermissionDenied { path: String },
    Io(String),
}

impl std::fmt::Display for ControllerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ControllerError::NotFound(kind) => write!(f, "no {} controller found", kind.as_str()),
            ControllerError::PermissionDenied { path } => {
                write!(f, "permission denied for {path}; install the udev rule")
            }
            ControllerError::Io(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for ControllerError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_controller_is_a_named_error() {
        let error = ControllerError::NotFound(ControllerKind::Mk2);
        assert!(error.to_string().contains("MK2"));
    }

    #[test]
    fn the_two_supported_models_are_mk2_and_mk3() {
        assert_ne!(ControllerKind::Mk2, ControllerKind::Mk3);
        assert_eq!(ControllerKind::Mk2.usb_id(), (0x17cc, vec![0x1140]));
        assert_eq!(ControllerKind::Mk3.usb_id(), (0x17cc, vec![0x1600, 0x1820]));
    }
}
