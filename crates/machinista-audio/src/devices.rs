//! Device enumeration and capability reporting (ticket 0140).
//!
//! The functions take names and return plain data; tests exercise the formatting and matching
//! logic without a sound card, and the CLI prints the result. A machine with no devices is a normal
//! empty list, not an error.

use cpal::traits::{DeviceTrait, HostTrait};

/// One supported stream range reported by a device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportedConfig {
    /// Channel count.
    pub channels: u16,
    /// Lowest supported sample rate.
    pub min_rate: u32,
    /// Highest supported sample rate.
    pub max_rate: u32,
    /// Sample format name, such as `F32`.
    pub sample_format: String,
}

impl SupportedConfig {
    /// Does this range accept `rate` and `channels`?
    pub fn accepts(&self, rate: u32, channels: u16) -> bool {
        self.channels >= channels && (self.min_rate..=self.max_rate).contains(&rate)
    }
}

/// One playback or capture device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    /// The device name as the host reports it.
    pub name: String,
    /// Is this the host's default device for its direction?
    pub is_default: bool,
    /// Supported stream ranges; empty when the host could not report them.
    pub supported: Vec<SupportedConfig>,
}

impl DeviceInfo {
    /// The aggregate capability line used by `devices` and `doctor`.
    pub fn capability_line(&self) -> String {
        if self.supported.is_empty() {
            return format!("{} (capabilities unavailable)", self.name);
        }
        let mut formats: Vec<&str> = self
            .supported
            .iter()
            .map(|config| config.sample_format.as_str())
            .collect();
        formats.sort_unstable();
        formats.dedup();
        let channels = self
            .supported
            .iter()
            .map(|config| config.channels)
            .max()
            .unwrap_or(0);
        let min_rate = self
            .supported
            .iter()
            .map(|config| config.min_rate)
            .min()
            .unwrap_or(0);
        let max_rate = self
            .supported
            .iter()
            .map(|config| config.max_rate)
            .max()
            .unwrap_or(0);
        format!(
            "{} ({} ch, {}-{} Hz, {})",
            self.name,
            channels,
            min_rate,
            max_rate,
            formats.join("/")
        )
    }

    /// Does the device accept a stereo f32 stream at `rate`?
    pub fn supports_stereo_f32(&self, rate: u32) -> bool {
        self.supported
            .iter()
            .any(|config| config.sample_format == "F32" && config.accepts(rate, 2))
    }
}

/// Every device the host reports.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeviceList {
    /// Playback devices, default marked.
    pub playback: Vec<DeviceInfo>,
    /// Capture devices, default marked.
    pub capture: Vec<DeviceInfo>,
    /// The default playback device name, when the host has one.
    pub default_output: Option<String>,
}

impl DeviceList {
    /// True when the host reported no playback and no capture device.
    pub fn is_empty(&self) -> bool {
        self.playback.is_empty() && self.capture.is_empty()
    }
}

/// The aggregate capability of one output device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputSupport {
    /// The device name.
    pub name: String,
    /// The highest channel count across the reported ranges.
    pub channels: u16,
    /// The lowest sample rate across the reported ranges.
    pub min_rate: u32,
    /// The highest sample rate across the reported ranges.
    pub max_rate: u32,
    /// Sample format names, sorted and unique.
    pub sample_formats: Vec<String>,
}

impl OutputSupport {
    /// Does this device accept stereo f32 at `rate`?
    pub fn supports_stereo_f32(&self, rate: u32) -> bool {
        self.channels >= 2
            && (self.min_rate..=self.max_rate).contains(&rate)
            && self.sample_formats.iter().any(|format| format == "F32")
    }
}

fn configs(device: &cpal::Device, output: bool) -> Vec<SupportedConfig> {
    let ranges = if output {
        device.supported_output_configs().map(|ranges| {
            ranges
                .map(|range| SupportedConfig {
                    channels: range.channels(),
                    min_rate: range.min_sample_rate(),
                    max_rate: range.max_sample_rate(),
                    sample_format: format!("{:?}", range.sample_format()),
                })
                .collect()
        })
    } else {
        device.supported_input_configs().map(|ranges| {
            ranges
                .map(|range| SupportedConfig {
                    channels: range.channels(),
                    min_rate: range.min_sample_rate(),
                    max_rate: range.max_sample_rate(),
                    sample_format: format!("{:?}", range.sample_format()),
                })
                .collect()
        })
    };
    ranges.unwrap_or_default()
}

fn collect(
    devices: impl Iterator<Item = cpal::Device>,
    default: Option<String>,
    output: bool,
) -> Vec<DeviceInfo> {
    let mut result = Vec::new();
    for device in devices {
        let Ok(description) = device.description() else {
            continue;
        };
        let name = description.name().to_owned();
        let is_default = default.as_deref() == Some(name.as_str());
        result.push(DeviceInfo {
            name,
            is_default,
            supported: configs(&device, output),
        });
    }
    merge(result)
}

