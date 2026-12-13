//! The binary's first contract: it can name itself and its version without a device or a config.

use std::process::Command;

#[test]
fn version_prints_the_binary_name_and_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_machinista"))
        .arg("--version")
        .output()
        .expect("run machinista --version");
    assert!(output.status.success(), "status: {:?}", output.status);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.starts_with("machinista "), "{text}");
    assert!(text.contains(env!("CARGO_PKG_VERSION")), "{text}");
}

#[test]
fn help_lists_the_product_commands() {
    let output = Command::new(env!("CARGO_BIN_EXE_machinista"))
        .arg("--help")
        .output()
        .expect("run machinista --help");
    assert!(output.status.success(), "status: {:?}", output.status);
    let text = String::from_utf8_lossy(&output.stdout);
    for command in ["devices", "doctor", "probe", "run"] {
        assert!(text.contains(command), "help is missing {command}: {text}");
    }
}
