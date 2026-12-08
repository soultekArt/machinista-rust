//! MK3 display: RGB565 conversion and the full-frame `0x84` packet.
//!
//! Ported from `src/mk3_pixels.cpp` (RGB565 and the run encoder) and
//! `src/mk3_frame_encoder.cpp` / `app/mk3_protocol.py:40`. Full frames only: rectangle framing
//! stays disabled until it is verified on hardware.

/// Screen width (`app/mk3_protocol.py:8`).
pub const WIDTH: u16 = 480;
/// Screen height.
pub const HEIGHT: u16 = 272;
/// Bytes per full RGB565 framebuffer.
pub const PIXEL_BYTES: usize = WIDTH as usize * HEIGHT as usize * 2;
/// Header: report, 0, display, 0x60, then origin 0,0 and size 480x272 (`mk3_frame_encoder.cpp:30`).
pub const HEADER: [u8; 16] = [0x84, 0, 0, 0x60, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0xe0, 1, 0x10];
/// Trailer `03 00 00 00 40 00 00 00`.
pub const TRAILER: [u8; 8] = [3, 0, 0, 0, 0x40, 0, 0, 0];
/// The literal-stream length is `width * height / 2` (`app/mk3_protocol.py:44`).
pub const LITERAL_LENGTH: u32 = (WIDTH as u32 * HEIGHT as u32) / 2;

/// Why a frame could not be encoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mk3FrameError {
    InvalidPixels(usize),
    InvalidDisplay(u8),
}

impl std::fmt::Display for Mk3FrameError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Mk3FrameError::InvalidPixels(length) => {
                write!(
                    formatter,
                    "expected {PIXEL_BYTES} RGB565 bytes, got {length}"
                )
            }
            Mk3FrameError::InvalidDisplay(display) => {
                write!(formatter, "MK3 display {display} is not 0 or 1")
            }
        }
    }
}

impl std::error::Error for Mk3FrameError {}

/// Convert RGB bytes to RGB565, two bytes per pixel, most significant byte first.
///
/// `hi = (r & 0xf8) | (g >> 5)`, `lo = ((g & 0x1c) << 3) | (b >> 3)`
/// (`app/mk3_graphics.py:56`, `src/mk3_pixels.cpp:5`).
pub fn rgb565(rgb: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgb.len() / 3 * 2);
    for pixel in rgb.as_chunks::<3>().0 {
        let value = (u16::from(pixel[0] & 0xf8) << 8)
            | (u16::from(pixel[1] & 0xfc) << 3)
            | u16::from(pixel[2] >> 3);
        out.push((value >> 8) as u8);
        out.push(value as u8);
    }
    out
}

fn command(out: &mut Vec<u8>, op: u8, count: usize) {
    out.push(op);
    out.extend_from_slice(&(count as u32).to_be_bytes()[1..]);
}

/// The run encoder over four-byte pairs (`src/mk3_pixels.cpp:17`).
///
/// Returns `None` when the encoding would not be smaller than a literal stream, which is the
/// oracle's fallback (`app/mk3_frame_encoder.py:30`).
pub fn encode_runs(pixels: &[u8]) -> Option<Vec<u8>> {
    if !pixels.len().is_multiple_of(4) {
        return None;
    }
    let pairs = pixels.len() / 4;
    let mut out = Vec::with_capacity(pixels.len());
    let mut literal_from = 0usize;
    let mut position = 0usize;
    while position < pairs {
        let mut end = position + 1;
        while end < pairs && pixels[position * 4..position * 4 + 4] == pixels[end * 4..end * 4 + 4]
        {
            end += 1;
        }
        if end - position >= 4 {
            if position > literal_from {
                let count = position - literal_from;
                command(&mut out, 0, count);
                out.extend_from_slice(&pixels[literal_from * 4..position * 4]);
            }
            command(&mut out, 1, end - position);
            out.extend_from_slice(&pixels[position * 4..position * 4 + 4]);
            position = end;
            literal_from = position;
        } else {
            position = end;
        }
    }
    if pairs > literal_from {
        let count = pairs - literal_from;
        command(&mut out, 0, count);
        out.extend_from_slice(&pixels[literal_from * 4..]);
    }
    (out.len() < pixels.len() + 4).then_some(out)
}

