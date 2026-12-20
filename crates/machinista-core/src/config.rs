//! The TOML configuration: defaults, validation and honest errors.

use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// How loud the log is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Error,
    Warn,
    #[default]
    Info,
    Debug,
    Trace,
}

impl LogLevel {
    /// The lowercase name used in the config file and the CLI.
    pub fn as_str(self) -> &'static str {
        match self {
            LogLevel::Error => "error",
            LogLevel::Warn => "warn",
            LogLevel::Info => "info",
            LogLevel::Debug => "debug",
            LogLevel::Trace => "trace",
        }
    }

    /// The `tracing` filter for this level.
    pub fn filter(self) -> tracing::level_filters::LevelFilter {
        match self {
            LogLevel::Error => tracing::level_filters::LevelFilter::ERROR,
            LogLevel::Warn => tracing::level_filters::LevelFilter::WARN,
            LogLevel::Info => tracing::level_filters::LevelFilter::INFO,
            LogLevel::Debug => tracing::level_filters::LevelFilter::DEBUG,
            LogLevel::Trace => tracing::level_filters::LevelFilter::TRACE,
        }
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// The value of `--log-level` was not one of the documented names.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown log level `{0}`; expected error, warn, info, debug or trace")]
pub struct LogLevelError(pub String);

impl FromStr for LogLevel {
    type Err = LogLevelError;

    fn from_str(value: &str) -> Result<LogLevel, LogLevelError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "error" => Ok(LogLevel::Error),
            "warn" => Ok(LogLevel::Warn),
            "info" => Ok(LogLevel::Info),
            "debug" => Ok(LogLevel::Debug),
            "trace" => Ok(LogLevel::Trace),
            other => Err(LogLevelError(other.to_owned())),
        }
    }
}

/// The `[log]` table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LogConfig {
    /// `error`, `warn`, `info`, `debug` or `trace`.
    pub level: LogLevel,
}

/// The `[controller.mk2]` table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Mk2Config {
    /// Display backlight brightness, 0-100.
    pub brightness: u8,
    /// Display contrast, 0-100.
    pub contrast: u8,
}

impl Default for Mk2Config {
    fn default() -> Mk2Config {
        Mk2Config {
            brightness: 80,
            contrast: 60,
        }
    }
}

/// The `[controller]` table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ControllerConfig {
    /// Hotplug retry interval in milliseconds, 250-10000.
    pub retry_ms: u64,
    /// The MK2 display settings.
    pub mk2: Mk2Config,
}

impl Default for ControllerConfig {
    fn default() -> ControllerConfig {
        ControllerConfig {
            retry_ms: 1500,
            mk2: Mk2Config::default(),
        }
    }
}

/// Explicit MIDI clock mode (Milestone 2, ticket 0158).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MidiClockMode {
    /// No clock input or output.
    #[default]
    Off,
    /// Follow incoming 24-PPQ clock and Start/Stop/Continue.
    In,
    /// Send 24-PPQ clock plus Start/Stop while playing.
    Out,
}

impl MidiClockMode {
    /// Lowercase name used in config and diagnostics.
    pub fn as_str(self) -> &'static str {
        match self {
            MidiClockMode::Off => "off",
            MidiClockMode::In => "in",
            MidiClockMode::Out => "out",
        }
    }
}

/// The `[midi]` table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MidiConfig {
    /// Preferred input port name; the first port is used when absent.
    pub input: Option<String>,
    /// Preferred output port name; the first port is used when absent.
    pub output: Option<String>,
    /// MIDI input channel 1-16 used for external keyboard pad play (default 1).
    pub channel: u8,
    /// MIDI clock mode: `off`, `in` or `out` (default off).
    pub clock: MidiClockMode,
}

impl Default for MidiConfig {
    fn default() -> MidiConfig {
        MidiConfig {
            input: None,
            output: None,
            channel: 1,
            clock: MidiClockMode::Off,
        }
    }
}

/// The `[library]` table (plan 0148, ticket 0151).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LibraryConfig {
    /// Library root; empty selects `$XDG_DATA_HOME/machinista`.
    pub root: String,
}

/// The `[audio]` table (ticket 0140).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AudioConfig {
    /// Output device name; empty selects the system default.
    pub device: String,
    /// Output sample rate in Hz. 48000 is the default; 44100 is tested.
    pub sample_rate: u32,
    /// Requested output block in frames; the device may choose a different one.
    pub buffer_frames: u32,
    /// Master gain in dB, from -60 (silent) to 0 (unity).
    pub gain: f32,
}

