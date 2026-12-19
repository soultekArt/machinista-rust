//! The documented exit codes (SPEC/DESIGN.md section 6).

use crate::ConfigError;
use crate::PathError;
use crate::ProjectError;

/// Every way the binary may end, as documented in the README.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ExitCode {
    /// The command completed.
    Success = 0,
    /// Bad usage, configuration or a missing command argument.
    User = 1,
    /// The controller or MIDI device could not be opened.
    Device = 2,
    /// The audio engine failed.
    Audio = 3,
    /// A bug: an invariant held by the code did not survive.
    Internal = 4,
}

impl ExitCode {
    /// The process exit status for this outcome.
    pub fn code(self) -> i32 {
        self as i32
    }
}

impl From<ExitCode> for u8 {
    fn from(value: ExitCode) -> u8 {
        value as u8
    }
}

impl From<ExitCode> for i32 {
    fn from(value: ExitCode) -> i32 {
        value as i32
    }
}

impl From<&ConfigError> for ExitCode {
    fn from(_: &ConfigError) -> ExitCode {
        ExitCode::User
    }
}

impl From<&PathError> for ExitCode {
    fn from(_: &PathError) -> ExitCode {
        ExitCode::User
    }
}

impl From<&ProjectError> for ExitCode {
    fn from(_: &ProjectError) -> ExitCode {
        ExitCode::User
    }
}
