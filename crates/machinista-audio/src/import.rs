//! Sample import into the library (ticket 0152).
//!
//! WAV files are validated and copied byte-for-byte; MP3, AIFF, FLAC and OGG are decoded on the
//! control thread with `symphonia` and written as 16-bit PCM WAV. No subprocess is used.

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};

use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use machinista_core::{Library, safe_relative};
use serde::Serialize;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use thiserror::Error;

/// Largest input accepted by `import-sample` (1 GiB).
pub const MAX_IMPORT_BYTES: u64 = 1024 * 1024 * 1024;
/// Largest decoded duration accepted (10 minutes at 192 kHz stereo would be far larger; cap
/// frames by bytes above and decoded output by this many frames).
pub const MAX_DECODED_FRAMES: u64 = 192_000 * 600;

/// Result of a successful import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImportResult {
    /// Stored absolute path.
    pub path: PathBuf,
    /// Stored path relative to the library root (`samples/...`).
    pub relative: String,
    /// `wav`, `mp3`, `aiff`, `flac` or `ogg`.
    pub format: String,
    /// Sample rate of the stored WAV.
    pub sample_rate: u32,
    /// Channel count of the stored WAV.
    pub channels: u16,
    /// Frame count of the stored WAV.
    pub frames: u64,
}

/// Why an import failed.
#[derive(Debug, Error)]
pub enum ImportError {
    /// Source could not be read or destination written.
    #[error("cannot read {path}: {source}")]
    Read {
        /// Path.
        path: PathBuf,
        /// OS error.
        #[source]
        source: std::io::Error,
    },
    /// Destination write failed.
    #[error("cannot write {path}: {source}")]
    Write {
        /// Path.
        path: PathBuf,
        /// OS error.
        #[source]
        source: std::io::Error,
    },
    /// The file is larger than the import limit.
    #[error("{path} exceeds the 1 GiB import limit")]
    TooLarge {
        /// Path.
        path: PathBuf,
    },
    /// The extension is not one of the supported formats.
    #[error("{path} is not a supported sample (WAV, MP3, AIFF, FLAC or OGG)")]
    Unsupported {
        /// Path.
        path: PathBuf,
    },
    /// The name is not a safe single library file name.
    #[error("invalid sample name `{0}`")]
    InvalidName(String),
    /// The sample already exists in the library.
    #[error("sample `{0}` already exists in the library")]
    Exists(String),
    /// The WAV container/codec/rate/shape is not supported.
    #[error("invalid WAV {path}: {message}")]
    InvalidWav {
        /// Path.
        path: PathBuf,
        /// Detail.
        message: String,
    },
    /// A non-WAV decoder failed.
    #[error("cannot decode {path}: {message}")]
    Decode {
        /// Path.
        path: PathBuf,
        /// Detail.
        message: String,
    },
    /// The decoded audio is empty, too long or has unsupported channel count.
    #[error("unsupported audio in {path}: {message}")]
    UnsupportedAudio {
        /// Path.
        path: PathBuf,
        /// Detail.
        message: String,
    },
}

/// Validate a WAV file and copy it verbatim into `library/samples/` without overwriting.
pub fn import_sample(
    source: &Path,
    library: &Library,
    name_override: Option<&str>,
) -> Result<ImportResult, ImportError> {
    let metadata = fs::metadata(source).map_err(|source_error| ImportError::Read {
        path: source.to_path_buf(),
        source: source_error,
    })?;
    if !metadata.is_file() {
        return Err(ImportError::Unsupported {
            path: source.to_path_buf(),
        });
    }
    if metadata.len() > MAX_IMPORT_BYTES {
        return Err(ImportError::TooLarge {
            path: source.to_path_buf(),
        });
    }
    let extension = source
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    let format = match extension.as_str() {
        "wav" => "wav",
        "mp3" => "mp3",
        "aiff" | "aif" => "aiff",
        "flac" => "flac",
        "ogg" | "oga" => "ogg",
        _ => {
            return Err(ImportError::Unsupported {
                path: source.to_path_buf(),
            });
        }
    };
    let source_name = match name_override {
        Some(name) => name.to_owned(),
        None => source
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| ImportError::InvalidName(String::new()))?
            .to_owned(),
    };
    let safe_name = validate_name(&source_name)?;
    let destination_name = if format == "wav" {
        safe_name.clone()
    } else {
        let stem = Path::new(&safe_name)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("sample");
        format!("{stem}.wav")
    };
    let samples_dir = library.samples_dir();
    fs::create_dir_all(&samples_dir).map_err(|source| ImportError::Write {
        path: samples_dir.clone(),
        source,
    })?;
    let destination = samples_dir.join(&destination_name);
    if destination.exists() {
        return Err(ImportError::Exists(destination_name));
    }
    if format == "wav" {
        validate_wav(source)?;
        let temporary = temporary_path(&samples_dir, &destination_name);
        if let Err(error) = fs::copy(source, &temporary) {
            let _ = fs::remove_file(&temporary);
            return Err(ImportError::Write {
                path: temporary,
                source: error,
            });
        }
        if let Err(error) = publish_no_overwrite(&temporary, &destination) {
            let _ = fs::remove_file(&temporary);
            return Err(match error.kind() {
                std::io::ErrorKind::AlreadyExists => ImportError::Exists(destination_name.clone()),
                _ => ImportError::Write {
                    path: destination.clone(),
                    source: error,
                },
            });
        }
        let (sample_rate, channels, frames) = wav_metrics(&destination)?;
        return Ok(result(
            library,
            &destination,
            format,
            sample_rate,
            channels,
            frames,
        ));
    }

    let decoded = decode_with_symphonia(source)?;
    let temporary = temporary_path(&samples_dir, &destination_name);
    if let Err(error) = write_pcm_wav(&temporary, &decoded) {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    if let Err(error) = publish_no_overwrite(&temporary, &destination) {
        let _ = fs::remove_file(&temporary);
        return Err(match error.kind() {
            std::io::ErrorKind::AlreadyExists => ImportError::Exists(destination_name.clone()),
            _ => ImportError::Write {
                path: destination.clone(),
                source: error,
            },
        });
    }
    let frames = (decoded.samples.len() / usize::from(decoded.channels)) as u64;
    Ok(result(
        library,
        &destination,
        format,
        decoded.sample_rate,
        decoded.channels,
        frames,
    ))
}

