//! MK2 (`17cc:1140`) protocol modules. Constants cite the oracle; see `fixtures/README.md`.

pub mod display;
pub mod fonts;
pub mod input;
pub mod leds;
pub mod open;
pub mod pads;
pub mod screens;
pub mod settings;

/// The MK2's non-zero USB product id.
pub const PRODUCT_ID: u16 = 0x1140;

/// The MK2's USB vendor id.
pub const VENDOR_ID: u16 = 0x17cc;
