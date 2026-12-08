//! MK2 display packing, the probe test card and the 0xe0/0xe1 report encoder.
//!
//! Ported from `app/mk2_protocol.py:35` (`display_reports`): 256x64 1-bit pixels, row-major MSB
//! first, 2,048 packed bytes, eight 265-byte reports per display. The test card uses the oracle's
//! `bold7` glyphs (`app/mk2_font.py`) so the pixels match the fixture.

use crate::DisplayFrame;

/// Display width (`captures/maschine-mk2-hardware-map.json` displays.width).
pub const WIDTH: u16 = 256;
/// Display height.
pub const HEIGHT: u16 = 64;
/// Chunks per display (`displays.chunks_per_display`).
pub const CHUNKS: usize = 8;
/// One 265-byte report (`displays.report_length`).
pub const CHUNK_BYTES: usize = 265;
/// Packed framebuffer size: 16,384 pixels / 8.
pub const PACKED_BYTES: usize = 2048;
/// Left display report id (`displays.report_ids`).
pub const LEFT_REPORT: u8 = 0xe0;
/// Right display report id.
pub const RIGHT_REPORT: u8 = 0xe1;

/// Pack a mono frame row-major, most significant bit first (`app/mk2_protocol.py:38`).
pub fn pack(frame: &DisplayFrame) -> [u8; PACKED_BYTES] {
    let mut packed = [0u8; PACKED_BYTES];
    if let DisplayFrame::Mono { pixels, .. } = frame {
        for (index, pixel) in pixels.iter().take(PACKED_BYTES * 8).enumerate() {
            if *pixel != 0 {
                packed[index / 8] |= 0x80 >> (index % 8);
            }
        }
    }
    packed
}

/// True when the frame has the one shape the MK2 can show.
fn mono_frame(frame: &DisplayFrame) -> Option<&[u8]> {
    match frame {
        DisplayFrame::Mono {
            width,
            height,
            pixels,
        } if *width == WIDTH
            && *height == HEIGHT
            && pixels.len() == usize::from(WIDTH) * usize::from(HEIGHT) =>
        {
            Some(pixels)
        }
        _ => None,
    }
}

/// Eight reports for one display: header `[id, 0, 0, chunk*8, 0, 32, 0, 8, 0]` + 256 bytes.
pub fn reports(frame: &DisplayFrame, display: u8) -> Option<Vec<Vec<u8>>> {
    mono_frame(frame)?;
    if display > 1 {
        return None;
    }
    let packed = pack(frame);
    let id = if display == 0 {
        LEFT_REPORT
    } else {
        RIGHT_REPORT
    };
    Some(
        (0..CHUNKS)
            .map(|chunk| {
                let mut report = vec![0u8; CHUNK_BYTES];
                report[..9].copy_from_slice(&[id, 0, 0, (chunk * 8) as u8, 0, 32, 0, 8, 0]);
                report[9..].copy_from_slice(&packed[chunk * 256..(chunk + 1) * 256]);
                report
            })
            .collect(),
    )
}

/// Display encoder that skips a frame identical to the last one per screen.
#[derive(Debug, Default, Clone)]
pub struct Mk2DisplayEncoder {
    last: [Option<[u8; PACKED_BYTES]>; 2],
}

impl Mk2DisplayEncoder {
    /// A fresh encoder: the first frame of each display is always sent.
    pub fn new() -> Mk2DisplayEncoder {
        Mk2DisplayEncoder::default()
    }

    /// The reports to send, or `None` when the frame is unchanged, malformed or the display is
    /// not 0 or 1.
    pub fn encode(&mut self, frame: &DisplayFrame, display: u8) -> Option<Vec<Vec<u8>>> {
        if display > 1 || mono_frame(frame).is_none() {
            return None;
        }
        let packed = pack(frame);
        let index = usize::from(display);
        if self.last[index] == Some(packed) {
            return None;
        }
        self.last[index] = Some(packed);
        reports(frame, display)
    }
}