fn result(
    library: &Library,
    path: &Path,
    format: &str,
    sample_rate: u32,
    channels: u16,
    frames: u64,
) -> ImportResult {
    let relative = path
        .strip_prefix(library.root())
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    ImportResult {
        path: path.to_path_buf(),
        relative,
        format: format.to_owned(),
        sample_rate,
        channels,
        frames,
    }
}

fn validate_name(name: &str) -> Result<String, ImportError> {
    let parts = safe_relative(name).map_err(|_| ImportError::InvalidName(name.to_owned()))?;
    if parts.len() != 1 {
        return Err(ImportError::InvalidName(name.to_owned()));
    }
    Ok(parts[0].clone())
}

fn temporary_path(directory: &Path, destination_name: &str) -> PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    directory.join(format!(
        ".import-{}-{nonce}-{destination_name}",
        std::process::id()
    ))
}

fn publish_no_overwrite(temporary: &Path, destination: &Path) -> Result<(), std::io::Error> {
    match fs::hard_link(temporary, destination) {
        Ok(()) => {
            let _ = fs::remove_file(temporary);
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Err(error),
        Err(_) => {
            // Filesystems without hard links: reserve the destination exclusively and copy.
            let mut output = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(destination)?;
            let mut input = File::open(temporary)?;
            std::io::copy(&mut input, &mut output)?;
            output.sync_all()?;
            let _ = fs::remove_file(temporary);
            Ok(())
        }
    }
}

fn validate_wav(path: &Path) -> Result<(), ImportError> {
    let reader = WavReader::open(path).map_err(|error| ImportError::InvalidWav {
        path: path.to_path_buf(),
        message: error.to_string(),
    })?;
    validate_wav_spec(&reader.spec(), reader.len(), path)
}

fn validate_wav_spec(spec: &WavSpec, len: u32, path: &Path) -> Result<(), ImportError> {
    let format_ok = matches!(
        (spec.sample_format, spec.bits_per_sample),
        (SampleFormat::Int, 8 | 16 | 24 | 32) | (SampleFormat::Float, 32)
    );
    if !format_ok {
        return Err(ImportError::InvalidWav {
            path: path.to_path_buf(),
            message: format!(
                "unsupported {}-bit {:?} encoding",
                spec.bits_per_sample, spec.sample_format
            ),
        });
    }
    if !matches!(spec.channels, 1 | 2) {
        return Err(ImportError::UnsupportedAudio {
            path: path.to_path_buf(),
            message: format!(
                "only mono or stereo WAV is supported, got {} channels",
                spec.channels
            ),
        });
    }
    if !(8_000..=192_000).contains(&spec.sample_rate) {
        return Err(ImportError::UnsupportedAudio {
            path: path.to_path_buf(),
            message: format!("unsupported sample rate {} Hz", spec.sample_rate),
        });
    }
    if len == 0 {
        return Err(ImportError::InvalidWav {
            path: path.to_path_buf(),
            message: "the WAV has no audio frames".to_owned(),
        });
    }
    Ok(())
}

fn wav_metrics(path: &Path) -> Result<(u32, u16, u64), ImportError> {
    let reader = WavReader::open(path).map_err(|error| ImportError::InvalidWav {
        path: path.to_path_buf(),
        message: error.to_string(),
    })?;
    Ok((
        reader.spec().sample_rate,
        reader.spec().channels,
        u64::from(reader.len()),
    ))
}

struct Decoded {
    sample_rate: u32,
    channels: u16,
    samples: Vec<f32>,
}

fn decode_with_symphonia(path: &Path) -> Result<Decoded, ImportError> {
    let file = File::open(path).map_err(|source| ImportError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(extension) = path.extension().and_then(|extension| extension.to_str()) {
        hint.with_extension(extension);
    }
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            stream,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|error| ImportError::Decode {
            path: path.to_path_buf(),
            message: error.to_string(),
        })?;
    let mut format = probed.format;
    let track = format
        .default_track()
        .ok_or_else(|| ImportError::Decode {
            path: path.to_path_buf(),
            message: "no audio track".to_owned(),
        })?
        .clone();
    let track_id = track.id;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|error| ImportError::Decode {
            path: path.to_path_buf(),
            message: error.to_string(),
        })?;
    let mut sample_rate = track.codec_params.sample_rate.unwrap_or(0);
    let mut channels = track
        .codec_params
        .channels
        .map(|channels| channels.count() as u16)
        .unwrap_or(0);
    let mut samples = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(SymphoniaError::IoError(error))
                if error.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(SymphoniaError::ResetRequired) => {
                return Err(ImportError::Decode {
                    path: path.to_path_buf(),
                    message: "the stream changed format mid-file".to_owned(),
                });
            }
            Err(error) => {
                return Err(ImportError::Decode {
                    path: path.to_path_buf(),
                    message: error.to_string(),
                });
            }
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(SymphoniaError::IoError(_)) => break,
            Err(error) => {
                return Err(ImportError::Decode {
                    path: path.to_path_buf(),
                    message: error.to_string(),
                });
            }
        };
        let spec = *decoded.spec();
        sample_rate = spec.rate;
        channels = spec.channels.count() as u16;
        if !matches!(channels, 1 | 2) {
            return Err(ImportError::UnsupportedAudio {
                path: path.to_path_buf(),
                message: format!("only mono or stereo audio is supported, got {channels} channels"),
            });
        }
        if !(8_000..=192_000).contains(&sample_rate) {
            return Err(ImportError::UnsupportedAudio {
                path: path.to_path_buf(),
                message: format!("unsupported sample rate {sample_rate} Hz"),
            });
        }
        let mut buffer: SampleBuffer<f32> = SampleBuffer::new(decoded.capacity() as u64, spec);
        buffer.copy_interleaved_ref(decoded);
        let frames = buffer.samples().len() / usize::from(channels);
        if (samples.len() / usize::from(channels) + frames) as u64 > MAX_DECODED_FRAMES {
            return Err(ImportError::UnsupportedAudio {
                path: path.to_path_buf(),
                message: "decoded audio is too long".to_owned(),
            });
        }
        samples.extend_from_slice(buffer.samples());
    }
    if samples.is_empty() {
        return Err(ImportError::Decode {
            path: path.to_path_buf(),
            message: "no audio frames decoded".to_owned(),
        });
    }
    Ok(Decoded {
        sample_rate,
        channels,
        samples,
    })
}

