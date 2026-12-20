//! The configuration contract (ticket 0126): defaults, validation and XDG resolution.

use std::path::{Path, PathBuf};

use machinista_core::{Config, ConfigError, ExitCode, LogLevel, Xdg};

fn path() -> &'static Path {
    Path::new("/home/test/.config/machinista/config.toml")
}

#[test]
fn a_missing_config_file_is_the_defaults() {
    let directory = tempfile::tempdir().expect("temp dir");
    let missing = directory.path().join("config.toml");
    let config = Config::load(&missing).expect("a missing config is normal");
    assert_eq!(config, Config::default());
    assert_eq!(config.log.level, LogLevel::Info);
    assert_eq!(config.controller.retry_ms, 1500);
    assert_eq!(config.controller.mk2.brightness, 80);
    assert_eq!(config.controller.mk2.contrast, 60);
    assert_eq!(config.audio.device, "");
    assert_eq!(config.audio.sample_rate, 48_000);
    assert_eq!(config.audio.buffer_frames, 256);
    assert_eq!(config.audio.gain, -6.0);
}

#[test]
fn a_valid_file_sets_every_value() {
    let text = r#"
[log]
level = "debug"

[controller]
retry_ms = 500

[controller.mk2]
brightness = 40
contrast = 90

[audio]
device = "USB Audio"
sample_rate = 44100
buffer_frames = 512
gain = -12.5
"#;
    let config = Config::from_toml(text, path()).expect("valid config");
    assert_eq!(config.log.level, LogLevel::Debug);
    assert_eq!(config.controller.retry_ms, 500);
    assert_eq!(config.controller.mk2.brightness, 40);
    assert_eq!(config.controller.mk2.contrast, 90);
    assert_eq!(config.audio.device, "USB Audio");
    assert_eq!(config.audio.sample_rate, 44_100);
    assert_eq!(config.audio.buffer_frames, 512);
    assert_eq!(config.audio.gain, -12.5);
}

#[test]
fn a_partial_file_keeps_the_other_defaults() {
    let config = Config::from_toml("[controller.mk2]\nbrightness = 10\n", path()).expect("partial");
    assert_eq!(config.controller.mk2.brightness, 10);
    assert_eq!(config.controller.mk2.contrast, 60);
    assert_eq!(config.controller.retry_ms, 1500);
    assert_eq!(config.log.level, LogLevel::Info);
}

#[test]
fn an_unknown_key_names_the_key() {
    let error = Config::from_toml("[controller]\nretry_ms = 500\nspeed = 3\n", path())
        .expect_err("unknown keys are rejected");
    let message = error.to_string();
    assert!(message.contains("speed"), "{message}");
    assert!(message.contains("config.toml"), "{message}");
    assert_eq!(ExitCode::from(&error), ExitCode::User);
}

#[test]
fn an_out_of_range_value_names_the_file_and_key() {
    let error = Config::from_toml("[controller.mk2]\nbrightness = 101\n", path())
        .expect_err("brightness is 0-100");
    let message = error.to_string();
    assert!(message.contains("config.toml"), "{message}");
    assert!(message.contains("controller.mk2.brightness"), "{message}");
    assert_eq!(ExitCode::from(&error), ExitCode::User);
}

#[test]
fn an_out_of_range_audio_value_names_the_key() {
    for (line, key) in [
        ("sample_rate = 1000", "audio.sample_rate"),
        ("buffer_frames = 16", "audio.buffer_frames"),
        ("gain = 3.0", "audio.gain"),
    ] {
        let text = format!("[audio]\n{line}\n");
        let error = Config::from_toml(&text, path()).expect_err("out of range");
        let message = error.to_string();
        assert!(message.contains(key), "{message}");
        assert!(message.contains("config.toml"), "{message}");
    }
}

#[test]
fn an_unknown_audio_key_is_rejected() {
    let error = Config::from_toml("[audio]\nchannels = 2\n", path()).expect_err("unknown key");
    assert!(error.to_string().contains("channels"), "{error}");
}

#[test]
fn malformed_toml_names_the_file() {
    let error = Config::from_toml("[controller\nretry_ms = 1\n", path()).expect_err("bad TOML");
    assert!(error.to_string().contains("config.toml"), "{error}");
    assert_eq!(ExitCode::from(&error), ExitCode::User);
}

#[test]
fn an_unknown_log_level_names_the_key() {
    let error = Config::from_toml("[log]\nlevel = \"loud\"\n", path()).expect_err("bad level");
    let message = error.to_string();
    assert!(message.contains("log.level"), "{message}");
    assert!(message.contains("config.toml"), "{message}");
}

