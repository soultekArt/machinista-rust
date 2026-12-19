//! The `machinista` CLI contract (ticket 0126): global flags, honest output and exit codes.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use machinista_core::ExitCode;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_machinista")
}

/// A run with every XDG root pointed at throwaway directories.
struct Sandbox {
    root: tempfile::TempDir,
}

impl Sandbox {
    fn new() -> Sandbox {
        Sandbox {
            root: tempfile::tempdir().expect("temp dir"),
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    fn run(&self, arguments: &[&str]) -> Output {
        Command::new(binary())
            .args(arguments)
            .env("XDG_CONFIG_HOME", self.path("config"))
            .env("XDG_STATE_HOME", self.path("state"))
            .env("XDG_CACHE_HOME", self.path("cache"))
            .env("HOME", self.path("home"))
            .env("MACHINISTA_SYSFS_HIDRAW", self.path("sysfs/class/hidraw"))
            .env("MACHINISTA_DEV", self.path("dev"))
            .env_remove("MACHINISTA_CONFIG")
            .output()
            .expect("run machinista")
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn code(output: &Output) -> u8 {
    output.status.code().expect("exit code") as u8
}

#[test]
fn version_prints_the_binary_name_and_version() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["--version"]);
    assert_eq!(code(&output), u8::from(ExitCode::Success));
    let text = stdout(&output);
    assert!(text.starts_with("machinista "), "{text}");
    assert!(text.contains(env!("CARGO_PKG_VERSION")), "{text}");
}

#[test]
fn devices_without_hardware_exits_zero_and_does_not_pretend() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["devices"]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::Success),
        "{}",
        stderr(&output)
    );
    let text = stdout(&output);
    assert!(text.contains("no controller"), "{text}");
    assert!(text.contains("17cc:1140"), "{text}");
}

#[test]
fn doctor_reports_the_roots_and_the_default_values() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["doctor"]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::Success),
        "{}",
        stderr(&output)
    );
    let text = stdout(&output);
    assert!(
        text.contains(
            &sandbox
                .path("config")
                .join("machinista/config.toml")
                .display()
                .to_string()
        ),
        "{text}"
    );
    assert!(
        text.contains(
            &sandbox
                .path("state")
                .join("machinista/logs")
                .display()
                .to_string()
        ),
        "{text}"
    );
    assert!(text.contains("defaults"), "{text}");
    assert!(text.contains("brightness 80"), "{text}");
    assert!(text.contains("hidraw:"), "{text}");
    assert!(text.contains("audio:"), "{text}");
}

#[test]
fn a_missing_config_file_is_normal() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["doctor"]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::Success),
        "{}",
        stderr(&output)
    );
    assert!(
        !stderr(&output)
            .lines()
            .any(|line| line.trim_start().starts_with("error:")),
        "{}",
        stderr(&output)
    );
}

#[test]
fn an_invalid_config_exits_one_and_names_the_key() {
    let sandbox = Sandbox::new();
    let config = sandbox.path("bad.toml");
    std::fs::write(&config, "[controller.mk2]\nbrightness = 101\n").expect("write config");
    let output = sandbox.run(&["--config", config.to_str().expect("utf-8"), "doctor"]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::User),
        "{}",
        stdout(&output)
    );
    let text = stderr(&output);
    assert!(text.contains("controller.mk2.brightness"), "{text}");
    assert!(text.contains("bad.toml"), "{text}");
}

#[test]
fn a_config_file_is_loaded_from_the_xdg_root() {
    let sandbox = Sandbox::new();
    let config_dir = sandbox.path("config/machinista");
    std::fs::create_dir_all(&config_dir).expect("config dir");
    std::fs::write(
        config_dir.join("config.toml"),
        "[controller]\nretry_ms = 250\n",
    )
    .expect("write");
    let output = sandbox.run(&["doctor"]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::Success),
        "{}",
        stderr(&output)
    );
    let text = stdout(&output);
    assert!(text.contains("retry_ms 250"), "{text}");
    assert!(!text.contains("defaults"), "{text}");
}

#[test]
fn the_log_level_flag_overrides_the_file() {
    let sandbox = Sandbox::new();
    let config = sandbox.path("debug.toml");
    std::fs::write(&config, "[log]\nlevel = \"error\"\n").expect("write config");
    let output = sandbox.run(&[
        "--config",
        config.to_str().expect("utf-8"),
        "--log-level",
        "debug",
        "doctor",
    ]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::Success),
        "{}",
        stderr(&output)
    );
    assert!(
        stdout(&output).contains("level debug"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn probe_mk3_without_a_unit_exits_two() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["probe", "mk3", "--info"]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::Device),
        "{}",
        stdout(&output)
    );
    assert!(
        stdout(&output).contains("no MK3 found"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn probe_midi_lists_ports_and_exits_zero() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["probe", "midi", "--list"]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::Success),
        "{}",
        stderr(&output)
    );
    let text = stdout(&output);
    assert!(text.contains("midi inputs:"), "{text}");
    assert!(text.contains("midi outputs:"), "{text}");
}

