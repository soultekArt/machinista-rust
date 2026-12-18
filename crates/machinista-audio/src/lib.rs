//! The native audio engine: devices, the real-time renderer and the output host.
//!
//! This crate owns `cpal` and the render graph. It depends on [`machinista_core`] for configuration
//! and on no UI crate; the review harness never imports it.

pub mod devices;
pub mod host;
pub mod render;
pub mod wav;

pub use devices::{DeviceInfo, DeviceList, OutputSupport, SupportedConfig, list, output_support};
pub use host::{AudioError, AudioSettings, BufferReport, RunningStream, StreamHost, StreamInfo};
pub use render::{AudioCommand, Renderer, StatsSnapshot, StreamStats};
pub use wav::{SampleBuffer, WavError, bundled_pad1, load as load_wav};