#[test]
fn xdg_overrides_are_honoured() {
    let xdg = Xdg::resolve(
        Some(PathBuf::from("/tmp/config")),
        Some(PathBuf::from("/tmp/state")),
        Some(PathBuf::from("/tmp/cache")),
        Some(PathBuf::from("/home/test")),
    )
    .expect("explicit roots");
    assert_eq!(
        xdg.config_file(),
        Path::new("/tmp/config/machinista/config.toml")
    );
    assert_eq!(xdg.log_dir(), Path::new("/tmp/state/machinista/logs"));
    assert_eq!(xdg.cache_dir(), Path::new("/tmp/cache/machinista"));
}

#[test]
fn an_absent_xdg_variable_falls_back_to_home() {
    let xdg = Xdg::resolve(None, None, None, Some(PathBuf::from("/home/test"))).expect("home");
    assert_eq!(
        xdg.config_file(),
        Path::new("/home/test/.config/machinista/config.toml")
    );
    assert_eq!(
        xdg.log_dir(),
        Path::new("/home/test/.local/state/machinista/logs")
    );
    assert_eq!(xdg.cache_dir(), Path::new("/home/test/.cache/machinista"));
}

#[test]
fn without_a_home_the_paths_are_a_user_error() {
    let error = Xdg::resolve(None, None, None, None).expect_err("no home");
    assert_eq!(ExitCode::from(&error), ExitCode::User);
    assert!(error.to_string().contains("HOME"), "{error}");
}

#[test]
fn the_exit_codes_are_the_documented_numbers() {
    assert_eq!(u8::from(ExitCode::Success), 0);
    assert_eq!(u8::from(ExitCode::User), 1);
    assert_eq!(u8::from(ExitCode::Device), 2);
    assert_eq!(u8::from(ExitCode::Audio), 3);
    assert_eq!(u8::from(ExitCode::Internal), 4);
}

#[test]
fn config_errors_map_to_the_user_exit_code() {
    let error = ConfigError::Invalid {
        path: path().to_path_buf(),
        key: "controller.retry_ms".to_owned(),
        message: "must be between 250 and 10000".to_owned(),
    };
    assert_eq!(ExitCode::from(&error), ExitCode::User);
}

#[test]
fn xdg_data_root_and_library_config_resolve() {
    let xdg = Xdg::resolve_with_data(
        Some(PathBuf::from("/tmp/config")),
        Some(PathBuf::from("/tmp/state")),
        Some(PathBuf::from("/tmp/cache")),
        Some(PathBuf::from("/tmp/data")),
        Some(PathBuf::from("/home/test")),
    )
    .expect("roots");
    assert_eq!(xdg.data_dir(), Path::new("/tmp/data/machinista"));
    let fallback =
        Xdg::resolve(None, None, None, Some(PathBuf::from("/home/test"))).expect("roots");
    assert_eq!(
        fallback.data_dir(),
        Path::new("/home/test/.local/share/machinista")
    );
    let config = Config::from_toml("[library]\nroot = \"/tmp/library\"\n", path()).expect("valid");
    assert_eq!(config.library.root, "/tmp/library");
    assert_eq!(
        machinista_core::resolve_library_root(&xdg, &config.library.root, None),
        PathBuf::from("/tmp/library")
    );
    assert_eq!(
        machinista_core::resolve_library_root(
            &xdg,
            &config.library.root,
            Some(Path::new("/tmp/override"))
        ),
        PathBuf::from("/tmp/override")
    );
    assert_eq!(
        machinista_core::resolve_library_root(&xdg, "", None),
        PathBuf::from("/tmp/data/machinista")
    );
}

#[test]
fn midi_channel_and_clock_validate_and_default_off() {
    let default = Config::default();
    assert_eq!(default.midi.channel, 1);
    assert_eq!(default.midi.clock, machinista_core::MidiClockMode::Off);
    let config =
        Config::from_toml("[midi]\nchannel = 16\nclock = \"out\"\n", path()).expect("valid");
    assert_eq!(config.midi.channel, 16);
    assert_eq!(config.midi.clock, machinista_core::MidiClockMode::Out);
    assert_eq!(config.midi.clock.as_str(), "out");
    for text in ["[midi]\nchannel = 0\n", "[midi]\nchannel = 17\n"] {
        let error = Config::from_toml(text, path()).expect_err("invalid channel");
        assert!(error.to_string().contains("midi.channel"), "{error}");
    }
    let error = Config::from_toml("[midi]\nclock = \"both\"\n", path()).expect_err("invalid clock");
    assert!(error.to_string().contains("clock"), "{error}");
}
