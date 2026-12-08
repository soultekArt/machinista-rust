//! The MK2 probe: replay, the test card, the LED walk and the CLI (ticket 0133).

use std::process::Command;

use machinista_app::probe::{EventRow, OutputTransport, replay, send_led_walk, send_test_card};
use machinista_testkit::{fixture, fixture_json, hex};

#[derive(Default)]
struct FakeTransport {
    reports: Vec<Vec<u8>>,
}

impl OutputTransport for FakeTransport {
    fn write_report(&mut self, report: &[u8]) -> Result<(), String> {
        self.reports.push(report.to_vec());
        Ok(())
    }
}

#[test]
fn the_test_card_is_sixteen_reports_two_displays() {
    let mut transport = FakeTransport::default();
    let count = send_test_card(&mut transport).expect("encode");
    assert_eq!(count, 16);
    assert_eq!(transport.reports.len(), 16);
    for (index, report) in transport.reports.iter().enumerate() {
        assert_eq!(report.len(), 265);
        assert_eq!(report[0], if index < 8 { 0xe0 } else { 0xe1 });
        assert_eq!(report[3], ((index % 8) * 8) as u8);
    }
}

#[test]
fn the_led_walk_sends_every_light_once_with_three_reports() {
    let mut transport = FakeTransport::default();
    let count = send_led_walk(&mut transport, std::time::Duration::ZERO).expect("walk");
    assert_eq!(count, 189, "63 lights x 3 reports");
    assert_eq!(transport.reports.len(), 189);
    for (index, report) in transport.reports.iter().enumerate() {
        let expected = match index % 3 {
            0 => 0x82,
            1 => 0x81,
            _ => 0x80,
        };
        assert_eq!(report[0], expected, "report {index}");
    }
    // The first state lights CONTROL (0x82 byte 1) and the last lights PAD_16 (0x80).
    assert_eq!(transport.reports[0][1], 127);
    assert_eq!(transport.reports[188][11], 127, "PAD_16 is slot 15, raw 3");
}

#[test]
fn a_recorded_session_replays_to_the_simulator_rows() {
    let rows = replay::read(&fixture("mk2/replay-session.json")).expect("session");
    let summary: Vec<(&str, &str, &str)> = rows
        .iter()
        .map(|row| (row.kind, row.control.as_str(), row.value.as_str()))
        .collect();
    assert_eq!(
        summary,
        vec![
            ("button", "CONTROL", "1"),
            ("pad_on", "PAD_1", "900"),
            ("button", "CONTROL", "0"),
            ("encoder", "MASTER", "1"),
            ("pad_off", "PAD_1", "900"),
        ]
    );
}

#[test]
fn raw_reports_replay_through_the_same_decoders() {
    let fixture = fixture_json("mk2/input-0x01.json");
    let directory = tempfile::tempdir().expect("temp");
    let path = directory.path().join("capture.jsonl");
    let mut text = String::new();
    for step in fixture["steps"].as_array().expect("steps") {
        text.push_str(&format!(
            "{{\"elapsed_ns\":{},\"hex\":\"{}\"}}\n",
            step["elapsed_ms"].as_i64().expect("ms") * 1_000_000,
            step["report"].as_str().expect("report")
        ));
    }
    std::fs::write(&path, text).expect("write");
    let rows = replay::read(&path).expect("decode");
    let kinds: Vec<&str> = rows.iter().map(|row| row.kind).collect();
    assert!(kinds.contains(&"button"), "{kinds:?}");
    assert!(kinds.contains(&"encoder"), "{kinds:?}");
    assert_eq!(
        rows.iter().filter(|row| row.kind == "button").count(),
        8,
        "five presses and three releases from the fixture"
    );
}

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_machinista")
}

