//! MK3 display brightness/contrast through the F8/F9 feature reports.
//!
//! Same read-modify-write contract as the MK2 (`app/mk3_protocol.py:31`), with the MK3 geometry:
//! 480x272 packed little-endian at bytes 1-4 and byte 5 = 16, brightness at byte 8, contrast at
//! byte 9. The transport is the shared [`FeatureReports`] trait.

pub use crate::mk2::settings::FeatureReports;
use crate::mk2::settings::{BRIGHTNESS, CONTRAST, FEATURE_BYTES};

/// The left display register.
pub const LEFT_REGISTER: u8 = 0xf8;
/// The right display register.
pub const RIGHT_REGISTER: u8 = 0xf9;
/// Expected `u16` geometry at byte 1.
pub const WIDTH: u16 = 480;
/// Expected `u16` geometry at byte 3.
pub const HEIGHT: u16 = 272;
/// Expected byte 5.
pub const DEPTH: u8 = 16;

/// Why the settings could not be applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mk3SettingsError {
    /// A requested value is outside 0-100.
    InvalidValue { key: &'static str, value: u16 },
    /// The device answered with a report the MK3 does not produce.
    InvalidReport { report: u8 },
    /// The transport failed.
    Device(String),
    /// The write was accepted but the read-back disagrees.
    Readback,
}

impl std::fmt::Display for Mk3SettingsError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Mk3SettingsError::InvalidValue { key, value } => {
                write!(formatter, "invalid MK3 {key} {value}; expected 0-100")
            }
            Mk3SettingsError::InvalidReport { report } => {
                write!(formatter, "unexpected MK3 display report {report:#04x}")
            }
            Mk3SettingsError::Device(message) => formatter.write_str(message),
            Mk3SettingsError::Readback => {
                formatter.write_str("MK3 display settings readback mismatch")
            }
        }
    }
}

impl std::error::Error for Mk3SettingsError {}

/// Brightness and contrast, both 0-100.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mk3DisplaySettings {
    brightness: u8,
    contrast: u8,
}

impl Mk3DisplaySettings {
    /// Check both values at the boundary.
    pub fn new(brightness: u8, contrast: u8) -> Result<Mk3DisplaySettings, Mk3SettingsError> {
        if brightness > 100 {
            return Err(Mk3SettingsError::InvalidValue {
                key: "brightness",
                value: u16::from(brightness),
            });
        }
        if contrast > 100 {
            return Err(Mk3SettingsError::InvalidValue {
                key: "contrast",
                value: u16::from(contrast),
            });
        }
        Ok(Mk3DisplaySettings {
            brightness,
            contrast,
        })
    }

    /// The requested brightness.
    pub fn brightness(self) -> u8 {
        self.brightness
    }

    /// The requested contrast.
    pub fn contrast(self) -> u8 {
        self.contrast
    }
}

fn read(
    device: &mut impl FeatureReports,
    report: u8,
) -> Result<[u8; FEATURE_BYTES], Mk3SettingsError> {
    let data = device.read(report).map_err(Mk3SettingsError::Device)?;
    let width = u16::from_le_bytes([data[1], data[2]]);
    let height = u16::from_le_bytes([data[3], data[4]]);
    if data[0] != report
        || width != WIDTH
        || height != HEIGHT
        || data[5] != DEPTH
        || data[BRIGHTNESS] > 100
        || data[CONTRAST] > 100
    {
        return Err(Mk3SettingsError::InvalidReport { report });
    }
    Ok(data)
}

/// Apply brightness and contrast to both display registers and verify the read-back.
pub fn configure_displays(
    device: &mut impl FeatureReports,
    settings: &Mk3DisplaySettings,
) -> Result<Mk3DisplaySettings, Mk3SettingsError> {
    let before = [read(device, LEFT_REGISTER)?, read(device, RIGHT_REGISTER)?];
    for (index, register) in [LEFT_REGISTER, RIGHT_REGISTER].into_iter().enumerate() {
        let mut data = before[index];
        data[BRIGHTNESS] = settings.brightness;
        data[CONTRAST] = settings.contrast;
        debug_assert_eq!(data[0], register);
        if data != before[index] {
            device.write(data).map_err(Mk3SettingsError::Device)?;
        }
    }
    let after = [read(device, LEFT_REGISTER)?, read(device, RIGHT_REGISTER)?];
    let applied = after.iter().all(|report| {
        report[BRIGHTNESS] == settings.brightness && report[CONTRAST] == settings.contrast
    });
    if !applied {
        return Err(Mk3SettingsError::Readback);
    }
    Ok(*settings)
}
