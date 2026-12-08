//! MK3 protocol modules. The protocol is code-complete and golden-tested; no hardware claim.

pub mod display;
pub mod input;
pub mod leds;
pub mod open;
pub mod settings;
pub mod theme;

/// USB vendor id, shared with the MK2.
pub const VENDOR_ID: u16 = 0x17cc;
/// MK3 product ids (`app/mk3_protocol.py:24`).
pub const PRODUCT_IDS: [u16; 2] = [0x1600, 0x1820];
