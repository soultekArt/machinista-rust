//! Finding and opening the MK2 through hidraw.
//!
//! The sysfs class and the `/dev` root are parameters so tests use a fake tree; the binary passes
//! the real paths. A present-but-unreadable node is a permission error, never "not found"
//! (ticket 0132).

use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};

use crate::mk2::settings::{FEATURE_BYTES, FeatureReports};

/// Where the kernel exposes hidraw classes.
pub const SYSFS_CLASS_HIDRAW: &str = "/sys/class/hidraw";
/// Where the device nodes live.
pub const DEV_ROOT: &str = "/dev";
/// The uevent line that identifies a Maschine MK2 (`app/mk2_protocol.py:26`).
pub const UEVENT_ID: &str = "HID_ID=0003:000017CC:00001140";

/// The rule `0137` ships. The error text must quote exactly this line.
pub const UDEV_RULE: &str = "SUBSYSTEM==\"hidraw\", ATTRS{idVendor}==\"17cc\", ATTRS{idProduct}==\"1140\", TAG+=\"uaccess\"";
/// The two commands that install a new rule.
pub const UDEV_RELOAD: &str = "sudo udevadm control --reload-rules\nsudo udevadm trigger";

/// The rule as one line, for the error block.
pub fn udev_rule() -> &'static str {
    UDEV_RULE
}

/// Any hidraw node on the machine, for diagnostics: id line and product name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HidrawNode {
    /// `/sys/class/hidraw/hidrawN`.
    pub path: PathBuf,
    /// The `HID_ID` line, or an empty string when the uevent has none.
    pub id: String,
    /// The `HID_NAME` line, or an empty string.
    pub name: String,
}

/// Every hidraw node with its id, so "no controller" can say what *is* there.
pub fn hidraw_nodes(sysfs: &Path) -> Vec<HidrawNode> {
    let Ok(entries) = fs::read_dir(sysfs) else {
        return Vec::new();
    };
    let mut nodes = Vec::new();
    for entry in entries.flatten() {
        let Ok(text) = fs::read_to_string(entry.path().join("device/uevent")) else {
            continue;
        };
        let line = |prefix: &str| {
            text.lines()
                .find(|line| line.starts_with(prefix))
                .map(|line| line[prefix.len()..].trim().to_owned())
                .unwrap_or_default()
        };
        nodes.push(HidrawNode {
            path: entry.path(),
            id: line("HID_ID="),
            name: line("HID_NAME="),
        });
    }
    nodes.sort_by(|a, b| a.path.cmp(&b.path));
    nodes
}

/// One hidraw node that claims to be the controller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HidrawDevice {
    /// `/dev/hidrawN`.
    pub path: PathBuf,
    /// The uevent text that matched.
    pub uevent: String,
}

/// What enumeration found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Discovery {
    /// The node is present and readable.
    Ready(HidrawDevice),
    /// The node is present but could not be opened for read/write.
    PermissionDenied(HidrawDevice),
    /// A hidraw node exists but its uevent is not a HID id line.
    Malformed { path: PathBuf, detail: String },
    /// Any other open failure.
    Io { path: PathBuf, detail: String },
    /// No MK2 on this machine.
    NotFound,
}

fn uevent_id(text: &str) -> Option<&str> {
    text.lines()
        .find(|line| line.starts_with("HID_ID="))
        .map(str::trim)
}

fn open_flags() -> OpenOptions {
    let mut options = OpenOptions::new();
    options
        .read(true)
        .write(true)
        .custom_flags(libc::O_NONBLOCK);
    options
}

