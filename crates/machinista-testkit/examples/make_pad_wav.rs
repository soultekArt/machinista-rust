//! Generate the bundled synthetic pad sample (ticket 0142).
//!
//! Run from the repository root:
//!
//! ```text
//! cargo run -p machinista-testkit --example make_pad_wav
//! ```
//!
//! The result is a 48 kHz, 16-bit mono, one-second 440 Hz sine at half scale. It is synthetic and
//! carries no personal data.

use std::f32::consts::TAU;
use std::fs;
use std::path::Path;

const RATE: u32 = 48_000;
const SECONDS: f32 = 1.0;
const FREQUENCY: f32 = 440.0;
const AMPLITUDE: f32 = 0.5;

fn main() {
    let frames = (RATE as f32 * SECONDS) as u32;
    let mut data = Vec::with_capacity(frames as usize * 2);
    for frame in 0..frames {
        let sample = (TAU * FREQUENCY * frame as f32 / RATE as f32).sin() * AMPLITUDE;
        let value = (sample * f32::from(i16::MAX)) as i16;
        data.extend_from_slice(&value.to_le_bytes());
    }

    let mut wav = Vec::with_capacity(44 + data.len());
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes()); // byte rate
    wav.extend_from_slice(&2u16.to_le_bytes()); // block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // bits
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(data.len() as u32).to_le_bytes());
    wav.extend_from_slice(&data);

    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "assets/audio/pad1-440.wav".to_owned());
    if let Some(parent) = Path::new(&path).parent() {
        fs::create_dir_all(parent).expect("create the asset directory");
    }
    fs::write(&path, wav).expect("write the sample");
    println!("wrote {path} ({frames} frames, {RATE} Hz, 16-bit mono)");
}
