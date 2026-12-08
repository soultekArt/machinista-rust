//! The MK3 `current` palette, RGB (SPEC/DESIGN.md section 2). Roles are semantic; the UI pairs
//! every colour with a text label.

/// Screen background `#11161e`.
pub const CANVAS: (u8, u8, u8) = (0x11, 0x16, 0x1e);
/// Raised blocks, rows, wells `#202b3a`.
pub const PANEL: (u8, u8, u8) = (0x20, 0x2b, 0x3a);
/// Rules, separators, frame `#344151`.
pub const LINE: (u8, u8, u8) = (0x34, 0x41, 0x51);
/// Titles and values `#f1f4f7`.
pub const TEXT: (u8, u8, u8) = (0xf1, 0xf4, 0xf7);
/// Labels, units, secondary text `#a7b2c0`.
pub const MUTED: (u8, u8, u8) = (0xa7, 0xb2, 0xc0);
/// Selection, focus, the active control, warnings `#ff8000`.
pub const ACCENT: (u8, u8, u8) = (0xff, 0x80, 0x00);
/// Playhead, position, rate/scroll `#00dcff`.
pub const POSITION: (u8, u8, u8) = (0x00, 0xdc, 0xff);
/// Envelope, pitch, modulation `#bc63ff`.
pub const ENVELOPE: (u8, u8, u8) = (0xbc, 0x63, 0xff);
/// Cutoff, resonance, filter `#ffda00`.
pub const FILTER: (u8, u8, u8) = (0xff, 0xda, 0x00);
/// Gain, meters, CPU/RAM `#25ee77`.
pub const LEVEL: (u8, u8, u8) = (0x25, 0xee, 0x77);
/// Destructive states, clipping, failures `#ff304f`.
pub const ERROR: (u8, u8, u8) = (0xff, 0x30, 0x4f);

/// Every role with its name, for legends and tests.
pub const ROLES: [(&str, (u8, u8, u8)); 11] = [
    ("Canvas", CANVAS),
    ("Panel", PANEL),
    ("Line", LINE),
    ("Text", TEXT),
    ("Muted", MUTED),
    ("Accent", ACCENT),
    ("Position", POSITION),
    ("Envelope", ENVELOPE),
    ("Filter", FILTER),
    ("Level", LEVEL),
    ("Error", ERROR),
];