/// ALSA exposes the same device under several plugin names; report it once.
fn merge(devices: Vec<DeviceInfo>) -> Vec<DeviceInfo> {
    let mut merged: Vec<DeviceInfo> = Vec::new();
    for device in devices {
        if let Some(existing) = merged
            .iter_mut()
            .find(|existing| existing.name == device.name)
        {
            existing.is_default |= device.is_default;
            for range in device.supported {
                if !existing.supported.contains(&range) {
                    existing.supported.push(range);
                }
            }
        } else {
            merged.push(device);
        }
    }
    merged
}

/// Enumerate the host's playback and capture devices. No sound card yields an empty list.
pub fn list() -> DeviceList {
    let host = cpal::default_host();
    let default_output = host
        .default_output_device()
        .and_then(|device| device.description().ok().map(|d| d.name().to_owned()));
    let playback = host
        .output_devices()
        .map(|devices| collect(devices, default_output.clone(), true))
        .unwrap_or_default();
    let default_capture = host
        .default_input_device()
        .and_then(|device| device.description().ok().map(|d| d.name().to_owned()));
    let capture = host
        .input_devices()
        .map(|devices| collect(devices, default_capture, false))
        .unwrap_or_default();
    DeviceList {
        playback,
        capture,
        default_output,
    }
}

/// The capability of the default playback device, or `None` when there is none.
pub fn default_output_support() -> Option<OutputSupport> {
    let host = cpal::default_host();
    let device = host.default_output_device()?;
    support(&device)
}

/// The capability of the named playback device; an empty name means the default.
pub fn output_support(name: &str) -> Option<OutputSupport> {
    if name.is_empty() {
        return default_output_support();
    }
    let host = cpal::default_host();
    let devices = host.output_devices().ok()?;
    for device in devices {
        if device
            .description()
            .ok()
            .map(|d| d.name().to_owned())
            .as_deref()
            == Some(name)
        {
            return support(&device);
        }
    }
    None
}

fn support(device: &cpal::Device) -> Option<OutputSupport> {
    let name = device.description().ok()?.name().to_owned();
    let supported = configs(device, true);
    Some(OutputSupport {
        name,
        channels: supported
            .iter()
            .map(|config| config.channels)
            .max()
            .unwrap_or(0),
        min_rate: supported
            .iter()
            .map(|config| config.min_rate)
            .min()
            .unwrap_or(0),
        max_rate: supported
            .iter()
            .map(|config| config.max_rate)
            .max()
            .unwrap_or(0),
        sample_formats: {
            let mut formats: Vec<String> = supported
                .into_iter()
                .map(|config| config.sample_format)
                .collect();
            formats.sort_unstable();
            formats.dedup();
            formats
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(name: &str, format: &str, channels: u16, min: u32, max: u32) -> DeviceInfo {
        DeviceInfo {
            name: name.to_owned(),
            is_default: false,
            supported: vec![SupportedConfig {
                channels,
                min_rate: min,
                max_rate: max,
                sample_format: format.to_owned(),
            }],
        }
    }

    #[test]
    fn a_supported_range_matches_rate_and_channels() {
        let range = SupportedConfig {
            channels: 2,
            min_rate: 44_100,
            max_rate: 48_000,
            sample_format: "F32".to_owned(),
        };
        assert!(range.accepts(44_100, 2));
        assert!(range.accepts(48_000, 1));
        assert!(!range.accepts(96_000, 2));
        assert!(!range.accepts(48_000, 4));
    }

    #[test]
    fn the_capability_line_is_stable() {
        let info = device("Speakers", "F32", 2, 44_100, 48_000);
        assert_eq!(
            info.capability_line(),
            "Speakers (2 ch, 44100-48000 Hz, F32)"
        );
        assert!(info.supports_stereo_f32(48_000));
        assert!(!info.supports_stereo_f32(96_000));
    }

    #[test]
    fn a_device_without_capabilities_still_prints() {
        let info = DeviceInfo {
            name: "Unknown".to_owned(),
            is_default: true,
            supported: Vec::new(),
        };
        assert_eq!(info.capability_line(), "Unknown (capabilities unavailable)");
        assert!(!info.supports_stereo_f32(48_000));
    }

    #[test]
    fn duplicate_names_merge_their_capabilities() {
        let mut first = device("Speakers", "F32", 2, 44_100, 48_000);
        first.is_default = true;
        let second = device("Speakers", "I16", 2, 48_000, 96_000);
        let merged = merge(vec![first, second]);
        assert_eq!(merged.len(), 1);
        assert!(merged[0].is_default);
        assert_eq!(merged[0].supported.len(), 2);
        assert!(merged[0].supports_stereo_f32(44_100));
        assert!(!merged[0].supports_stereo_f32(96_000), "I16 is not F32");
    }

    #[test]
    fn an_empty_list_is_a_normal_state() {
        let list = DeviceList::default();
        assert!(list.is_empty());
    }

    #[test]
    fn output_support_checks_stereo_f32() {
        let support = OutputSupport {
            name: "Speakers".to_owned(),
            channels: 2,
            min_rate: 44_100,
            max_rate: 48_000,
            sample_formats: vec!["F32".to_owned(), "I16".to_owned()],
        };
        assert!(support.supports_stereo_f32(44_100));
        assert!(!support.supports_stereo_f32(96_000));
    }
}