/// One full-frame `0x84` packet, display 0 or 1 (`src/mk3_frame_encoder.cpp:26-38`).
pub fn frame_packet(pixels: &[u8], display: u8) -> Result<Vec<u8>, Mk3FrameError> {
    if pixels.len() != PIXEL_BYTES {
        return Err(Mk3FrameError::InvalidPixels(pixels.len()));
    }
    if display > 1 {
        return Err(Mk3FrameError::InvalidDisplay(display));
    }
    let mut packet = Vec::with_capacity(PIXEL_BYTES + 28);
    packet.extend_from_slice(&HEADER);
    packet[2] = display;
    match encode_runs(pixels) {
        Some(runs) => packet.extend_from_slice(&runs),
        None => {
            packet.extend_from_slice(&LITERAL_LENGTH.to_be_bytes());
            packet.extend_from_slice(pixels);
        }
    }
    packet.extend_from_slice(&TRAILER);
    Ok(packet)
}

/// The probe test card: eight vertical colour bars and a one-pixel white frame.
///
/// The same image the fixture `mk3/frame-0x84.json` pins.
pub fn test_card_rgb() -> Vec<u8> {
    let bars: [[u8; 3]; 8] = [
        [255, 128, 0],
        [17, 22, 30],
        [255, 48, 79],
        [60, 200, 120],
        [80, 120, 255],
        [250, 220, 60],
        [240, 240, 240],
        [0, 0, 0],
    ];
    let (width, height) = (usize::from(WIDTH), usize::from(HEIGHT));
    let mut image = vec![0u8; width * height * 3];
    for y in 0..height {
        for x in 0..width {
            let mut colour = bars[(x * bars.len()) / width];
            if x == 0 || y == 0 || x == width - 1 || y == height - 1 {
                colour = [255, 255, 255];
            }
            let offset = (y * width + x) * 3;
            image[offset..offset + 3].copy_from_slice(&colour);
        }
    }
    image
}

/// The two full-frame packets for the probe test card (display 0 and 1).
pub fn test_card_frames() -> Result<[Vec<u8>; 2], Mk3FrameError> {
    let pixels = rgb565(&test_card_rgb());
    Ok([frame_packet(&pixels, 0)?, frame_packet(&pixels, 1)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb565_packs_a_known_colour() {
        // #ff8000 -> 0xfc00, the accent role.
        assert_eq!(rgb565(&[0xff, 0x80, 0x00]), vec![0xfc, 0x00]);
        assert_eq!(rgb565(&[0x00, 0x00, 0x00]), vec![0x00, 0x00]);
        assert_eq!(rgb565(&[0xff, 0xff, 0xff]), vec![0xff, 0xff]);
    }

    #[test]
    fn a_solid_frame_compresses_to_three_commands() {
        let pixels = vec![0x11u8; PIXEL_BYTES];
        let runs = encode_runs(&pixels).expect("solid frame compresses");
        assert_eq!(runs[0], 1, "run op");
        assert_eq!(runs[1..4], [0, 0xff, 0x00], "65280 pairs");
        assert_eq!(runs.len(), 8, "one run command and one pair");
        assert_eq!(runs[4..], [0x11, 0x11, 0x11, 0x11]);
    }

    #[test]
    fn a_short_literal_is_not_worth_compressing() {
        let mut pixels = vec![0u8; PIXEL_BYTES];
        for (index, chunk) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            chunk[0] = index as u8;
        }
        // Every pair differs, so the run encoder is larger than the input and is dropped.
        assert!(encode_runs(&pixels).is_none());
    }
}
