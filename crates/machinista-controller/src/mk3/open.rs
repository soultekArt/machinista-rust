//! MK3 discovery through hidraw and the display bulk transport through libusb.
//!
//! The MK3 input and LEDs are HID reports on the hidraw node; the display frames are bulk writes on
//! endpoint 4 of interface 5 (MK3) or 6 (Maschine+), exactly as `app/mk3_usb.py` does. No audio,
//! MIDI or DFU interface is claimed. There is no MK3 unit in this run: the protocol is golden-tested
//! and the transport is code-complete, never claimed on hardware.

use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};

/// `app/mk3_usb.py:4`: MK3 display interface.
pub const INTERFACE_MK3: i32 = 5;
/// `app/mk3_usb.py:4`: Maschine+ display interface.
pub const INTERFACE_PLUS: i32 = 6;
/// `app/mk3_usb.py:21`: the bulk endpoint the display packets go to.
pub const BULK_ENDPOINT: u8 = 4;
/// The MK3 uevent id.
pub const UEVENT_MK3: &str = "HID_ID=0003:000017CC:00001600";
/// The Maschine+ uevent id.
pub const UEVENT_PLUS: &str = "HID_ID=0003:000017CC:00001820";

/// The display interface for a product id, if it is one this run supports.
pub fn display_interface(product: u16) -> Option<i32> {
    match product {
        0x1600 => Some(INTERFACE_MK3),
        0x1820 => Some(INTERFACE_PLUS),
        _ => None,
    }
}

/// An MK3 or Maschine+ found on hidraw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mk3Device {
    pub path: PathBuf,
    pub product: u16,
    pub uevent: String,
}

/// What enumeration found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mk3Discovery {
    Ready(Mk3Device),
    NotFound,
}

fn product_for(id: &str) -> Option<u16> {
    match id.trim() {
        UEVENT_MK3 => Some(0x1600),
        UEVENT_PLUS => Some(0x1820),
        _ => None,
    }
}

/// Enumerate `sysfs` for the two MK3 product ids.
pub fn discover(sysfs: &Path, dev: &Path) -> Mk3Discovery {
    let Ok(entries) = fs::read_dir(sysfs) else {
        return Mk3Discovery::NotFound;
    };
    for entry in entries.flatten() {
        let Ok(text) = fs::read_to_string(entry.path().join("device/uevent")) else {
            continue;
        };
        let id = text
            .lines()
            .find(|line| line.starts_with("HID_ID="))
            .map(str::trim);
        if let Some(product) = id.and_then(product_for) {
            return Mk3Discovery::Ready(Mk3Device {
                path: dev.join(entry.file_name()),
                product,
                uevent: text,
            });
        }
    }
    Mk3Discovery::NotFound
}

/// Why the display transport could not be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsbError {
    /// No MK3 or Maschine+ answered on libusb.
    NoDevice,
    /// libusb refused: claim, transfer or a short write.
    Interface(String),
}

impl std::fmt::Display for UsbError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UsbError::NoDevice => formatter.write_str("no MK3 display USB available"),
            UsbError::Interface(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for UsbError {}

#[link(name = "usb-1.0")]
unsafe extern "C" {
    fn libusb_init(context: *mut *mut c_void) -> i32;
    fn libusb_exit(context: *mut c_void);
    fn libusb_open_device_with_vid_pid(
        context: *mut c_void,
        vendor: u16,
        product: u16,
    ) -> *mut c_void;
    fn libusb_close(handle: *mut c_void);
    fn libusb_claim_interface(handle: *mut c_void, interface: i32) -> i32;
    fn libusb_release_interface(handle: *mut c_void, interface: i32) -> i32;
    fn libusb_bulk_transfer(
        handle: *mut c_void,
        endpoint: u8,
        data: *mut u8,
        length: i32,
        transferred: *mut i32,
        timeout: u32,
    ) -> i32;
    fn libusb_error_name(code: i32) -> *const std::ffi::c_char;
}

fn error_name(code: i32) -> String {
    // SAFETY: libusb_error_name returns a static NUL-terminated string for a known code.
    let pointer = unsafe { libusb_error_name(code) };
    if pointer.is_null() {
        return format!("libusb error {code}");
    }
    // SAFETY: the pointer is a valid NUL-terminated C string owned by libusb.
    unsafe { std::ffi::CStr::from_ptr(pointer) }
        .to_string_lossy()
        .into_owned()
}

/// The libusb display transport. One instance owns one claimed interface.
#[derive(Debug)]
pub struct Mk3Display {
    context: *mut c_void,
    handle: *mut c_void,
    interface: i32,
    product: u16,
}

impl Mk3Display {
    /// Open the first MK3/Maschine+ and claim only its display interface.
    pub fn open(product: u16) -> Result<Mk3Display, UsbError> {
        let interface = display_interface(product).ok_or(UsbError::NoDevice)?;
        let mut context = std::ptr::null_mut();
        // SAFETY: `context` is a valid out pointer; init/exit are paired in `Drop`.
        if unsafe { libusb_init(&mut context) } < 0 {
            return Err(UsbError::Interface("libusb_init failed".to_owned()));
        }
        // SAFETY: `context` came from libusb_init and stays alive for this call.
        let handle = unsafe { libusb_open_device_with_vid_pid(context, 0x17cc, product) };
        if handle.is_null() {
            // SAFETY: the context is valid and no handle was returned.
            unsafe { libusb_exit(context) };
            return Err(UsbError::NoDevice);
        }
        // SAFETY: the handle is valid; claiming only the display interface matches the oracle.
        let status = unsafe { libusb_claim_interface(handle, interface) };
        if status < 0 {
            // SAFETY: the handle is valid and not claimed.
            unsafe {
                libusb_close(handle);
                libusb_exit(context);
            }
            return Err(UsbError::Interface(error_name(status)));
        }
        Ok(Mk3Display {
            context,
            handle,
            interface,
            product,
        })
    }

    /// The product this transport opened.
    pub fn product(&self) -> u16 {
        self.product
    }

    /// The claimed interface.
    pub fn interface(&self) -> i32 {
        self.interface
    }

    /// Write one full-frame packet on the display endpoint.
    pub fn send(&mut self, packet: &[u8]) -> Result<(), UsbError> {
        let mut transferred = 0i32;
        // SAFETY: the buffer is valid for `packet.len()` bytes; libusb writes at most that many.
        let status = unsafe {
            libusb_bulk_transfer(
                self.handle,
                BULK_ENDPOINT,
                packet.as_ptr() as *mut u8,
                packet.len() as i32,
                &mut transferred,
                300,
            )
        };
        if status < 0 {
            return Err(UsbError::Interface(error_name(status)));
        }
        if transferred != packet.len() as i32 {
            return Err(UsbError::Interface("short MK3 display write".to_owned()));
        }
        Ok(())
    }
}

impl Drop for Mk3Display {
    fn drop(&mut self) {
        // SAFETY: these handles came from libusb and are released exactly once.
        unsafe {
            if !self.handle.is_null() {
                libusb_release_interface(self.handle, self.interface);
                libusb_close(self.handle);
            }
            if !self.context.is_null() {
                libusb_exit(self.context);
            }
        }
    }
}
