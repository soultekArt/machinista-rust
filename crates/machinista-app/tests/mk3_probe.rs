//! The MK3 probe: honest "no MK3 found" behaviour and the golden full-frame packets (ticket 0134).

use std::path::Path;
use std::process::Command;

use machinista_app::probe::{BulkSink, send_mk3_test_frames};
use machinista_controller::mk3::open::{BULK_ENDPOINT, INTERFACE_MK3, discover, display_interface};
use machinista_testkit::{fixture_json, hex};

#[derive(Default)]
struct FakeBulk {
    packets: Vec<Vec<u8>>,
}

impl BulkSink for FakeBulk {
    fn send(&mut self, packet: &[u8]) -> Result<(), String> {
        self.packets.push(packet.to_vec());
        Ok(())
    }
}

#[test]
fn the_test_card_sends_two_golden_full_frame_packets() {
    let fixture = fixture_json("mk3/frame-0x84.json");
    let expected = hex(fixture["packet"].as_str().expect("packet"));
    let mut sink = FakeBulk::default();
    let count = send_mk3_test_frames(&mut sink).expect("frames");
    assert_eq!(count, 2);
    assert_eq!(sink.packets.len(), 2);
    assert_eq!(sink.packets[0], expected, "display 0 matches the fixture");
    assert_eq!(sink.packets[0][0], 0x84);
    assert_eq!(sink.packets[0][2], 0);
    assert_eq!(sink.packets[1][2], 1);
    assert_eq!(&sink.packets[0][8..16], &[0, 0, 0, 0, 1, 0xe0, 1, 0x10]);
    assert_eq!(
        &sink.packets[0][sink.packets[0].len() - 8..],
        &[3, 0, 0, 0, 0x40, 0, 0, 0]
    );
}

#[test]
fn the_display_interface_and_endpoint_are_the_oracle_values() {
    assert_eq!(display_interface(0x1600), Some(INTERFACE_MK3));
    assert_eq!(display_interface(0x1820), Some(6));
    assert_eq!(
        display_interface(0x1140),
        None,
        "the MK2 has no bulk display"
    );
    assert_eq!(BULK_ENDPOINT, 4, "app/mk3_usb.py:21");
}

fn fake_tree(root: &Path, id: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let sysfs = root.join("sysfs/class/hidraw");
    let device = sysfs.join("hidraw2/device");
    std::fs::create_dir_all(&device).expect("sysfs");
    std::fs::write(
        device.join("uevent"),
        format!("DRIVER=hid-generic\nHID_ID={id}\nHID_NAME=Maschine MK3\n"),
    )
    .expect("uevent");
    let dev = root.join("dev");
    std::fs::create_dir_all(&dev).expect("dev");
    std::fs::write(dev.join("hidraw2"), b"").expect("node");
    (sysfs, dev)
}

#[test]
fn discovery_finds_the_mk3_and_the_plus() {
    let root = tempfile::tempdir().expect("temp");
    let (sysfs, dev) = fake_tree(root.path(), "0003:000017CC:00001600");
    match discover(&sysfs, &dev) {
        machinista_controller::mk3::open::Mk3Discovery::Ready(device) => {
            assert_eq!(device.product, 0x1600);
            assert_eq!(device.path, dev.join("hidraw2"));
        }
        other => panic!("expected an MK3, got {other:?}"),
    }
    let root = tempfile::tempdir().expect("temp");
    let (sysfs, dev) = fake_tree(root.path(), "0003:000017CC:00001820");
    match discover(&sysfs, &dev) {
        machinista_controller::mk3::open::Mk3Discovery::Ready(device) => {
            assert_eq!(device.product, 0x1820)
        }
        other => panic!("expected a Plus, got {other:?}"),
    }
    let root = tempfile::tempdir().expect("temp");
    let (sysfs, dev) = fake_tree(root.path(), "0003:000017CC:00001140");
    assert_eq!(
        discover(&sysfs, &dev),
        machinista_controller::mk3::open::Mk3Discovery::NotFound
    );
}

fn command(root: &Path, arguments: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_machinista"))
        .args(arguments)
        .env("HOME", root.join("home"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_CACHE_HOME", root.join("cache"))
        .env("MACHINISTA_SYSFS_HIDRAW", root.join("sysfs/class/hidraw"))
        .env("MACHINISTA_DEV", root.join("dev"))
        .output()
        .expect("run machinista")
}

#[test]
fn without_a_unit_info_exits_two_and_says_no_mk3_found() {
    let root = tempfile::tempdir().expect("temp");
    let output = command(root.path(), &["probe", "mk3", "--info"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("no MK3 found"), "{text}");
    assert!(text.contains("17cc:1600"), "{text}");
    assert!(text.contains("17cc:1820"), "{text}");
}

#[test]
fn info_reports_the_ids_and_the_display_interface() {
    let root = tempfile::tempdir().expect("temp");
    fake_tree(root.path(), "0003:000017CC:00001600");
    let output = command(root.path(), &["probe", "mk3", "--info"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("hidraw2"), "{text}");
    assert!(text.contains("interface 5"), "{text}");
    assert!(text.contains("0x01 (42 bytes)"), "{text}");
    assert!(text.contains("0x84"), "{text}");
}

#[test]
fn frames_without_a_libusb_unit_exits_two_without_looping() {
    let root = tempfile::tempdir().expect("temp");
    fake_tree(root.path(), "0003:000017CC:00001600");
    let output = command(root.path(), &["probe", "mk3", "--frames"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("no MK3 found"), "{text}");
}
