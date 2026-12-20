//! The live MK2 controller session (tickets 0171-0180).
//!
//! The state and session modules are transport-agnostic: real HID/audio wrappers live in the
//! binary while replay/fake transports drive the same public seams in tests.

pub mod leds;
pub mod persist;
pub mod session;
pub mod state;

pub use session::{AudioSink, ControllerOutput, ControllerSession, LatestSlot, ServiceStats};
pub use state::ControllerState;