/// Enumerate `sysfs`, resolve against `dev` and probe readability.
pub fn discover(sysfs: &Path, dev: &Path) -> Discovery {
    let entries = match fs::read_dir(sysfs) {
        Ok(entries) => entries,
        Err(_) => return Discovery::NotFound,
    };
    let mut malformed: Option<Discovery> = None;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let uevent_path = entry.path().join("device/uevent");
        let Ok(text) = fs::read_to_string(&uevent_path) else {
            continue;
        };
        match uevent_id(&text) {
            Some(id) if id == UEVENT_ID => {
                let path = dev.join(&name);
                let device = HidrawDevice { path, uevent: text };
                return match open_flags().open(&device.path) {
                    Ok(_) => Discovery::Ready(device),
                    Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                        Discovery::PermissionDenied(device)
                    }
                    Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                    Err(error) => Discovery::Io {
                        path: device.path,
                        detail: error.to_string(),
                    },
                };
            }
            Some(_) => {}
            None => {
                if malformed.is_none() {
                    malformed = Some(Discovery::Malformed {
                        path: entry.path(),
                        detail: "uevent has no HID_ID line".to_owned(),
                    });
                }
            }
        }
    }
    malformed.unwrap_or(Discovery::NotFound)
}

/// An open MK2 hidraw handle: read, write, feature reports and settings.
#[derive(Debug)]
pub struct Mk2Hid {
    file: File,
    path: PathBuf,
}

impl Mk2Hid {
    /// Open read-write and non-blocking; a permission failure carries its path.
    pub fn open(path: &Path) -> Result<Mk2Hid, Discovery> {
        match open_flags().open(path) {
            Ok(file) => Ok(Mk2Hid {
                file,
                path: path.to_path_buf(),
            }),
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                Err(Discovery::PermissionDenied(HidrawDevice {
                    path: path.to_path_buf(),
                    uevent: String::new(),
                }))
            }
            Err(error) => Err(Discovery::Io {
                path: path.to_path_buf(),
                detail: error.to_string(),
            }),
        }
    }

    /// The node this handle owns.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Write one output report.
    pub fn write_report(&mut self, report: &[u8]) -> io::Result<()> {
        use std::io::Write;
        self.file.write_all(report)
    }

    /// Read one input report; `WouldBlock` is a normal idle poll.
    pub fn read_report(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        use std::io::Read;
        self.file.read(buffer)
    }
}

impl FeatureReports for Mk2Hid {
    fn read(&mut self, report: u8) -> Result<[u8; FEATURE_BYTES], String> {
        if report != 0xf8 && report != 0xf9 {
            return Err(format!("invalid MK2 display report {report:#04x}"));
        }
        let mut data = [0u8; FEATURE_BYTES];
        data[0] = report;
        // HIDIOCGFEATURE(11): _IOC(_IOC_READ|_IOC_WRITE, 'H', 0x07, 11).
        let request: libc::c_ulong = (3 << 30)
            | ((FEATURE_BYTES as libc::c_ulong) << 16)
            | ((b'H' as libc::c_ulong) << 8)
            | 7;
        // SAFETY: `data` is 11 bytes and the kernel writes at most 11 bytes through the pointer.
        let count = unsafe { libc::ioctl(self.file.as_raw_fd(), request, data.as_mut_ptr()) };
        if count != FEATURE_BYTES as libc::c_int {
            return Err(format!("short MK2 feature read ({count})"));
        }
        Ok(data)
    }

    fn write(&mut self, data: [u8; FEATURE_BYTES]) -> Result<(), String> {
        if data[0] != 0xf8 && data[0] != 0xf9 {
            return Err(format!("invalid MK2 display report {:#04x}", data[0]));
        }
        let mut data = data;
        // HIDIOCSFEATURE(11): _IOC(_IOC_WRITE, 'H', 0x06, 11).
        let request: libc::c_ulong = (1 << 30)
            | ((FEATURE_BYTES as libc::c_ulong) << 16)
            | ((b'H' as libc::c_ulong) << 8)
            | 6;
        // SAFETY: `data` is 11 bytes and the kernel reads 11 bytes through the pointer.
        let count = unsafe { libc::ioctl(self.file.as_raw_fd(), request, data.as_mut_ptr()) };
        if count != FEATURE_BYTES as libc::c_int {
            return Err(format!("short MK2 feature write ({count})"));
        }
        Ok(())
    }
}