#[test]
fn an_unknown_probe_surface_is_a_user_error() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["probe", "disk"]);
    assert_eq!(code(&output), u8::from(ExitCode::User));
    assert!(
        stdout(&output).contains("mk2, mk3, midi"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn the_state_log_directory_receives_the_run() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["doctor"]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::Success),
        "{}",
        stderr(&output)
    );
    let log = sandbox.path("state/machinista/logs/machinista.log");
    assert!(log.is_file(), "missing log at {}", log.display());
    let text = std::fs::read_to_string(&log).expect("read log");
    assert!(text.contains("doctor"), "{text}");
    assert!(!text.to_lowercase().contains("token"), "{text}");
}

#[test]
fn the_version_is_the_workspace_version() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["--version"]);
    let text = stdout(&output);
    assert!(text.contains(env!("CARGO_PKG_VERSION")), "{text}");
    assert!(Path::new(binary()).is_file());
}

impl Sandbox {
    fn put_controller(&self, mode: u32) -> PathBuf {
        let device = self.path("sysfs/class/hidraw/hidraw7/device");
        std::fs::create_dir_all(&device).expect("sysfs");
        std::fs::write(
            device.join("uevent"),
            "DRIVER=hid-generic\nHID_ID=0003:000017CC:00001140\nHID_NAME=Maschine Controller MK2\n",
        )
        .expect("uevent");
        let dev = self.path("dev");
        std::fs::create_dir_all(&dev).expect("dev");
        let node = dev.join("hidraw7");
        std::fs::write(&node, b"").expect("node");
        std::fs::set_permissions(&node, std::fs::Permissions::from_mode(mode)).expect("chmod");
        node
    }
}

#[test]
fn devices_lists_a_present_controller() {
    let sandbox = Sandbox::new();
    let node = sandbox.put_controller(0o600);
    let output = sandbox.run(&["devices"]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::Success),
        "{}",
        stderr(&output)
    );
    let text = stdout(&output);
    assert!(text.contains("MK2"), "{text}");
    assert!(text.contains(&node.display().to_string()), "{text}");
    assert!(text.contains("0x01"), "{text}");
}

#[test]
fn a_permission_denied_controller_exits_two_and_prints_the_rule() {
    let sandbox = Sandbox::new();
    let node = sandbox.put_controller(0o000);
    if std::fs::File::open(&node).is_ok() {
        // Running as root: the mode does not deny us, so this branch cannot be exercised.
        return;
    }
    let output = sandbox.run(&["devices"]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::Device),
        "{}",
        stdout(&output)
    );
    let text = stdout(&output);
    assert!(text.contains("TAG+=\"uaccess\""), "{text}");
    assert!(text.contains("udevadm control --reload-rules"), "{text}");
    assert!(text.contains("udevadm trigger"), "{text}");
}

#[test]
fn doctor_with_a_controller_reports_ok() {
    let sandbox = Sandbox::new();
    sandbox.put_controller(0o600);
    let output = sandbox.run(&["doctor"]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::Success),
        "{}",
        stderr(&output)
    );
    assert!(
        stdout(&output).contains("hidraw: ok"),
        "{}",
        stdout(&output)
    );
}

fn project_fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/project")
}

#[test]
fn import_project_prints_the_summary() {
    let sandbox = Sandbox::new();
    let path = project_fixtures().join("full.json");
    let output = sandbox.run(&["import-project", path.to_str().expect("utf-8")]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::Success),
        "{}",
        stderr(&output)
    );
    let text = stdout(&output);
    assert!(text.contains("project: MVP FIXTURE"), "{text}");
    assert!(text.contains("tempo: 122.00"), "{text}");
    assert!(text.contains("groups: 8"), "{text}");
    assert!(text.contains("scenes: 16"), "{text}");
    assert!(text.contains("song: 3"), "{text}");
}

#[test]
fn save_project_round_trips_and_reloads() {
    let sandbox = Sandbox::new();
    let input = project_fixtures().join("full.json");
    let output_path = sandbox.path("saved.json");
    let output = sandbox.run(&[
        "save-project",
        input.to_str().expect("utf-8"),
        output_path.to_str().expect("utf-8"),
    ]);
    assert_eq!(
        code(&output),
        u8::from(ExitCode::Success),
        "{}",
        stderr(&output)
    );
    assert!(output_path.is_file());
    assert!(!output_path.with_extension("json.tmp").exists());
    let reloaded = sandbox.run(&["import-project", output_path.to_str().expect("utf-8")]);
    assert_eq!(code(&reloaded), u8::from(ExitCode::Success));
    assert!(stdout(&reloaded).contains("project: MVP FIXTURE"));
}

#[test]
fn an_invalid_project_exits_one_and_names_the_field() {
    let sandbox = Sandbox::new();
    let path = sandbox.path("bad.json");
    std::fs::write(
        &path,
        r#"{"schema_version":1,"name":"BAD","tempo":300,"groups":[],"scenes":[]}"#,
    )
    .expect("write");
    let output = sandbox.run(&["import-project", path.to_str().expect("utf-8")]);
    assert_eq!(code(&output), u8::from(ExitCode::User));
    assert!(stderr(&output).contains("tempo"), "{}", stderr(&output));
}

#[test]
fn probe_audio_rejects_an_out_of_range_gain_before_opening_a_device() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["probe", "audio", "--tone", "--gain", "6"]);
    assert_eq!(code(&output), u8::from(ExitCode::User));
    assert!(stderr(&output).contains("gain"), "{}", stderr(&output));
}
