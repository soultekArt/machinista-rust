//! The cpal output host: pick a device, build the callback and expose its counters.
//!
//! The callback is the only place that touches the real-time graph. It consumes fixed-size
//! commands from an `rtrb` SPSC ring and renders into the host's f32 buffer; it never allocates,
//! locks, logs or performs file/USB I/O.

use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BufferSize, BuildStreamError, SampleFormat, StreamConfig, StreamError, SupportedStreamConfig,
};
use machinista_core::AudioConfig;
use thiserror::Error;

use crate::render::{AudioCommand, Renderer, StreamStats};
use crate::wav::SampleBuffer;

/// The requested stream settings.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioSettings {
    /// Output device name; empty selects the default.
    pub device: String,
    /// Requested sample rate.
    pub sample_rate: u32,
    /// Requested block in frames.
    pub buffer_frames: u32,
    /// Master gain in dB.
    pub gain: f32,
}

impl From<&AudioConfig> for AudioSettings {
    fn from(config: &AudioConfig) -> AudioSettings {
        AudioSettings {
            device: config.device.clone(),
            sample_rate: config.sample_rate,
            buffer_frames: config.buffer_frames,
            gain: config.gain,
        }
    }
}

/// How the host chose the block size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferReport {
    /// The requested fixed block was accepted.
    Fixed(u32),
    /// The device refused the fixed block and chose its own.
    DeviceDefault,
}

/// What the host actually opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamInfo {
    /// The device name.
    pub device: String,
    /// The actual sample rate.
    pub sample_rate: u32,
    /// The actual channel count.
    pub channels: u16,
    /// The requested sample format (`F32`).
    pub sample_format: String,
    /// How the block was chosen.
    pub buffer: BufferReport,
}

/// Why an audio stream could not be opened or fed.
#[derive(Debug, Error)]
pub enum AudioError {
    /// No playback device exists.
    #[error("no audio output device; run `machinista devices`")]
    NoDevice,
    /// A named device is not in the host's list.
    #[error("no audio output device named `{0}`; run `machinista devices`")]
    DeviceNotFound(String),
    /// The device cannot enumerate its configurations.
    #[error("cannot read the configurations of `{device}`: {detail}")]
    Configs {
        /// The device name.
        device: String,
        /// The host's message.
        detail: String,
    },
    /// No f32 stereo range accepts the requested rate.
    #[error("`{device}` does not support {rate} Hz stereo f32; run `machinista doctor`")]
    UnsupportedRate {
        /// The device name.
        device: String,
        /// The requested rate.
        rate: u32,
    },
    /// The host refused the stream.
    #[error("cannot build the output stream on `{device}`: {detail}")]
    Build {
        /// The device name.
        device: String,
        /// The host's message.
        detail: String,
    },
    /// The stream was built but would not start.
    #[error("cannot start the output stream on `{device}`: {detail}")]
    Play {
        /// The device name.
        device: String,
        /// The host's message.
        detail: String,
    },
    /// The control thread filled the command ring.
    #[error("the audio command queue is full; the audio thread is not draining it")]
    QueueFull,
}

/// Opens output streams. A unit-like type so the CLI and tests share one entry point.
pub struct StreamHost;

impl StreamHost {
    /// Pick the configured device and build a stereo f32 stream at the configured rate.
    pub fn start(settings: &AudioSettings) -> Result<RunningStream, AudioError> {
        StreamHost::start_with_sample(settings, None)
    }

