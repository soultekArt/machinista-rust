//! Configuration, errors, logging and paths the native product owns.
//!
//! Milestone 0 starts with the controller probe; the project model, the audio engine and the
//! project browser land in their own milestones. This crate exists now so the workspace boundary
//! is real and testable (tickets 0124 and 0126).

mod config;
mod exit;
mod logging;
mod paths;
mod project;

pub use config::{
    AudioConfig, Config, ConfigError, ControllerConfig, LogConfig, LogLevel, MidiConfig, Mk2Config,
};
pub use exit::ExitCode;
pub use logging::{LogError, LogHandle, init as init_logging};
pub use paths::{PathError, Xdg};
pub use project::{ProjectDocument, ProjectError, SCHEMA_VERSION};

/// The product version, shared by the binary and its diagnostics.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The Linux boundary the product may cross. No Python, C++ or web runtime is allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Linux,
}

impl Platform {
    /// The platform this build targets.
    pub const CURRENT: Platform = Platform::Linux;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_is_the_package_version() {
        assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn the_platform_is_linux() {
        assert_eq!(Platform::CURRENT, Platform::Linux);
    }
}
