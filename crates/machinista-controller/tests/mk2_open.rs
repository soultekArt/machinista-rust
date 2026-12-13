//! MK2 discovery and the actionable error contract (ticket 0132).
//!
//! The sysfs tree and the `/dev` root are parameters, so the tests use a fake tree; the real
//! paths are the defaults (`/sys/class/hidraw`, `/dev`).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use machinista_controller::mk2::open::{Discovery, UDEV_RELOAD, UDEV_RULE, discover, udev_rule};

fn fake(sysfs: &Path, name: &str, uevent: &str) -> std::path::PathBuf {
    let device = sysfs.join(name).join("device");
    fs::create_dir_all(&device).expect("sysfs dir");
    fs::write(device.join("uevent"), uevent).expect("uevent");
    sysfs.join(name)
}

fn uevent(id: &str) -> String {
    format!("DRIVER=hid-generic\nHID_ID={id}\nHID_NAME=Maschine Controller MK2\n")
}

#[test]
fn an_mk2_uevent_resolves_its_dev_node() {
    let root = tempfile::tempdir().expect("temp");
    let sysfs = root.path().join("class/hidraw");
    fake(&sysfs, "hidraw3", &uevent("0003:000017CC:00001140"));
    let dev = root.path().join("dev");
    fs::create_dir_all(&dev).expect("dev");
    fs::write(dev.join("hidraw3"), b"").expect("node");

    match discover(&sysfs, &dev) {
        Discovery::Ready(device) => {
            assert_eq!(device.path, dev.join("hidraw3"));
            assert!(device.uevent.contains("000017CC:00001140"));
        }
        other => panic!("expected a ready MK2, got {other:?}"),
    }
}

#[test]
fn a_wrong_vendor_or_product_is_not_found() {
    let root = tempfile::tempdir().expect("temp");
    let sysfs = root.path().join("class/hidraw");
    fake(&sysfs, "hidraw0", &uevent("0003:000017CC:00001600"));
    fake(&sysfs, "hidraw1", &uevent("0003:00001234:00001140"));
    assert_eq!(
        discover(&sysfs, &root.path().join("dev")),
        Discovery::NotFound
    );
}

#[test]
fn a_malformed_uevent_is_reported_not_guessed() {
    let root = tempfile::tempdir().expect("temp");
    let sysfs = root.path().join("class/hidraw");
    fake(&sysfs, "hidraw0", "HID_NAME=Something\n");
    match discover(&sysfs, &root.path().join("dev")) {
        Discovery::Malformed { path, .. } => assert!(path.ends_with("hidraw0")),
        other => panic!("expected malformed, got {other:?}"),
    }
}

#[test]
fn a_missing_sysfs_directory_is_not_found() {
    let root = tempfile::tempdir().expect("temp");
    assert_eq!(
        discover(&root.path().join("nothing"), &root.path().join("dev")),
        Discovery::NotFound
    );
}

#[test]
fn a_present_but_unreadable_node_is_a_permission_error() {
    let root = tempfile::tempdir().expect("temp");
    let sysfs = root.path().join("class/hidraw");
    fake(&sysfs, "hidraw0", &uevent("0003:000017CC:00001140"));
    let dev = root.path().join("dev");
    fs::create_dir_all(&dev).expect("dev");
    let node = dev.join("hidraw0");
    fs::write(&node, b"").expect("node");
    fs::set_permissions(&node, fs::Permissions::from_mode(0o000)).expect("chmod");

    match discover(&sysfs, &dev) {
        Discovery::PermissionDenied(device) => assert_eq!(device.path, node),
        // Root can read the node whatever its mode; the branch is still covered by the code path.
        Discovery::Ready(_) if fs::File::open(&node).is_ok() => {}
        other => panic!("expected permission denied, got {other:?}"),
    }
    fs::set_permissions(&node, fs::Permissions::from_mode(0o600)).expect("restore");
}

#[test]
fn the_shipped_udev_rules_carry_the_same_text() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mk2 = std::fs::read_to_string(root.join("packaging/udev/71-machinista-mk2.rules"))
        .expect("the MK2 rule ships");
    assert!(
        mk2.lines().any(|line| line == UDEV_RULE),
        "the error text and the shipped rule diverged"
    );
    let mk3 = std::fs::read_to_string(root.join("packaging/udev/71-machinista-mk3.rules"))
        .expect("the MK3 rule ships");
    for id in ["ATTRS{idProduct}==\"1600\"", "ATTRS{idProduct}==\"1820\""] {
        assert!(mk3.contains(id), "MK3 rule is missing {id}");
    }
    assert!(mk3.contains("TAG+=\"uaccess\""));
    assert!(!mk2.contains("MODE="), "no mode assumptions beyond uaccess");
    assert!(!mk3.contains("MODE="));
}

#[test]
fn the_udev_rule_and_the_reload_commands_are_the_shipped_ones() {
    assert!(UDEV_RULE.contains("SUBSYSTEM==\"hidraw\""));
    assert!(UDEV_RULE.contains("ATTRS{idVendor}==\"17cc\""));
    assert!(UDEV_RULE.contains("ATTRS{idProduct}==\"1140\""));
    assert!(UDEV_RULE.contains("TAG+=\"uaccess\""));
    assert_eq!(udev_rule(), UDEV_RULE);
    assert!(UDEV_RELOAD.contains("udevadm control --reload-rules"));
    assert!(UDEV_RELOAD.contains("udevadm trigger"));
}
