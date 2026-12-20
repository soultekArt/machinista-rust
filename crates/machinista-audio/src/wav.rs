//! WAV loading and offline resampling (ticket 0142).
//!
//! Decoding and resampling happen on the control thread before the stream opens. The renderer
//! only reads a preloaded [`SampleBuffer`]; it never opens a file.

use std::path::{Path, PathBuf};

use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Fft, FixedSync, Indexing, Resampler};
use thiserror::Error;

/// The bundled synthetic pad sample.
pub const BUNDLED_PAD1: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/audio/pad1-440.wav"
));

/// Why a WAV file could not be loaded or resampled.
#[derive(Debug, Error)]
pub enum WavError {
    /// The file could not be read.
    #[error("cannot read {path}: {source}")]
    Io {
        /// The file that failed.
        path: PathBuf,
        /// The OS error.
        #[source]
        source: std::io::Error,
    },
    /// Hound rejected the container.
    #[error("{name} is not a readable WAV: {message}")]
    Format {
        /// The file name or bundled label.
        name: String,
        /// Hound's message.
        message: String,
    },
    /// The sample coding is not supported by the MVP.
    #[error("{name} uses {detail}; the MVP supports 16-bit PCM and 32-bit float WAVs")]
    Unsupported {
        /// The file name or bundled label.
        name: String,
        /// What the file actually carries.
        detail: String,
    },
    /// The file has no frames.
    #[error("{0} has no audio frames")]
    Empty(String),
    /// The offline resampler failed.
    #[error("cannot resample {name}: {message}")]
    Resample {
        /// The file name or bundled label.
        name: String,
        /// Rubato's message.
        message: String,
    },
}

/// One decoded, interleaved sample buffer.
#[derive(Debug, Clone, PartialEq)]
pub struct SampleBuffer {
    sample_rate: u32,
    channels: u16,
    samples: Vec<f32>,
}

impl SampleBuffer {
    /// Build a buffer from interleaved f32 samples.
    pub fn new(
        sample_rate: u32,
        channels: u16,
        samples: Vec<f32>,
    ) -> Result<SampleBuffer, WavError> {
        if channels == 0 {
            return Err(WavError::Empty("the sample".to_owned()));
        }
        if samples.is_empty() || !samples.len().is_multiple_of(usize::from(channels)) {
            return Err(WavError::Empty("the sample".to_owned()));
        }
        Ok(SampleBuffer {
            sample_rate,
            channels,
            samples,
        })
    }

    /// The source sample rate.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// The source channel count.
    pub fn channels(&self) -> u16 {
        self.channels
    }

    /// The number of frames.
    pub fn frames(&self) -> usize {
        self.samples.len() / usize::from(self.channels)
    }

    /// The first channel of one frame, or 0 past the end.
    pub fn sample_at(&self, frame: usize) -> f32 {
        let channels = usize::from(self.channels);
        self.samples.get(frame * channels).copied().unwrap_or(0.0)
    }

    /// Both channels of one frame (mono is duplicated), or silence past the end.
    pub fn frame_at(&self, frame: usize) -> (f32, f32) {
        let channels = usize::from(self.channels);
        let at = frame * channels;
        match channels {
            0 => (0.0, 0.0),
            1 => {
                let value = self.samples.get(at).copied().unwrap_or(0.0);
                (value, value)
            }
            _ => (
                self.samples.get(at).copied().unwrap_or(0.0),
                self.samples.get(at + 1).copied().unwrap_or(0.0),
            ),
        }
    }

    /// The interleaved samples.
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    /// Resample to `rate` with rubato, or clone when the rate already matches.
    pub fn resample_to(&self, rate: u32) -> Result<SampleBuffer, WavError> {
        if rate == self.sample_rate {
            return Ok(self.clone());
        }
        if rate == 0 {
            return Err(WavError::Resample {
                name: "the sample".to_owned(),
                message: "the output rate is zero".to_owned(),
            });
        }
        let channels = usize::from(self.channels);
        let frames = self.frames();
        let ratio = f64::from(rate) / f64::from(self.sample_rate);
        let expected = (frames as f64 * ratio).round().max(1.0) as usize;
        let mut resampler = Fft::<f32>::new(
            self.sample_rate as usize,
            rate as usize,
            1024,
            channels,
            FixedSync::Input,
        )
        .map_err(|error| WavError::Resample {
            name: "the sample".to_owned(),
            message: error.to_string(),
        })?;
        let delay = resampler.output_delay();
        let mut output = vec![0.0f32; (expected + delay + 4_096) * channels];
        let input = InterleavedSlice::new(&self.samples, channels, frames).map_err(|error| {
            WavError::Resample {
                name: "the sample".to_owned(),
                message: error.to_string(),
            }
        })?;
        let output_frames = output.len() / channels;
        let mut output_adapter = InterleavedSlice::new_mut(&mut output, channels, output_frames)
            .map_err(|error| WavError::Resample {
                name: "the sample".to_owned(),
                message: error.to_string(),
            })?;
        let mut indexing = Indexing::new();
        let mut left = frames;
        let mut next = resampler.input_frames_next();
        while left >= next {
            let (consumed, produced) = resampler
                .process_into_buffer(&input, &mut output_adapter, Some(&indexing))
                .map_err(|error| WavError::Resample {
                    name: "the sample".to_owned(),
                    message: error.to_string(),
                })?;
            indexing.input_offset += consumed;
            indexing.output_offset += produced;
            left -= consumed;
            next = resampler.input_frames_next();
        }
        indexing.partial_len = Some(left);
        let _ = resampler
            .process_into_buffer(&input, &mut output_adapter, Some(&indexing))
            .map_err(|error| WavError::Resample {
                name: "the sample".to_owned(),
                message: error.to_string(),
            })?;

        let start = delay * channels;
        let end = start + expected * channels;
        let mut samples = Vec::with_capacity(expected * channels);
        samples.extend_from_slice(&output[start.min(output.len())..end.min(output.len())]);
        samples.resize(expected * channels, 0.0);
        SampleBuffer::new(rate, self.channels, samples)
    }
}