    /// As [`StreamHost::start`], with a preloaded sample the renderer may play.
    pub fn start_with_sample(
        settings: &AudioSettings,
        sample: Option<Arc<SampleBuffer>>,
    ) -> Result<RunningStream, AudioError> {
        let host = cpal::default_host();
        let device = if settings.device.is_empty() {
            host.default_output_device().ok_or(AudioError::NoDevice)?
        } else {
            let mut found = None;
            if let Ok(devices) = host.output_devices() {
                for candidate in devices {
                    let Ok(name) = candidate
                        .description()
                        .map(|description| description.name().to_owned())
                    else {
                        continue;
                    };
                    if name == settings.device {
                        found = Some(candidate);
                        break;
                    }
                }
            }
            found.ok_or_else(|| AudioError::DeviceNotFound(settings.device.clone()))?
        };
        let name = device
            .description()
            .map(|description| description.name().to_owned())
            .unwrap_or_else(|_| settings.device.clone());
        let supported = select_config(&device, &name, settings.sample_rate)?;
        let sample_rate = supported.sample_rate();
        let channels = supported.channels();
        let config = StreamConfig {
            channels,
            sample_rate,
            buffer_size: BufferSize::Fixed(settings.buffer_frames),
        };
        let stats = Arc::new(StreamStats::default());
        let (producer, consumer) = rtrb::RingBuffer::<AudioCommand>::new(64);
        let (stream, info, commands) = match build(
            &device,
            &config,
            channels,
            settings.gain,
            sample.clone(),
            stats.clone(),
            consumer,
        ) {
            Ok(stream) => (
                stream,
                StreamInfo {
                    device: name.clone(),
                    sample_rate,
                    channels,
                    sample_format: format!("{:?}", SampleFormat::F32),
                    buffer: BufferReport::Fixed(settings.buffer_frames),
                },
                producer,
            ),
            Err(first) => {
                let fallback = StreamConfig {
                    buffer_size: BufferSize::Default,
                    ..config
                };
                let (producer, consumer) = rtrb::RingBuffer::<AudioCommand>::new(64);
                let stream = build(
                    &device,
                    &fallback,
                    channels,
                    settings.gain,
                    sample,
                    stats.clone(),
                    consumer,
                )
                .map_err(|second| AudioError::Build {
                    device: name.clone(),
                    detail: format!("{first}; device default also failed: {second}"),
                })?;
                (
                    stream,
                    StreamInfo {
                        device: name.clone(),
                        sample_rate,
                        channels,
                        sample_format: format!("{:?}", SampleFormat::F32),
                        buffer: BufferReport::DeviceDefault,
                    },
                    producer,
                )
            }
        };
        stream.play().map_err(|error| AudioError::Play {
            device: name,
            detail: error.to_string(),
        })?;
        Ok(RunningStream {
            _stream: stream,
            commands,
            stats,
            info,
        })
    }
}

fn select_config(
    device: &cpal::Device,
    name: &str,
    rate: u32,
) -> Result<SupportedStreamConfig, AudioError> {
    let ranges = device
        .supported_output_configs()
        .map_err(|error| AudioError::Configs {
            device: name.to_owned(),
            detail: error.to_string(),
        })?;
    for range in ranges {
        if range.sample_format() == SampleFormat::F32
            && range.channels() >= 2
            && (range.min_sample_rate()..=range.max_sample_rate()).contains(&rate)
            && let Some(config) = range.try_with_sample_rate(rate)
        {
            return Ok(config);
        }
    }
    Err(AudioError::UnsupportedRate {
        device: name.to_owned(),
        rate,
    })
}

fn build(
    device: &cpal::Device,
    config: &StreamConfig,
    channels: u16,
    gain: f32,
    sample: Option<Arc<SampleBuffer>>,
    stats: Arc<StreamStats>,
    mut consumer: rtrb::Consumer<AudioCommand>,
) -> Result<cpal::Stream, BuildStreamError> {
    let mut renderer = Renderer::new(config.sample_rate, channels, gain, sample, stats.clone());
    let callback_stats = stats.clone();
    let error_stats = stats;
    device.build_output_stream::<f32, _, _>(
        config,
        move |data: &mut [f32], _info: &cpal::OutputCallbackInfo| {
            while let Ok(command) = consumer.pop() {
                renderer.handle(command);
            }
            renderer.render(data);
            callback_stats.callback(data.len() / usize::from(channels));
        },
        move |error: StreamError| match error {
            StreamError::BufferUnderrun => error_stats.xrun(),
            _ => error_stats.error(),
        },
        None,
    )
}

/// An open, playing stream and the control-thread side of its ring.
pub struct RunningStream {
    _stream: cpal::Stream,
    commands: rtrb::Producer<AudioCommand>,
    stats: Arc<StreamStats>,
    info: StreamInfo,
}

impl RunningStream {
    /// What the host actually opened.
    pub fn info(&self) -> &StreamInfo {
        &self.info
    }

    /// A snapshot of callbacks, frames, xruns, errors and peak.
    pub fn stats(&self) -> Arc<StreamStats> {
        self.stats.clone()
    }

    /// Send one command to the audio thread.
    pub fn send(&mut self, command: AudioCommand) -> Result<(), AudioError> {
        self.commands
            .push(command)
            .map_err(|_| AudioError::QueueFull)
    }

    /// The last peak, for the CLI meter.
    pub fn peak(&self) -> f32 {
        self.stats.snapshot().peak
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_come_from_the_config() {
        let config = AudioConfig {
            device: "Speakers".to_owned(),
            sample_rate: 44_100,
            buffer_frames: 512,
            gain: -12.0,
        };
        let settings = AudioSettings::from(&config);
        assert_eq!(
            settings,
            AudioSettings {
                device: "Speakers".to_owned(),
                sample_rate: 44_100,
                buffer_frames: 512,
                gain: -12.0,
            }
        );
    }

    #[test]
    fn a_missing_device_is_an_audio_error() {
        let error = AudioError::DeviceNotFound("Nope".to_owned());
        assert!(error.to_string().contains("machinista devices"));
    }
}