/// The test card `machinista probe mk2 --displays` draws (`docs/hardware-test-log.md` step 2).
pub fn test_card() -> DisplayFrame {
    let mut pixels = vec![0u8; usize::from(WIDTH) * usize::from(HEIGHT)];
    let width = usize::from(WIDTH);
    let height = usize::from(HEIGHT);
    for x in 0..width {
        pixels[x] = 1;
        pixels[(height - 1) * width + x] = 1;
    }
    for y in 0..height {
        pixels[y * width] = 1;
        pixels[y * width + width - 1] = 1;
    }
    let centered = |pixels: &mut Vec<u8>, text: &str, y: usize| {
        let x = (width - text_width(text)) / 2;
        draw_text(pixels, x, y, text);
    };
    centered(&mut pixels, "MACHINISTA RUST", 4);
    centered(&mut pixels, "MK2 OK", 16);
    for y in 28..43 {
        for x in 2..width - 2 {
            if (x / 8 + y / 8) % 2 == 0 {
                pixels[y * width + x] = 1;
            }
        }
        pixels[y * width + width / 2] = 1;
    }
    draw_text(&mut pixels, 8, 50, "LEFT");
    draw_text(&mut pixels, width - 8 - text_width("RIGHT"), 50, "RIGHT");
    DisplayFrame::Mono {
        width: WIDTH,
        height: HEIGHT,
        pixels,
    }
}

/// The seven-row MK2 face, the glyphs the test card uses (`app/mk2_font.py`, `bold7`).
const FONT: &[(char, &[&str; 7])] = &[
    (' ', &["000", "000", "000", "000", "000", "000", "000"]),
    (
        'A',
        &[
            "011110", "110011", "110011", "111111", "110011", "110011", "110011",
        ],
    ),
    (
        'C',
        &[
            "011110", "110011", "110000", "110000", "110000", "110011", "011110",
        ],
    ),
    (
        'M',
        &[
            "1100011", "1110111", "1111111", "1101011", "1100011", "1100011", "1100011",
        ],
    ),
    (
        'E',
        &[
            "11111", "11000", "11000", "11110", "11000", "11000", "11111",
        ],
    ),
    (
        'F',
        &[
            "11111", "11000", "11000", "11110", "11000", "11000", "11000",
        ],
    ),
    (
        'G',
        &[
            "011111", "110000", "110000", "110111", "110011", "110011", "011111",
        ],
    ),
    (
        'H',
        &[
            "110011", "110011", "110011", "111111", "110011", "110011", "110011",
        ],
    ),
    ('I', &["11", "11", "11", "11", "11", "11", "11"]),
    (
        'K',
        &[
            "110011", "110110", "111100", "111000", "111100", "110110", "110011",
        ],
    ),
    (
        'L',
        &[
            "11000", "11000", "11000", "11000", "11000", "11000", "11111",
        ],
    ),
    (
        'N',
        &[
            "110011", "110011", "111011", "111111", "110111", "110011", "110011",
        ],
    ),
    (
        'O',
        &[
            "011110", "110011", "110011", "110011", "110011", "110011", "011110",
        ],
    ),
    (
        'R',
        &[
            "111110", "110011", "110011", "111110", "111100", "110110", "110011",
        ],
    ),
    (
        'S',
        &[
            "011110", "110011", "110000", "011110", "000011", "110011", "011110",
        ],
    ),
    (
        'T',
        &[
            "111111", "001100", "001100", "001100", "001100", "001100", "001100",
        ],
    ),
    (
        'U',
        &[
            "110011", "110011", "110011", "110011", "110011", "110011", "011110",
        ],
    ),
    (
        '2',
        &[
            "011110", "110011", "000011", "000110", "001100", "011000", "111111",
        ],
    ),
];

fn glyph(character: char) -> &'static [&'static str; 7] {
    let upper = character.to_ascii_uppercase();
    FONT.iter()
        .find(|(key, _)| *key == upper)
        .map(|(_, rows)| *rows)
        .unwrap_or(FONT[0].1)
}

fn text_width(text: &str) -> usize {
    text.chars()
        .map(|character| glyph(character)[0].len() + 1)
        .sum::<usize>()
        - 1
}

/// Draw one line with the `bold7` face and one pixel between glyphs.
fn draw_text(pixels: &mut [u8], mut x: usize, y: usize, text: &str) {
    let width = usize::from(WIDTH);
    let height = usize::from(HEIGHT);
    for character in text.chars() {
        let rows = glyph(character);
        for (dy, row) in rows.iter().enumerate() {
            for (dx, bit) in row.bytes().enumerate() {
                if bit == b'1' {
                    let (px, py) = (x + dx, y + dy);
                    if px < width && py < height {
                        pixels[py * width + px] = 1;
                    }
                }
            }
        }
        x += rows[0].len() + 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_is_seven_rows() {
        for (character, rows) in FONT {
            assert_eq!(rows.len(), 7, "glyph {character}");
            let width = rows[0].len();
            assert!(width > 0);
            assert!(
                rows.iter().all(|row| row.len() == width),
                "glyph {character}"
            );
        }
    }
}
