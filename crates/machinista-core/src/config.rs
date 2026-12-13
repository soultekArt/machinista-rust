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

/// The `[midi]` table (ticket 0135).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MidiConfig {
    /// Preferred input port name; the first port is used when absent.
    pub input: Option<String>,
    /// Preferred output port name; the first port is used when absent.
    pub output: Option<String>,
}

/// The whole `config.toml`. A missing file is the defaults.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// The `[log]` table.
    pub log: LogConfig,
    /// The `[controller]` table.
    pub controller: ControllerConfig,
    /// The `[midi]` table.
    pub midi: MidiConfig,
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
        Ok(())
    }
}
