//! MK2 display brightness/contrast through the F8/F9 feature reports.
//!
//! Port of `app/mk2_settings.py`: 11-byte reports, `[id, 0, 1, 64, 0, ...]`, brightness at byte 8
//! and contrast at byte 9, read-modify-write so every other field survives, then read back and
//! verify. The transport supplies [`FeatureReports`]; tests use a fake.

/// The left display register.
pub const LEFT_REGISTER: u8 = 0xf8;
/// The right display register.
pub const RIGHT_REGISTER: u8 = 0xf9;
/// Feature report length (`app/mk2_settings.py:11`).
pub const FEATURE_BYTES: usize = 11;
/// Brightness byte offset.
pub const BRIGHTNESS: usize = 8;
/// Contrast byte offset.
pub const CONTRAST: usize = 9;

/// The transport's feature-report access.
pub trait FeatureReports {
    /// Read one 11-byte feature report.
    fn read(&mut self, report: u8) -> Result<[u8; FEATURE_BYTES], String>;
    /// Write one 11-byte feature report.
    fn write(&mut self, data: [u8; FEATURE_BYTES]) -> Result<(), String>;
}

/// Why the settings could not be applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisplayError {
    /// A requested value is outside 0-100.
    InvalidValue { key: &'static str, value: u16 },
    /// The device answered with a report the MK2 does not produce.
    InvalidReport { report: u8 },
    /// The transport failed.
    Device(String),
    /// The write was accepted but the read-back disagrees.
    Readback,
}

impl std::fmt::Display for DisplayError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DisplayError::InvalidValue { key, value } => {
                write!(formatter, "invalid MK2 {key} {value}; expected 0-100")
            }
            DisplayError::InvalidReport { report } => {
                write!(formatter, "unexpected MK2 display report {report:#04x}")
            }
            DisplayError::Device(message) => formatter.write_str(message),
            DisplayError::Readback => formatter.write_str("MK2 display settings readback mismatch"),
        }
    }
}

impl std::error::Error for DisplayError {}

/// Brightness and contrast, both 0-100.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplaySettings {
    brightness: u8,
    contrast: u8,
}

impl DisplaySettings {
    /// Check both values at the boundary (`app/mk2_settings.py:32`).
    pub fn new(brightness: u8, contrast: u8) -> Result<DisplaySettings, DisplayError> {
        if brightness > 100 {
            return Err(DisplayError::InvalidValue {
                key: "brightness",
                value: u16::from(brightness),
            });
        }
        if contrast > 100 {
            return Err(DisplayError::InvalidValue {
                key: "contrast",
                value: u16::from(contrast),
            });
        }
        Ok(DisplaySettings {
            brightness,
            contrast,
        })
    }

    /// The requested brightness.
    pub fn brightness(self) -> u8 {
        self.brightness
    }

    /// The requested contrast (both registers get it).
    pub fn contrast(self) -> u8 {
        self.contrast
    }
}

fn read(device: &mut impl FeatureReports, report: u8) -> Result<[u8; FEATURE_BYTES], DisplayError> {
    let data = device.read(report).map_err(DisplayError::Device)?;
    if data[0] != report
        || data[1..5] != [0, 1, 64, 0]
        || data[BRIGHTNESS] > 100
        || data[CONTRAST] > 100
    {
        return Err(DisplayError::InvalidReport { report });
    }
    Ok(data)
}

/// Apply brightness and contrast to both display registers and verify the read-back.
pub fn configure_displays(
    device: &mut impl FeatureReports,
    settings: &DisplaySettings,
) -> Result<DisplaySettings, DisplayError> {
    let before = [read(device, LEFT_REGISTER)?, read(device, RIGHT_REGISTER)?];
    for (index, register) in [LEFT_REGISTER, RIGHT_REGISTER].into_iter().enumerate() {
        let mut data = before[index];
        data[BRIGHTNESS] = settings.brightness;
        data[CONTRAST] = settings.contrast;
        debug_assert_eq!(data[0], register);
        if data != before[index] {
            device.write(data).map_err(DisplayError::Device)?;
        }
    }
    let after = [read(device, LEFT_REGISTER)?, read(device, RIGHT_REGISTER)?];
    let applied = after.iter().all(|report| {
        report[BRIGHTNESS] == settings.brightness && report[CONTRAST] == settings.contrast
    });
    if !applied {
        return Err(DisplayError::Readback);
    }
    Ok(*settings)
}