fn sandbox_command(arguments: &[&str]) -> Command {
    let mut command = Command::new(binary());
    command
        .args(arguments)
        .env("HOME", "/tmp/machinista-probe-test-home")
        .env("XDG_CONFIG_HOME", "/tmp/machinista-probe-test-config")
        .env("XDG_STATE_HOME", "/tmp/machinista-probe-test-state")
        .env("XDG_CACHE_HOME", "/tmp/machinista-probe-test-cache")
        .env(
            "MACHINISTA_SYSFS_HIDRAW",
            "/tmp/machinista-probe-test-no-sysfs",
        )
        .env("MACHINISTA_DEV", "/tmp/machinista-probe-test-no-dev");
    command
}

#[test]
fn the_cli_replays_a_session_and_prints_the_event_log() {
    let session = fixture("mk2/replay-session.json");
    let output = sandbox_command(&[
        "probe",
        "mk2",
        "--replay",
        session.to_str().expect("utf-8"),
        "--controls",
    ])
    .output()
    .expect("run");
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 5, "{text}");
    assert!(
        lines[0].contains("button") && lines[0].contains("CONTROL"),
        "{text}"
    );
    assert!(
        lines[1].contains("pad_on") && lines[1].contains("PAD_1"),
        "{text}"
    );
}

#[test]
fn the_cli_info_and_generated_reports_work_against_a_replay_file() {
    let session = fixture("mk2/replay-session.json");
    let path = session.to_str().expect("utf-8");

    let info = sandbox_command(&["probe", "mk2", "--replay", path, "--info"])
        .output()
        .expect("info");
    assert!(info.status.success());
    let text = String::from_utf8_lossy(&info.stdout);
    assert!(text.contains("0x01") && text.contains("0x20"), "{text}");

    for (flag, expected) in [("--displays", "16 reports"), ("--leds", "189 reports")] {
        let output = sandbox_command(&["probe", "mk2", "--replay", path, flag])
            .output()
            .expect("run");
        assert!(output.status.success(), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stdout).contains(expected),
            "{output:?}"
        );
    }
}

#[test]
fn without_a_flag_or_a_device_the_probe_says_what_to_do() {
    let output = sandbox_command(&["probe", "mk2"]).output().expect("run");
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("no controller found"), "{text}");
}

#[test]
fn a_missing_replay_file_is_a_user_error() {
    let output = sandbox_command(&[
        "probe",
        "mk2",
        "--replay",
        "/tmp/machinista-no-such-session.json",
        "--controls",
    ])
    .output()
    .expect("run");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("replay"));
}

#[test]
fn an_event_row_has_the_console_columns() {
    let row = EventRow {
        elapsed_ns: 1_500_000,
        kind: "button",
        control: "CONTROL".to_owned(),
        value: "1".to_owned(),
    };
    let line = row.line();
    assert!(line.contains("0.002s"), "{line}");
    assert!(line.contains("button"), "{line}");
    assert!(line.contains("CONTROL"), "{line}");
}

#[test]
fn the_hex_helper_matches_the_fixture_reports() {
    assert_eq!(hex("82ab"), vec![0x82, 0xab]);
}

#[test]
fn a_short_replay_soak_prints_a_summary_and_exits_zero() {
    let session = fixture("mk2/replay-session.json");
    let output = sandbox_command(&[
        "probe",
        "mk2",
        "--replay",
        session.to_str().expect("utf-8"),
        "--soak",
        "200ms",
    ])
    .output()
    .expect("run");
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("soak:"), "{text}");
    assert!(text.contains("events"), "{text}");
    assert!(text.contains("reconnects 0"), "{text}");
    assert!(!text.contains("/tmp/"), "no paths in the summary: {text}");
}

#[test]
fn a_bad_soak_duration_is_a_user_error() {
    let session = fixture("mk2/replay-session.json");
    let output = sandbox_command(&[
        "probe",
        "mk2",
        "--replay",
        session.to_str().expect("utf-8"),
        "--soak",
        "soon",
    ])
    .output()
    .expect("run");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
}