impl Default for AudioConfig {
    fn default() -> AudioConfig {
        AudioConfig {
            device: String::new(),
            sample_rate: 48_000,
            buffer_frames: 256,
            gain: -6.0,
        }
    }
}

/// The whole `config.toml`. A missing file is the defaults.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// The `[log]` table.
    pub log: LogConfig,
    /// The `[controller]` table.
    pub controller: ControllerConfig,
    /// The `[midi]` table.
    pub midi: MidiConfig,
    /// The `[audio]` table.
    pub audio: AudioConfig,
    /// The `[library]` table.
    pub library: LibraryConfig,
}

/// Why a config file could not be used.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// The file exists but could not be read.
    #[error("cannot read {path}: {source}")]
    Read {
        /// The file that failed.
        path: PathBuf,
        /// The OS error.
        #[source]
        source: std::io::Error,
    },
    /// The file is not valid TOML, or its shape does not match the documented keys.
    #[error("invalid TOML in {path}: {message}")]
    Parse {
        /// The file that failed.
        path: PathBuf,
        /// The parser's message, with line and column.
        message: String,
    },
    /// The file parsed, but a value is outside its documented range.
    #[error("invalid value for {key} in {path}: {message}")]
    Invalid {
        /// The file that failed.
        path: PathBuf,
        /// The dotted key, such as `controller.mk2.brightness`.
        key: String,
        /// What the value should be.
        message: String,
    },
}

impl Config {
    /// Load a file, treating a missing file as the defaults.
    pub fn load(path: &Path) -> Result<Config, ConfigError> {
        match std::fs::read_to_string(path) {
            Ok(text) => Config::from_toml(&text, path),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
            Err(source) => Err(ConfigError::Read {
                path: path.to_path_buf(),
                source,
            }),
        }
    }

    /// Parse TOML text and validate every key.
    pub fn from_toml(text: &str, path: &Path) -> Result<Config, ConfigError> {
        let deserializer = toml::Deserializer::parse(text).map_err(|error| ConfigError::Parse {
            path: path.to_path_buf(),
            message: error.to_string(),
        })?;
        let config: Config = serde_path_to_error::deserialize(deserializer).map_err(|error| {
            let key = error.path().to_string();
            let message = error.inner().to_string();
            if key.is_empty() {
                ConfigError::Parse {
                    path: path.to_path_buf(),
                    message,
                }
            } else {
                ConfigError::Invalid {
                    path: path.to_path_buf(),
                    key,
                    message,
                }
            }
        })?;
        config.validate(path)?;
        Ok(config)
    }

    /// Check the documented ranges.
    pub fn validate(&self, path: &Path) -> Result<(), ConfigError> {
        let invalid = |key: &str, message: &str| ConfigError::Invalid {
            path: path.to_path_buf(),
            key: key.to_owned(),
            message: message.to_owned(),
        };
        if !(250..=10_000).contains(&self.controller.retry_ms) {
            return Err(invalid(
                "controller.retry_ms",
                "must be between 250 and 10000 milliseconds",
            ));
        }
        if self.controller.mk2.brightness > 100 {
            return Err(invalid(
                "controller.mk2.brightness",
                "must be between 0 and 100",
            ));
        }
        if self.controller.mk2.contrast > 100 {
            return Err(invalid(
                "controller.mk2.contrast",
                "must be between 0 and 100",
            ));
        }
        if !(8_000..=192_000).contains(&self.audio.sample_rate) {
            return Err(invalid(
                "audio.sample_rate",
                "must be between 8000 and 192000 Hz",
            ));
        }
        if !(64..=4_096).contains(&self.audio.buffer_frames) {
            return Err(invalid(
                "audio.buffer_frames",
                "must be between 64 and 4096 frames",
            ));
        }
        if !(-60.0..=0.0).contains(&self.audio.gain) {
            return Err(invalid("audio.gain", "must be between -60 and 0 dB"));
        }
        if self.library.root.contains('\0') {
            return Err(invalid("library.root", "must not contain a NUL byte"));
        }
        if !(1..=16).contains(&self.midi.channel) {
            return Err(invalid("midi.channel", "must be between 1 and 16"));
        }
        Ok(())
    }
}