fn write_pcm_wav(path: &Path, decoded: &Decoded) -> Result<(), ImportError> {
    let spec = WavSpec {
        channels: decoded.channels,
        sample_rate: decoded.sample_rate,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };
    let mut writer = WavWriter::create(path, spec).map_err(|error| ImportError::Write {
        path: path.to_path_buf(),
        source: std::io::Error::other(error.to_string()),
    })?;
    for sample in &decoded.samples {
        let value = (sample.clamp(-1.0, 1.0) * 32_767.0).round() as i16;
        writer
            .write_sample(value)
            .map_err(|error| ImportError::Write {
                path: path.to_path_buf(),
                source: std::io::Error::other(error.to_string()),
            })?;
    }
    writer.finalize().map_err(|error| ImportError::Write {
        path: path.to_path_buf(),
        source: std::io::Error::other(error.to_string()),
    })?;
    Ok(())
}

/// Read a WAV via hound and return its interleaved f32 samples (tests/helpers).
pub fn decode_wav(path: &Path) -> Result<(u32, u16, Vec<f32>), ImportError> {
    let mut reader = WavReader::open(path).map_err(|error| ImportError::InvalidWav {
        path: path.to_path_buf(),
        message: error.to_string(),
    })?;
    let spec = reader.spec();
    validate_wav_spec(&spec, reader.len(), path)?;
    let mut samples = Vec::new();
    match (spec.sample_format, spec.bits_per_sample) {
        (SampleFormat::Int, 16) => {
            for sample in reader.samples::<i16>() {
                samples.push(
                    f32::from(sample.map_err(|error| ImportError::InvalidWav {
                        path: path.to_path_buf(),
                        message: error.to_string(),
                    })?) / 32_768.0,
                );
            }
        }
        (SampleFormat::Float, 32) => {
            for sample in reader.samples::<f32>() {
                samples.push(sample.map_err(|error| ImportError::InvalidWav {
                    path: path.to_path_buf(),
                    message: error.to_string(),
                })?);
            }
        }
        _ => {
            return Err(ImportError::InvalidWav {
                path: path.to_path_buf(),
                message: "decode helper supports 16-bit PCM or 32-bit float".to_owned(),
            });
        }
    }
    Ok((spec.sample_rate, spec.channels, samples))
}