/// The bundled synthetic pad 1 sample.
pub fn bundled_pad1() -> Result<SampleBuffer, WavError> {
    from_bytes(BUNDLED_PAD1, "assets/audio/pad1-440.wav")
}

/// Load a WAV file from disk.
pub fn load(path: &Path) -> Result<SampleBuffer, WavError> {
    let file = std::fs::File::open(path).map_err(|source| WavError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    decode(file, &path.display().to_string())
}

/// Decode a WAV from memory (the bundled asset and tests).
pub fn from_bytes(bytes: &[u8], name: &str) -> Result<SampleBuffer, WavError> {
    decode(std::io::Cursor::new(bytes), name)
}

fn decode<R: std::io::Read>(reader: R, name: &str) -> Result<SampleBuffer, WavError> {
    let mut reader = hound::WavReader::new(reader).map_err(|error| WavError::Format {
        name: name.to_owned(),
        message: error.to_string(),
    })?;
    let spec = reader.spec();
    let channels = spec.channels;
    let rate = spec.sample_rate;
    let samples = match (spec.sample_format, spec.bits_per_sample) {
        (hound::SampleFormat::Int, 8 | 16 | 24 | 32) => {
            let scale = (1u64 << (spec.bits_per_sample - 1)) as f32;
            let mut samples = Vec::with_capacity(reader.len() as usize);
            for sample in reader.samples::<i32>() {
                samples.push(
                    sample.map_err(|error| WavError::Format {
                        name: name.to_owned(),
                        message: error.to_string(),
                    })? as f32
                        / scale,
                );
            }
            samples
        }
        (hound::SampleFormat::Float, 32) => {
            let mut samples = Vec::with_capacity(reader.len() as usize);
            for sample in reader.samples::<f32>() {
                samples.push(sample.map_err(|error| WavError::Format {
                    name: name.to_owned(),
                    message: error.to_string(),
                })?);
            }
            samples
        }
        (format, bits) => {
            return Err(WavError::Unsupported {
                name: name.to_owned(),
                detail: format!("{bits}-bit {format:?}"),
            });
        }
    };
    SampleBuffer::new(rate, channels, samples)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bundled_sample_decodes() {
        let sample = bundled_pad1().expect("bundled WAV");
        assert_eq!(sample.sample_rate(), 48_000);
        assert_eq!(sample.channels(), 1);
        assert_eq!(sample.frames(), 48_000);
        let peak = sample
            .samples()
            .iter()
            .fold(0.0f32, |peak, value| peak.max(value.abs()));
        assert!((peak - 0.5).abs() < 0.01, "peak {peak}");
    }

    #[test]
    fn a_missing_file_names_the_path() {
        let error = load(Path::new("/definitely/not/a/sample.wav")).expect_err("missing");
        assert!(error.to_string().contains("/definitely/not/a/sample.wav"));
    }

    #[test]
    fn the_same_rate_is_a_clone() {
        let sample = bundled_pad1().expect("bundled WAV");
        let same = sample.resample_to(48_000).expect("same rate");
        assert_eq!(same, sample);
    }

    #[test]
    fn resampling_44_1_khz_to_48_khz_keeps_the_length_and_tone() {
        let frames = 44_100usize;
        let mut samples = Vec::with_capacity(frames);
        for frame in 0..frames {
            samples.push((std::f32::consts::TAU * 440.0 * frame as f32 / 44_100.0).sin() * 0.5);
        }
        let source = SampleBuffer::new(44_100, 1, samples).expect("source");
        let output = source.resample_to(48_000).expect("resample");
        assert_eq!(output.sample_rate(), 48_000);
        assert_eq!(output.frames(), 48_000);
        let peak = output
            .samples()
            .iter()
            .fold(0.0f32, |peak, value| peak.max(value.abs()));
        assert!((peak - 0.5).abs() < 0.02, "peak {peak}");
    }

    #[test]
    fn a_sample_needs_frames() {
        assert!(SampleBuffer::new(48_000, 1, Vec::new()).is_err());
        assert!(SampleBuffer::new(48_000, 0, vec![0.0]).is_err());
        assert!(SampleBuffer::new(48_000, 2, vec![0.0]).is_err());
    }
}
