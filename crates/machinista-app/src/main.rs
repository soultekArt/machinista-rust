//! The `machinista` binary. This ticket wires configuration, logging and the CLI; the controller
//! probe (tickets 0132-0134) and the audio engine (Milestone 1) land in their own tickets.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use clap::{Parser, Subcommand};
use machinista_app::probe::{
    EventRow, OutputTransport, midi, replay, send_led_walk, send_mk3_test_frames, send_test_card,
    session::{Action, Soak, Supervisor, parse_duration},
};
use machinista_audio::{
    AudioCommand, AudioSettings, BufferReport, RunningStream, SampleBuffer, StreamHost, StreamInfo,
    bundled_pad1, load_wav,
};
use machinista_controller::ControlEvent;
use machinista_controller::mk2::input::button_name;
use machinista_controller::mk2::open::{
    DEV_ROOT, Discovery, Mk2Hid, SYSFS_CLASS_HIDRAW, UDEV_RELOAD, discover, hidraw_nodes, udev_rule,
};
use machinista_controller::mk2::settings::{DisplaySettings, configure_displays};
use machinista_controller::mk3::open::{
    Mk3Discovery, Mk3Display, discover as discover_mk3, display_interface,
};
use machinista_core::{Config, ExitCode, LogLevel, Xdg, init_logging};
use midir::{MidiInput, MidiOutput};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

extern "C" fn interrupted_signal(_: libc::c_int) {
    INTERRUPTED.store(true, Ordering::SeqCst);
}

fn install_interrupt_handler() {
    // SAFETY: the handler only stores one atomic flag, which is async-signal-safe.
    unsafe {
        libc::signal(
            libc::SIGINT,
            interrupted_signal as *const () as libc::sighandler_t,
        );
    }
}

fn interrupted() -> bool {
    INTERRUPTED.load(Ordering::SeqCst)
}

#[derive(Debug, Parser)]
#[command(
    name = "machinista",
    version,
    about = "Controller-first Maschine MK2/MK3 rewrite",
    disable_help_subcommand = true
)]
struct Cli {
    /// Configuration file (default: `$XDG_CONFIG_HOME/machinista/config.toml`).
    #[arg(long, global = true, value_name = "PATH")]
    config: Option<PathBuf>,
    /// Library root (default: `$XDG_DATA_HOME/machinista`, or `[library] root`).
    #[arg(long, global = true, value_name = "DIR")]
    root: Option<PathBuf>,
    /// Log level: error, warn, info, debug or trace.
    #[arg(long, global = true, value_name = "LEVEL")]
    log_level: Option<LogLevel>,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Start the MK2/MIDI playback session for a project.
    Run {
        /// Project JSON path (default: the library's projects/current.json, or a new project).
        #[arg(long, value_name = "FILE")]
        project: Option<PathBuf>,
    },
    /// List the controller and MIDI devices.
    Devices,
    /// Check the configuration paths and the log location.
    Doctor,
    /// Serve the read-only library page and API on loopback (127.0.0.1).
    Serve {
        /// Bind address; loopback only in Milestone 2.
        #[arg(long, default_value = "127.0.0.1", value_name = "IP")]
        bind: String,
        /// TCP port.
        #[arg(long, default_value_t = 8080, value_name = "PORT")]
        port: u16,
    },
    /// List the library's Sound and Group presets.
    Presets,
    /// Play a project headlessly (real-time device, or offline WAV for tests/CI).
    Play {
        /// The project JSON file.
        file: PathBuf,
        /// Seconds to play/render (default: finite plan length, else until Ctrl-C/5 s offline).
        #[arg(long, value_name = "SECONDS", allow_hyphen_values = true)]
        seconds: Option<f64>,
        /// Render to this stereo 32-bit float WAV without opening an audio device.
        #[arg(long, value_name = "FILE")]
        offline: Option<PathBuf>,
        /// Transport mode: scenes, song or clips (default follows the project).
        #[arg(long, value_name = "MODE")]
        mode: Option<String>,
    },
    /// Import a WAV/MP3/AIFF/FLAC/OGG sample into the library.
    ImportSample {
        /// The audio file to import.
        file: PathBuf,
        /// Store under this file name instead of the source name.
        #[arg(long, value_name = "NAME")]
        name: Option<String>,
    },
    /// Validate a schema_version 1 project and print a summary.
    ImportProject {
        /// The project JSON file.
        path: PathBuf,
    },
    /// Load, validate and atomically save a project.
    SaveProject {
        /// The project JSON file to read.
        input: PathBuf,
        /// The project JSON file to write.
        output: PathBuf,
    },
    /// Probe one surface without starting the app.
    Probe {
        /// The surface to probe: mk2, mk3, midi or audio.
        surface: String,
        /// Print the device identity and report layout.
        #[arg(long)]
        info: bool,
        /// Draw the test card on both screens.
        #[arg(long)]
        displays: bool,
        /// Log every button edge, encoder step and pad change.
        #[arg(long)]
        controls: bool,
        /// Walk every named light once.
        #[arg(long)]
        leds: bool,
        /// Send the 480x272 test card (MK3, libusb full frame).
        #[arg(long)]
        frames: bool,
        /// List the MIDI ports and exit.
        #[arg(long)]
        list: bool,
        /// Run the probe for a duration and print a summary (30s, 30m).
        #[arg(long, value_name = "DURATION")]
        soak: Option<String>,
        /// Read a recorded session instead of hardware.
        #[arg(long, value_name = "FILE")]
        replay: Option<PathBuf>,
        /// Write the raw input stream to a JSONL file.
        #[arg(long, value_name = "FILE")]
        capture: Option<PathBuf>,
        /// Play the 440 Hz test tone and exit (audio probe).
        #[arg(long)]
        tone: bool,
        /// Audio output device name (audio probe; empty = default).
        #[arg(long, value_name = "NAME")]
        device: Option<String>,
        /// Master gain in dB, -60..0 (audio probe).
        #[arg(long, value_name = "DB", allow_hyphen_values = true)]
        gain: Option<f32>,
        /// WAV file to load on pad 1 instead of the bundled sample (audio probe).
        #[arg(long, value_name = "FILE")]
        sample: Option<PathBuf>,
    },
}

fn main() {
    let cli = Cli::parse();
    std::process::exit(execute(cli));
}

fn execute(cli: Cli) -> i32 {
    let xdg = match Xdg::from_env() {
        Ok(xdg) => xdg,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::User.into();
        }
    };
    let config_path = cli.config.unwrap_or_else(|| xdg.config_file());
    let config = match Config::load(&config_path) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(&error).into();
        }
    };
    let level = cli.log_level.unwrap_or(config.log.level);
    // Logging is a convenience: a read-only home must not stop the command.
    if let Err(error) = init_logging(level, &xdg.log_dir()) {
        eprintln!("warning: {error}");
    }
    let action = cli.command.unwrap_or(Command::Run { project: None });
    tracing::info!(
        command = action.name(),
        config = %config_path.display(),
        level = %level,
        "machinista"
    );
    match action {
        Command::Run { project } => run_app(&xdg, &config, cli.root.as_deref(), project.as_deref()),
        Command::Devices => devices(),
        Command::Doctor => doctor(&config_path, &config, level, &xdg),
        Command::Serve { bind, port } => {
            serve_library(&xdg, &config, cli.root.as_deref(), &bind, port)
        }
        Command::Presets => list_presets(&xdg, &config, cli.root.as_deref()),
        Command::Play {
            file,
            seconds,
            offline,
            mode,
        } => play_project(&config, &file, seconds, offline.as_deref(), mode.as_deref()),
        Command::ImportSample { file, name } => {
            import_sample(&xdg, &config, cli.root.as_deref(), &file, name.as_deref())
        }
        Command::ImportProject { path } => import_project(&path),
        Command::SaveProject { input, output } => save_project(&input, &output),
        Command::Probe {
            surface,
            info,
            displays,
            controls,
            leds,
            frames,
            list,
            soak,
            replay,
            capture,
            tone,
            device,
            gain,
            sample,
        } => {
            if surface == "midi" {
                return probe_midi(&config, list);
            }
            if surface == "audio" {
                return probe_audio(
                    &config,
                    &ProbeOptions {
                        config: &config,
                        info,
                        displays,
                        controls,
                        leds,
                        frames,
                        list,
                        soak,
                        replay,
                        capture,
                        tone,
                        device,
                        gain,
                        sample,
                    },
                );
            }
            if surface == "mk3" {
                return probe_mk3(ProbeOptions {
                    config: &config,
                    info,
                    displays,
                    controls,
                    leds,
                    frames,
                    list,
                    soak,
                    replay,
                    capture,
                    tone,
                    device,
                    gain,
                    sample,
                });
            }
            if surface != "mk2" {
                return probe_not_implemented(&surface).into();
            }
            probe_mk2(ProbeOptions {
                config: &config,
                info,
                displays,
                controls,
                leds,
                frames,
                list,
                soak,
                replay,
                capture,
                tone,
                device,
                gain,
                sample,
            })
        }
    }
}

struct ProbeOptions<'a> {
    config: &'a Config,
    info: bool,
    displays: bool,
    controls: bool,
    leds: bool,
    frames: bool,
    #[allow(dead_code)]
    list: bool,
    soak: Option<String>,
    replay: Option<PathBuf>,
    capture: Option<PathBuf>,
    tone: bool,
    device: Option<String>,
    gain: Option<f32>,
    sample: Option<PathBuf>,
}

fn sysfs_root() -> PathBuf {
    // Test hook: the fake tree in the CLI tests. The binary never sets it.
    std::env::var_os("MACHINISTA_SYSFS_HIDRAW")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(SYSFS_CLASS_HIDRAW))
}

fn dev_root() -> PathBuf {
    std::env::var_os("MACHINISTA_DEV")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEV_ROOT))
}

fn print_hidraw_nodes() {
    let nodes = hidraw_nodes(&sysfs_root());
    if nodes.is_empty() {
        println!("hidraw nodes: none");
        return;
    }
    println!("hidraw nodes seen:");
    for node in nodes {
        println!(
            "  {} {} {}",
            node.path.file_name().unwrap_or_default().to_string_lossy(),
            node.id,
            node.name
        );
    }
}

fn udev_block() -> String {
    format!(
        "  {}\nthen run:\n{}",
        udev_rule(),
        UDEV_RELOAD
            .lines()
            .map(|line| format!("  {line}"))
            .collect::<Vec<_>>()
            .join("\n")
    )
}

fn serve_library(xdg: &Xdg, config: &Config, root: Option<&Path>, bind: &str, port: u16) -> i32 {
    use std::io::Write as _;
    let addr = match machinista_web::bind_addr(bind, port) {
        Ok(addr) => addr,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::User.into();
        }
    };
    let library = machinista_core::Library::resolve(xdg, config, root);
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("error: cannot start the server runtime: {error}");
            return ExitCode::Internal.into();
        }
    };
    let code = runtime.block_on(async {
        let listener = match tokio::net::TcpListener::bind(addr).await {
            Ok(listener) => listener,
            Err(error) => {
                eprintln!("error: cannot bind {addr}: {error}");
                return ExitCode::User;
            }
        };
        let bound = listener.local_addr().unwrap_or(addr);
        println!("serving: http://{bound} (read-only library)");
        let _ = std::io::stdout().flush();
        let shutdown = async {
            let _ = tokio::signal::ctrl_c().await;
        };
        match machinista_web::serve(listener, library, shutdown).await {
            Ok(()) => ExitCode::Success,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::Internal
            }
        }
    });
    code.into()
}

fn list_presets(xdg: &Xdg, config: &Config, root: Option<&Path>) -> i32 {
    let library = machinista_core::Library::resolve(xdg, config, root);
    let entries = library.list_presets();
    if entries.is_empty() {
        println!("presets: none in {}", library.presets_dir().display());
        return ExitCode::Success.into();
    }
    for entry in entries {
        if entry.valid {
            println!(
                "preset: {} {} ({})",
                entry.kind.as_str(),
                entry.detail,
                entry.path.display()
            );
        } else {
            println!(
                "preset: {} {} invalid: {} ({})",
                entry.kind.as_str(),
                entry.name,
                entry.detail,
                entry.path.display()
            );
        }
    }
    ExitCode::Success.into()
}

fn audio_settings(config: &Config, device: Option<&str>, gain: Option<f32>) -> AudioSettings {
    AudioSettings {
        device: device
            .map(str::to_owned)
            .unwrap_or_else(|| config.audio.device.clone()),
        sample_rate: config.audio.sample_rate,
        buffer_frames: config.audio.buffer_frames,
        gain: gain.unwrap_or(config.audio.gain),
    }
}

fn play_project(
    config: &Config,
    file: &Path,
    seconds: Option<f64>,
    offline: Option<&Path>,
    mode: Option<&str>,
) -> i32 {
    if let Some(seconds) = seconds
        && (!seconds.is_finite() || seconds <= 0.0)
    {
        eprintln!("error: --seconds must be a positive number");
        return ExitCode::User.into();
    }
    let mode = match mode.map(machinista_app::session::parse_mode).transpose() {
        Ok(mode) => mode,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::User.into();
        }
    };
    let settings = audio_settings(config, None, None);
    let session = match machinista_app::session::load_session(file, mode, 0, settings.sample_rate) {
        Ok(session) => session,
        Err(error) => {
            eprintln!("error: {error}");
            return match error {
                machinista_app::session::SessionError::Audio(_) => ExitCode::Audio.into(),
                _ => ExitCode::User.into(),
            };
        }
    };
    for warning in &session.warnings {
        eprintln!("warning: {warning}");
    }
    let mode_name = match session.plan.mode {
        machinista_seq::TransportMode::Scenes => "scenes",
        machinista_seq::TransportMode::Song => "song",
        machinista_seq::TransportMode::Clips => "clips",
    };
    println!("project: {}", session.project.name);
    println!(
        "tempo: {:.2}",
        session.project.tempo.as_f64().unwrap_or(0.0)
    );
    println!("mode: {mode_name}");
    if let Some(output) = offline {
        let seconds = seconds.unwrap_or_else(|| {
            machinista_app::session::plan_seconds(&session.plan)
                .unwrap_or(5.0)
                .max(0.1)
        });
        let started = Instant::now();
        match machinista_app::session::render_offline(&session, &settings, seconds, output) {
            Ok(stats) => {
                println!(
                    "offline: {} ({:.3} s, {} frames rendered in {:.3} s)",
                    output.display(),
                    seconds,
                    stats.frames,
                    started.elapsed().as_secs_f64()
                );
                print_seq_status(&session.plan);
                ExitCode::Success.into()
            }
            Err(error) => {
                eprintln!("error: {error}");
                match error {
                    machinista_app::session::SessionError::Audio(_) => ExitCode::Audio.into(),
                    _ => ExitCode::User.into(),
                }
            }
        }
    } else {
        install_interrupt_handler();
        match machinista_app::session::play_realtime(&session, &settings, seconds, interrupted) {
            Ok((info, stats, seq)) => {
                print_audio_stream(&info);
                println!(
                    "audio stats: callbacks {} frames {} xruns {} errors {} lost {} peak {:.3} max_peak {:.3}",
                    stats.callbacks,
                    stats.frames,
                    stats.xruns,
                    stats.errors,
                    stats.fatal,
                    stats.peak,
                    stats.max_peak
                );
                println!(
                    "sequence: tick {:.2} playing {} overflow {} emitted {}",
                    seq.tick, seq.playing, seq.overflow, seq.emitted
                );
                if stats.fatal {
                    ExitCode::Audio.into()
                } else {
                    ExitCode::Success.into()
                }
            }
            Err(error) => {
                eprintln!("error: {error}");
                match error {
                    machinista_app::session::SessionError::Audio(_) => ExitCode::Audio.into(),
                    _ => ExitCode::User.into(),
                }
            }
        }
    }
}

fn print_seq_status(plan: &machinista_seq::SequencePlan) {
    println!(
        "plan: {} lanes, {} total ticks",
        plan.lanes.len(),
        plan.total_ticks
            .map(|ticks| format!("{ticks:.0}"))
            .unwrap_or_else(|| "loop".to_owned())
    );
}

fn import_sample(
    xdg: &Xdg,
    config: &Config,
    root: Option<&Path>,
    file: &Path,
    name: Option<&str>,
) -> i32 {
    let library = machinista_core::Library::resolve(xdg, config, root);
    match machinista_audio::import_sample(file, &library, name) {
        Ok(result) => {
            println!(
                "imported: {} ({} {} Hz {} ch {} frames)",
                result.relative, result.format, result.sample_rate, result.channels, result.frames
            );
            ExitCode::Success.into()
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::User.into()
        }
    }
}

fn import_project(path: &Path) -> i32 {
    match machinista_core::ProjectDocument::load(path) {
        Ok(project) => {
            println!("project: {}", project.name);
            println!("tempo: {:.2}", project.tempo.as_f64().unwrap_or(0.0));
            println!("groups: {}", project.groups().map_or(0, Vec::len));
            println!("scenes: {}", project.scenes().map_or(0, Vec::len));
            println!("song: {}", project.song().map_or(0, Vec::len));
            println!("preserved fields: {}", project.preserved_fields());
            ExitCode::Success.into()
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(&error).into()
        }
    }
}

fn save_project(input: &Path, output: &Path) -> i32 {
    let project = match machinista_core::ProjectDocument::load(input) {
        Ok(project) => project,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(&error).into();
        }
    };
    match project.save(output) {
        Ok(()) => {
            println!("saved: {}", output.display());
            ExitCode::Success.into()
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(&error).into()
        }
    }
}

fn devices() -> i32 {
    let controller = match discover(&sysfs_root(), &dev_root()) {
        Discovery::Ready(device) => {
            println!("controller: MK2 at {} (17cc:1140)", device.path.display());
            println!("input report: 0x01 (25 bytes), pads: 0x20 (65 bytes)");
            ExitCode::Success
        }
        Discovery::PermissionDenied(device) => {
            println!(
                "controller: MK2 at {} is not readable",
                device.path.display()
            );
            println!("install this udev rule:\n{}", udev_block());
            ExitCode::Device
        }
        Discovery::NotFound => {
            println!("controller: no controller found (17cc:1140)");
            print_hidraw_nodes();
            println!("hint: check the cable and port; a charge-only cable or a hub can hide it");
            ExitCode::Success
        }
        Discovery::Malformed { path, detail } => {
            println!(
                "controller: unusable hidraw node {} ({detail})",
                path.display()
            );
            ExitCode::Device
        }
        Discovery::Io { path, detail } => {
            println!("controller: {} ({detail})", path.display());
            ExitCode::Device
        }
    };
    print_audio_devices();
    print_midi_devices();
    controller.into()
}

fn print_audio_devices() {
    let list = machinista_audio::list();
    if list.playback.is_empty() {
        println!("audio playback: none");
    } else {
        for device in &list.playback {
            let marker = if device.is_default { " (default)" } else { "" };
            println!("audio playback: {}{marker}", device.capability_line());
        }
    }
    if list.capture.is_empty() {
        println!("audio capture: none");
    } else {
        for device in &list.capture {
            let marker = if device.is_default { " (default)" } else { "" };
            println!("audio capture: {}{marker}", device.capability_line());
        }
    }
}

fn print_midi_devices() {
    match MidiInput::new("machinista devices") {
        Ok(input) => {
            let names: Vec<String> = port_names(&input)
                .into_iter()
                .map(|(name, _)| name)
                .collect();
            println!("{}", midi::ports_line("inputs", &names));
        }
        Err(error) => println!("midi inputs: unavailable ({error})"),
    }
    match MidiOutput::new("machinista devices") {
        Ok(output) => {
            let names: Vec<String> = output_ports(&output)
                .into_iter()
                .map(|(name, _)| name)
                .collect();
            println!("{}", midi::ports_line("outputs", &names));
        }
        Err(error) => println!("midi outputs: unavailable ({error})"),
    }
}

fn which(binary: &str) -> bool {
    std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).any(|directory| directory.join(binary).is_file()))
        .unwrap_or(false)
}

fn audio_status() -> &'static str {
    let pipewire_socket = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .map(|directory| directory.join("pipewire-0").is_file())
        .unwrap_or(false);
    if pipewire_socket || which("pw-cli") || which("pipewire") {
        "ok pipewire"
    } else if Path::new("/proc/asound/cards").is_file() {
        "ok alsa (/proc/asound)"
    } else {
        "warn neither PipeWire nor ALSA found"
    }
}

fn udev_status() -> &'static str {
    let installed = std::fs::read_dir("/etc/udev/rules.d")
        .map(|entries| {
            entries.flatten().any(|entry| {
                entry.path().extension().is_some_and(|ext| ext == "rules")
                    && std::fs::read_to_string(entry.path())
                        .is_ok_and(|text| text.contains("17cc") && text.contains("1140"))
            })
        })
        .unwrap_or(false);
    if installed {
        "ok rule installed"
    } else {
        "warn rule missing (ticket 0137 documents it)"
    }
}

impl Command {
    fn name(&self) -> &'static str {
        match self {
            Command::Run { .. } => "run",
            Command::Devices => "devices",
            Command::Doctor => "doctor",
            Command::Serve { .. } => "serve",
            Command::Presets => "presets",
            Command::Play { .. } => "play",
            Command::ImportSample { .. } => "import-sample",
            Command::ImportProject { .. } => "import-project",
            Command::SaveProject { .. } => "save-project",
            Command::Probe { .. } => "probe",
        }
    }
}

fn doctor(config_path: &std::path::Path, config: &Config, level: LogLevel, xdg: &Xdg) -> i32 {
    let state = if config_path.is_file() {
        "loaded"
    } else {
        "defaults"
    };
    println!("config: {} ({state})", config_path.display());
    println!("level {level}");
    println!("state: {}", xdg.state_dir().display());
    println!("logs: {}", xdg.log_dir().display());
    println!("cache: {}", xdg.cache_dir().display());
    println!("retry_ms {}", config.controller.retry_ms);
    println!(
        "mk2 brightness {} contrast {}",
        config.controller.mk2.brightness, config.controller.mk2.contrast
    );
    match discover(&sysfs_root(), &dev_root()) {
        Discovery::Ready(device) => println!("hidraw: ok {}", device.path.display()),
        Discovery::PermissionDenied(device) => {
            println!(
                "hidraw: fail {} is not readable; install this udev rule:\n{}",
                device.path.display(),
                udev_block()
            );
        }
        Discovery::NotFound => {
            println!("hidraw: warn no controller found (17cc:1140)");
            print_hidraw_nodes();
        }
        Discovery::Malformed { path, detail } => {
            println!("hidraw: warn {} ({detail})", path.display());
        }
        Discovery::Io { path, detail } => {
            println!("hidraw: fail {} ({detail})", path.display());
        }
    }
    println!("audio: {}", audio_status());
    println!(
        "audio config: rate {} buffer {} gain {:.1} dB device {}",
        config.audio.sample_rate,
        config.audio.buffer_frames,
        config.audio.gain,
        if config.audio.device.is_empty() {
            "default"
        } else {
            &config.audio.device
        }
    );
    match machinista_audio::output_support(&config.audio.device) {
        Some(support) => {
            let ok = support.supports_stereo_f32(config.audio.sample_rate);
            println!(
                "audio output: {} ({} ch, {}-{} Hz, {})",
                support.name,
                support.channels,
                support.min_rate,
                support.max_rate,
                support.sample_formats.join("/")
            );
            println!(
                "audio rate: {} Hz f32 stereo {}",
                config.audio.sample_rate,
                if ok { "ok" } else { "unsupported" }
            );
        }
        None => println!("audio output: none (no playback device reported)"),
    }
    println!("udev: {}", udev_status());
    ExitCode::Success.into()
}

fn probe_not_implemented(surface: &str) -> ExitCode {
    let ticket = match surface {
        "mk3" => "ticket 0134 (protocol 0131)",
        "midi" => "ticket 0135",
        "audio" => "Milestone M1",
        other => {
            println!("probe {other}: expected mk2, mk3, midi or audio");
            return ExitCode::User;
        }
    };
    println!("probe {surface}: not implemented yet ({ticket})");
    ExitCode::User
}

fn print_rows(rows: &[EventRow]) {
    for row in rows {
        println!("{}", row.line());
    }
}

fn probe_mk2(options: ProbeOptions<'_>) -> i32 {
    if let Some(path) = &options.replay {
        return probe_replay(path, &options);
    }
    install_interrupt_handler();
    match discover(&sysfs_root(), &dev_root()) {
        Discovery::Ready(device) => run_live(&device.path, &options),
        Discovery::PermissionDenied(device) => {
            println!(
                "probe mk2: {} is not readable; install this udev rule:\n{}",
                device.path.display(),
                udev_block()
            );
            ExitCode::Device.into()
        }
        Discovery::NotFound => {
            println!("probe mk2: no controller found (17cc:1140); connect the MK2 or use --replay");
            ExitCode::Device.into()
        }
        Discovery::Malformed { path, detail } => {
            println!("probe mk2: unusable node {} ({detail})", path.display());
            ExitCode::Device.into()
        }
        Discovery::Io { path, detail } => {
            println!("probe mk2: {} ({detail})", path.display());
            ExitCode::Device.into()
        }
    }
}

fn probe_replay(path: &Path, options: &ProbeOptions<'_>) -> i32 {
    let rows = match replay::read(path) {
        Ok(rows) => rows,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::User.into();
        }
    };
    if let Some(text) = &options.soak {
        let Ok(duration) = parse_duration(text) else {
            eprintln!("error: {text} is not a soak duration; use 30s, 30m or 1500ms");
            return ExitCode::User.into();
        };
        install_interrupt_handler();
        let mut soak = Soak::new();
        let start = Instant::now();
        while start.elapsed() < duration && !interrupted() {
            soak.events(rows.len());
            std::thread::sleep(Duration::from_millis(50));
        }
        println!("{}", soak.summary(start.elapsed()));
        return ExitCode::Success.into();
    }
    if options.info {
        println!("replay: {} ({} events)", path.display(), rows.len());
        println!("device: MK2 (17cc:1140), input 0x01 (25 bytes), pads 0x20 (65 bytes)");
        return ExitCode::Success.into();
    }
    if options.displays {
        let mut sink = CountTransport;
        match send_test_card(&mut sink) {
            Ok(count) => println!("replay: test card is {count} reports (no output transport)"),
            Err(error) => {
                eprintln!("error: {error}");
                return ExitCode::Internal.into();
            }
        }
        return ExitCode::Success.into();
    }
    if options.leds {
        let mut sink = CountTransport;
        match send_led_walk(&mut sink, Duration::ZERO) {
            Ok(count) => println!("replay: LED walk is {count} reports (no output transport)"),
            Err(error) => {
                eprintln!("error: {error}");
                return ExitCode::Internal.into();
            }
        }
        return ExitCode::Success.into();
    }
    if options.controls {
        print_rows(&rows);
        return ExitCode::Success.into();
    }
    println!("probe mk2: choose --info, --displays, --controls or --leds");
    ExitCode::User.into()
}

fn run_app(xdg: &Xdg, config: &Config, root: Option<&Path>, project: Option<&Path>) -> i32 {
    use machinista_app::controller::{ControllerSession, ControllerState};

    let settings = audio_settings(config, None, None);
    let session = match machinista_app::run::load_run_session(
        config,
        xdg,
        root,
        project,
        settings.sample_rate,
    ) {
        Ok(session) => session,
        Err(error) => {
            eprintln!("error: {error}");
            return match error {
                machinista_app::session::SessionError::Audio(_) => ExitCode::Audio.into(),
                _ => ExitCode::User.into(),
            };
        }
    };
    for warning in &session.warnings {
        eprintln!("warning: {warning}");
    }
    println!("project: {}", session.project.name);
    if session.new_project {
        println!(
            "project source: new (no saved project at {})",
            session.path.display()
        );
    }
    if session.recovered {
        println!("autosave: recovered from {}", session.path.display());
    }
    println!(
        "tempo: {:.2}",
        session.project.tempo.as_f64().unwrap_or(0.0)
    );
    let mode = machinista_app::session::default_mode(&session.project);
    let library = machinista_core::Library::resolve(xdg, config, root);
    let mut state =
        ControllerState::new(session.project.clone(), session.path.clone()).with_library(library);
    state = state.with_warnings(session.warnings.clone());
    if session.recovered {
        state = state.with_recovered();
    } else if session.new_project && state.message.is_empty() {
        state.message = "NEW PROJECT".to_owned();
    }
    let mut controller = ControllerSession::new_with_plan(state, mode, session.plan.clone());
    let mut stream = match StreamHost::start_with_sampler(&settings, session.sampler.clone()) {
        Ok(stream) => stream,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::Audio.into();
        }
    };
    if let Err(error) = stream.set_plan(controller.plan()) {
        eprintln!("error: {error}");
        return ExitCode::Audio.into();
    }
    print_audio_stream(stream.info());
    run_session_loop(&mut stream, &session, config, &mut controller)
}

fn run_session_loop(
    stream: &mut RunningStream,
    session: &machinista_app::session::PlaybackSession,
    config: &Config,
    controller: &mut machinista_app::controller::ControllerSession,
) -> i32 {
    use machinista_app::midi_clock::{ClockIn, ClockInAction, ClockOut};
    use machinista_app::run::{MidiRouter, RawMidi, midi_note_bytes, parse_midi};
    use machinista_core::MidiClockMode;
    use midir::{MidiInput, MidiOutput};
    use std::sync::mpsc;

    install_interrupt_handler();
    let (midi_tx, midi_rx) = mpsc::channel::<RawMidi>();
    let mut midi_input_connection = None;
    match MidiInput::new("machinista run") {
        Ok(input) => {
            let ports: Vec<(String, midir::MidiInputPort)> = input
                .ports()
                .into_iter()
                .map(|port| {
                    let name = input
                        .port_name(&port)
                        .unwrap_or_else(|_| "unknown".to_owned());
                    (name, port)
                })
                .collect();
            if let Some((name, port)) = choose_port(&ports, config.midi.input.as_deref(), "input") {
                let sender = midi_tx.clone();
                match input.connect(
                    &port,
                    "machinista run",
                    move |_timestamp, message, _: &mut ()| {
                        let _ = sender.send(parse_midi(message));
                    },
                    (),
                ) {
                    Ok(connection) => {
                        println!("midi input: {name}");
                        midi_input_connection = Some(connection);
                    }
                    Err(error) => eprintln!("warning: cannot listen on {name}: {error}"),
                }
            } else {
                println!("midi input: none");
            }
        }
        Err(error) => println!("midi input: unavailable ({error})"),
    }
    let mut midi_output = match MidiOutput::new("machinista run") {
        Ok(output) => {
            let ports: Vec<(String, midir::MidiOutputPort)> = output
                .ports()
                .into_iter()
                .map(|port| {
                    let name = output
                        .port_name(&port)
                        .unwrap_or_else(|_| "unknown".to_owned());
                    (name, port)
                })
                .collect();
            if let Some((name, port)) = choose_port(&ports, config.midi.output.as_deref(), "output")
            {
                match output.connect(&port, "machinista run") {
                    Ok(connection) => {
                        println!("midi output: {name}");
                        Some(connection)
                    }
                    Err(error) => {
                        eprintln!("warning: cannot send to {name}: {error}");
                        None
                    }
                }
            } else {
                println!("midi output: none");
                None
            }
        }
        Err(error) => {
            println!("midi output: unavailable ({error})");
            None
        }
    };
    let mut last_group = controller.state().group;
    let mut midi_router =
        MidiRouter::from_project_group(&session.project, config.midi.channel, last_group);
    let loop_start = Instant::now();
    let mut next_display = Instant::now();
    let mut clock_in = ClockIn::default();
    let mut last_clock_bpm: Option<f64> = None;
    let mut clock_out = if config.midi.clock == MidiClockMode::Out {
        Some(ClockOut::new(
            session.project.tempo.as_f64().unwrap_or(120.0),
        ))
    } else {
        None
    };
    let mut supervisor = Supervisor::new(config.controller.retry_ms);
    let mut hid: Option<Mk2Hid> = None;
    let mut decoders = replay::Decoders::new();
    let mut buffer = [0u8; 512];
    let mut next_scan = Instant::now();
    let mut reported_missing = false;
    let mut audio_lost = false;
    while !interrupted() {
        if stream.stats().fatal() {
            audio_lost = true;
            break;
        }
        if Instant::now() >= next_scan && hid.is_none() {
            match discover(&sysfs_root(), &dev_root()) {
                Discovery::Ready(device) => match Mk2Hid::open(&device.path) {
                    Ok(handle) => {
                        supervisor.tick(true);
                        println!("controller: MK2 connected at {}", device.path.display());
                        hid = Some(handle);
                        controller.controller_connected();
                        next_display = Instant::now();
                        reported_missing = false;
                    }
                    Err(error) => {
                        supervisor.tick(false);
                        eprintln!("warning: cannot open {}: {error:?}", device.path.display());
                    }
                },
                Discovery::PermissionDenied(device) => {
                    supervisor.tick(false);
                    if !reported_missing {
                        println!(
                            "controller: {} is not readable; install this udev rule:\n{}",
                            device.path.display(),
                            udev_block()
                        );
                        reported_missing = true;
                    }
                }
                Discovery::NotFound => {
                    supervisor.tick(false);
                    if !reported_missing {
                        println!("controller: no controller found (17cc:1140); waiting");
                        reported_missing = true;
                    }
                }
                Discovery::Malformed { path, detail } => {
                    supervisor.tick(false);
                    if !reported_missing {
                        println!("controller: unusable node {} ({detail})", path.display());
                        reported_missing = true;
                    }
                }
                Discovery::Io { path, detail } => {
                    supervisor.tick(false);
                    if !reported_missing {
                        println!("controller: {} ({detail})", path.display());
                        reported_missing = true;
                    }
                }
            }
            next_scan = Instant::now() + supervisor.retry();
        }
        if let Some(handle) = hid.as_mut() {
            let mut lost = false;
            for _ in 0..64 {
                let elapsed_ns = start_elapsed_ns();
                match handle.read_report(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => {
                        let (_, events) = decoders.decode(&buffer[..count], elapsed_ns);
                        for event in events {
                            if let Err(error) = controller.handle_event(event, stream) {
                                eprintln!("warning: controller input: {error}");
                            }
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        for event in decoders.idle(elapsed_ns) {
                            if let Err(error) = controller.handle_event(event, stream) {
                                eprintln!("warning: controller input: {error}");
                            }
                        }
                        break;
                    }
                    Err(error) => {
                        eprintln!("warning: controller read failed: {error}");
                        lost = true;
                        break;
                    }
                }
            }
            if !lost && Instant::now() >= next_display {
                next_display = Instant::now() + Duration::from_millis(20);
                let now_ms = loop_start.elapsed().as_millis() as u64;
                if let Err(error) = controller.service(stream, handle, now_ms) {
                    eprintln!("warning: controller output failed: {error}");
                    lost = true;
                }
            }
            if controller.state().group != last_group {
                last_group = controller.state().group;
                midi_router = MidiRouter::from_project_group(
                    &session.project,
                    config.midi.channel,
                    last_group,
                );
            }
            if lost {
                println!("controller: disconnected; waiting for it to return");
                if let Err(error) = controller.controller_disconnected(stream) {
                    eprintln!("warning: controller disconnect: {error}");
                }
                hid = None;
                supervisor.tick(false);
                reported_missing = false;
                next_scan = Instant::now();
            }
        }
        // Incoming MIDI notes and clock bytes.
        while let Ok(message) = midi_rx.try_recv() {
            if let RawMidi::Realtime(byte) = message {
                if config.midi.clock == MidiClockMode::In
                    && let Some(action) =
                        clock_in.feed(byte, Instant::now(), stream.info().sample_rate)
                {
                    match action {
                        ClockInAction::Start => {
                            let _ = stream.send(AudioCommand::Restart);
                        }
                        ClockInAction::Continue => {
                            let _ = stream.send(AudioCommand::Play);
                        }
                        ClockInAction::Stop => {
                            let _ = stream.send(AudioCommand::Stop);
                        }
                        ClockInAction::Tick { bpm: Some(bpm) } => {
                            if last_clock_bpm.is_none_or(|old| (old - bpm).abs() > 0.05) {
                                let _ = stream.send(AudioCommand::SetTempo(bpm));
                                last_clock_bpm = Some(bpm);
                                if let Some(clock) = clock_out.as_mut() {
                                    clock.set_tempo(bpm);
                                }
                            }
                        }
                        ClockInAction::Tick { bpm: None } => {}
                    }
                }
                continue;
            }
            if let Some(command) = midi_router.handle(message) {
                let _ = stream.send(command);
            }
        }
        // Sequencer MIDI output to the configured port.
        for note in stream.drain_midi() {
            if let Some(output) = midi_output.as_mut() {
                let _ = output.send(&midi_note_bytes(note));
            }
        }
        // Clock output from transport state.
        if let Some(clock) = clock_out.as_mut() {
            let status = stream.seq_status();
            let bytes = clock.tick(Instant::now(), status.playing, status.tick);
            if !bytes.is_empty()
                && let Some(output) = midi_output.as_mut()
            {
                let _ = output.send(&bytes);
            }
        }
        stream.maintain();
        std::thread::sleep(Duration::from_millis(1));
    }
    drop(midi_input_connection);
    let _ = controller.controller_disconnected(stream);
    let _ = stream.send(AudioCommand::Panic);
    let stats = stream.stats().snapshot();
    let seq = stream.seq_status();
    println!(
        "audio stats: callbacks {} frames {} xruns {} errors {} lost {} peak {:.3} max_peak {:.3}",
        stats.callbacks,
        stats.frames,
        stats.xruns,
        stats.errors,
        stats.fatal,
        stats.peak,
        stats.max_peak
    );
    println!(
        "sequence: tick {:.2} playing {} overflow {} emitted {}",
        seq.tick, seq.playing, seq.overflow, seq.emitted
    );
    if audio_lost {
        ExitCode::Audio.into()
    } else {
        ExitCode::Success.into()
    }
}

fn start_elapsed_ns() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as i64)
        .unwrap_or(0)
}

fn probe_audio(config: &Config, options: &ProbeOptions<'_>) -> i32 {
    let settings = AudioSettings {
        device: options
            .device
            .clone()
            .unwrap_or_else(|| config.audio.device.clone()),
        sample_rate: config.audio.sample_rate,
        buffer_frames: config.audio.buffer_frames,
        gain: options.gain.unwrap_or(config.audio.gain),
    };
    if !settings.gain.is_finite() || !(-60.0..=0.0).contains(&settings.gain) {
        eprintln!("error: --gain must be between -60 and 0 dB");
        return ExitCode::User.into();
    }
    if options.info {
        return match machinista_audio::output_support(&settings.device) {
            Some(support) => {
                println!(
                    "audio output: {} ({} ch, {}-{} Hz, {})",
                    support.name,
                    support.channels,
                    support.min_rate,
                    support.max_rate,
                    support.sample_formats.join("/")
                );
                println!(
                    "audio support: {} Hz stereo f32 {}",
                    settings.sample_rate,
                    if support.supports_stereo_f32(settings.sample_rate) {
                        "ok"
                    } else {
                        "unsupported"
                    }
                );
                ExitCode::Success.into()
            }
            None => {
                println!(
                    "audio: no output device named `{}`; run `machinista devices`",
                    if settings.device.is_empty() {
                        "default"
                    } else {
                        &settings.device
                    }
                );
                ExitCode::Audio.into()
            }
        };
    }
    let (sample, label) = if options.tone {
        (None, None)
    } else {
        match load_pad_sample(options.sample.as_deref(), settings.sample_rate) {
            Ok((sample, label)) => (Some(sample), Some(label)),
            Err((code, message)) => {
                eprintln!("error: {message}");
                return code.into();
            }
        }
    };
    let mut stream = match StreamHost::start_with_sample(&settings, sample.map(Arc::new)) {
        Ok(stream) => stream,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::Audio.into();
        }
    };
    print_audio_stream(stream.info());
    if let Some(label) = label {
        println!("audio sample: {label}");
    }
    install_interrupt_handler();
    if let Some(text) = &options.soak {
        return probe_audio_soak(&mut stream, text);
    }
    if let Err(error) = play_tone(&mut stream, 2.0) {
        eprintln!("error: {error}");
        return ExitCode::Audio.into();
    }
    if options.tone {
        print_audio_stats(&stream);
        return if stream.stats().fatal() {
            ExitCode::Audio.into()
        } else {
            ExitCode::Success.into()
        };
    }
    if let Some(path) = &options.replay {
        return probe_audio_replay(path, &mut stream);
    }
    audio_controller_loop(&mut stream, config, false, true)
}

fn probe_audio_soak(stream: &mut RunningStream, text: &str) -> i32 {
    let duration = match parse_duration(text) {
        Ok(duration) => duration,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::User.into();
        }
    };
    let start = Instant::now();
    let mut warm: Option<machinista_audio::StatsSnapshot> = None;
    let mut last_retrigger = Instant::now();
    let _ = stream.send(AudioCommand::ToneStart { seconds: 0.9 });
    let _ = stream.send(AudioCommand::NoteOn {
        slot: 0,
        velocity: 4_095,
    });
    while start.elapsed() < duration && !interrupted() {
        if stream.stats().fatal() {
            break;
        }
        if last_retrigger.elapsed() >= Duration::from_secs(1) {
            last_retrigger = Instant::now();
            let _ = stream.send(AudioCommand::NoteOff { slot: 0 });
            let _ = stream.send(AudioCommand::NoteOn {
                slot: 0,
                velocity: 4_095,
            });
            let _ = stream.send(AudioCommand::ToneStart { seconds: 0.9 });
        }
        if warm.is_none() && start.elapsed() >= Duration::from_secs(1) {
            warm = Some(stream.stats().snapshot());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = stream.send(AudioCommand::Panic);
    std::thread::sleep(Duration::from_millis(100));
    let stats = stream.stats().snapshot();
    let warm = warm.unwrap_or_default();
    let xruns = stats.xruns.saturating_sub(warm.xruns);
    let errors = stats.errors.saturating_sub(warm.errors);
    println!(
        "audio soak: {:.1}s callbacks={} frames={} xruns={} errors={} lost={} peak_db={:.1} max_peak_db={:.1}",
        start.elapsed().as_secs_f64(),
        stats.callbacks,
        stats.frames,
        xruns,
        errors,
        stats.fatal,
        db(stats.peak),
        db(stats.max_peak),
    );
    if xruns == 0 && errors == 0 && !stats.fatal {
        ExitCode::Success.into()
    } else {
        ExitCode::Audio.into()
    }
}

fn db(value: f32) -> f32 {
    if value > 0.0 {
        20.0 * value.log10()
    } else {
        -120.0
    }
}

fn load_pad_sample(
    path: Option<&Path>,
    rate: u32,
) -> Result<(SampleBuffer, String), (ExitCode, String)> {
    let (sample, label, code) = match path {
        Some(path) => (load_wav(path), path.display().to_string(), ExitCode::User),
        None => (
            bundled_pad1(),
            "assets/audio/pad1-440.wav".to_owned(),
            ExitCode::Internal,
        ),
    };
    let sample = sample.map_err(|error| (code, error.to_string()))?;
    let source_rate = sample.sample_rate();
    let sample = sample
        .resample_to(rate)
        .map_err(|error| (code, error.to_string()))?;
    let frames = sample.frames();
    Ok((
        sample,
        format!("{label} ({source_rate} Hz -> {rate} Hz, {frames} frames)"),
    ))
}

fn play_tone(stream: &mut RunningStream, seconds: f32) -> Result<(), String> {
    stream
        .send(AudioCommand::ToneStart { seconds })
        .map_err(|error| error.to_string())?;
    let start = Instant::now();
    let duration = Duration::from_secs_f32(seconds + 0.1);
    while start.elapsed() < duration && !interrupted() {
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = stream.send(AudioCommand::ToneStop);
    std::thread::sleep(Duration::from_millis(100));
    Ok(())
}

fn probe_audio_replay(path: &Path, stream: &mut RunningStream) -> i32 {
    let rows = match replay::read(path) {
        Ok(rows) => rows,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::User.into();
        }
    };
    let start = Instant::now();
    let base = rows.first().map(|row| row.elapsed_ns).unwrap_or(0);
    let mut shift = false;
    for row in &rows {
        let due = Duration::from_nanos((row.elapsed_ns - base).max(0) as u64);
        while start.elapsed() < due && !interrupted() {
            std::thread::sleep(Duration::from_millis(5));
        }
        if interrupted() {
            break;
        }
        handle_audio_row(stream, row, &mut shift, true);
    }
    let _ = stream.send(AudioCommand::Panic);
    std::thread::sleep(Duration::from_millis(100));
    print_audio_stats(stream);
    if stream.stats().fatal() {
        ExitCode::Audio.into()
    } else {
        ExitCode::Success.into()
    }
}

fn handle_audio_row(stream: &mut RunningStream, row: &EventRow, shift: &mut bool, verbose: bool) {
    match (row.kind, row.control.as_str()) {
        ("pad_on", "PAD_1") => {
            let velocity = row.value.parse::<u16>().unwrap_or(4_095);
            let _ = stream.send(AudioCommand::NoteOn { slot: 0, velocity });
            if verbose {
                println!("audio: pad 1 on ({velocity})");
            }
        }
        ("pad_off", "PAD_1") => {
            let _ = stream.send(AudioCommand::NoteOff { slot: 0 });
            if verbose {
                println!("audio: pad 1 off");
            }
        }
        ("button", "SHIFT") => *shift = row.value != "0",
        ("button", "MUTE") if row.value != "0" && *shift => {
            let _ = stream.send(AudioCommand::Panic);
            println!("audio: panic (Shift+MUTE)");
        }
        _ => {}
    }
}

fn handle_audio_event(
    stream: &mut RunningStream,
    event: ControlEvent,
    shift: &mut bool,
    verbose: bool,
) {
    match event {
        ControlEvent::PadOn { slot: 0, pressure } => {
            let _ = stream.send(AudioCommand::NoteOn {
                slot: 0,
                velocity: pressure,
            });
            if verbose {
                println!("audio: pad 1 on ({pressure})");
            }
        }
        ControlEvent::PadOff { slot: 0, .. } => {
            let _ = stream.send(AudioCommand::NoteOff { slot: 0 });
            if verbose {
                println!("audio: pad 1 off");
            }
        }
        ControlEvent::Button { control, pressed } => match button_name(control) {
            "SHIFT" => *shift = pressed,
            "MUTE" if pressed && *shift => {
                let _ = stream.send(AudioCommand::Panic);
                println!("audio: panic (Shift+MUTE)");
            }
            _ => {}
        },
        _ => {}
    }
}

fn audio_controller_loop(
    stream: &mut RunningStream,
    config: &Config,
    wait: bool,
    verbose: bool,
) -> i32 {
    let mut supervisor = Supervisor::new(config.controller.retry_ms);
    let mut hid: Option<Mk2Hid> = None;
    let mut decoders = replay::Decoders::new();
    let mut buffer = [0u8; 512];
    let mut shift = false;
    let mut next_scan = Instant::now();
    let mut reported = false;
    let start = Instant::now();
    let mut audio_lost = false;
    loop {
        if interrupted() {
            break;
        }
        if stream.stats().fatal() {
            audio_lost = true;
            break;
        }
        if hid.is_none() {
            if Instant::now() < next_scan {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }
            let mut found = false;
            match discover(&sysfs_root(), &dev_root()) {
                Discovery::Ready(device) => {
                    found = true;
                    supervisor.tick(true);
                    match Mk2Hid::open(&device.path) {
                        Ok(handle) => {
                            println!("audio: controller connected at {}", device.path.display());
                            hid = Some(handle);
                        }
                        Err(error) => {
                            eprintln!("warning: cannot open {}: {error:?}", device.path.display());
                        }
                    }
                }
                Discovery::PermissionDenied(device) => {
                    supervisor.tick(false);
                    if !reported {
                        println!(
                            "audio: {} is not readable; install this udev rule:\n{}",
                            device.path.display(),
                            udev_block()
                        );
                        reported = true;
                    }
                }
                Discovery::NotFound => {
                    supervisor.tick(false);
                    if !reported {
                        println!(
                            "audio: no controller found (17cc:1140); connect the MK2 or use --tone"
                        );
                        reported = true;
                    }
                }
                Discovery::Malformed { path, detail } => {
                    supervisor.tick(false);
                    if !reported {
                        println!("audio: unusable node {} ({detail})", path.display());
                        reported = true;
                    }
                }
                Discovery::Io { path, detail } => {
                    supervisor.tick(false);
                    if !reported {
                        println!("audio: {} ({detail})", path.display());
                        reported = true;
                    }
                }
            }
            next_scan = Instant::now() + supervisor.retry();
            if !wait && !found {
                return ExitCode::Success.into();
            }
            continue;
        }

        let mut lost = false;
        let mut idle = false;
        if let Some(handle) = hid.as_mut() {
            for _ in 0..64 {
                let elapsed_ns = start.elapsed().as_nanos() as i64;
                match handle.read_report(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => {
                        let (_, events) = decoders.decode(&buffer[..count], elapsed_ns);
                        for event in events {
                            handle_audio_event(stream, event, &mut shift, verbose);
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        for event in decoders.idle(elapsed_ns) {
                            handle_audio_event(stream, event, &mut shift, verbose);
                        }
                        idle = true;
                        break;
                    }
                    Err(error) => {
                        eprintln!("warning: controller read failed: {error}");
                        lost = true;
                        break;
                    }
                }
            }
        }
        if lost {
            println!("audio: controller disconnected; waiting for it to return");
            hid = None;
            supervisor.tick(false);
            reported = false;
            next_scan = Instant::now();
        }
        if idle {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    let _ = stream.send(AudioCommand::Panic);
    print_audio_stats(stream);
    if audio_lost {
        ExitCode::Audio.into()
    } else {
        ExitCode::Success.into()
    }
}

fn print_audio_stream(info: &StreamInfo) {
    println!("audio device: {}", info.device);
    println!(
        "audio format: {} Hz, {} ch, {}",
        info.sample_rate, info.channels, info.sample_format
    );
    match info.buffer {
        BufferReport::Fixed(frames) => println!("audio buffer: {frames} frames"),
        BufferReport::DeviceDefault => {
            println!("audio buffer: device default (the requested fixed block was refused)")
        }
    }
}

fn print_audio_stats(stream: &machinista_audio::RunningStream) {
    let stats = stream.stats().snapshot();
    println!(
        "audio stats: callbacks {} frames {} xruns {} errors {} lost {} peak {:.3} max_peak {:.3}",
        stats.callbacks,
        stats.frames,
        stats.xruns,
        stats.errors,
        stats.fatal,
        stats.peak,
        stats.max_peak
    );
}

fn run_soak_live(options: &ProbeOptions<'_>, duration: Duration) -> i32 {
    install_interrupt_handler();
    let mut soak = Soak::new();
    let mut supervisor = Supervisor::new(options.config.controller.retry_ms);
    let mut hid: Option<Mk2Hid> = None;
    let mut decoders = replay::Decoders::new();
    let mut buffer = [0u8; 512];
    let start = Instant::now();
    while start.elapsed() < duration && !interrupted() {
        let present = match discover(&sysfs_root(), &dev_root()) {
            Discovery::Ready(device) => {
                if supervisor.tick(true) == Action::Connected {
                    soak.reconnect();
                    match Mk2Hid::open(&device.path) {
                        Ok(handle) => hid = Some(handle),
                        Err(error) => {
                            eprintln!("warning: cannot open {}: {error:?}", device.path.display());
                            hid = None;
                        }
                    }
                }
                true
            }
            _ => {
                if supervisor.tick(false) == Action::Disconnected {
                    hid = None;
                }
                false
            }
        };
        if present && let Some(handle) = hid.as_mut() {
            for _ in 0..64 {
                let elapsed_ns = start.elapsed().as_nanos() as i64;
                match handle.read_report(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => {
                        let (_, events) = decoders.decode(&buffer[..count], elapsed_ns);
                        soak.events(events.len());
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(_) => {
                        soak.write_error();
                        hid = None;
                        break;
                    }
                }
            }
        }
        std::thread::sleep(supervisor.retry());
    }
    println!("{}", soak.summary(start.elapsed()));
    ExitCode::Success.into()
}

fn run_live(path: &Path, options: &ProbeOptions<'_>) -> i32 {
    if let Some(text) = &options.soak {
        return match parse_duration(text) {
            Ok(duration) => run_soak_live(options, duration),
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::User.into()
            }
        };
    }
    let mut hid = match Mk2Hid::open(path) {
        Ok(hid) => hid,
        Err(Discovery::PermissionDenied(_)) => {
            println!(
                "probe mk2: {path:?} is not readable; install this udev rule:\n{}",
                udev_block()
            );
            return ExitCode::Device.into();
        }
        Err(Discovery::Io { detail, .. }) => {
            println!("probe mk2: cannot open {} ({detail})", path.display());
            return ExitCode::Device.into();
        }
        Err(_) => return ExitCode::Device.into(),
    };

    if options.info {
        println!("device: MK2 at {}", path.display());
        println!("usb: 17cc:1140");
        println!("input report: 0x01 (25 bytes), pads: 0x20 (65 bytes)");
        println!("display: 0xe0/0xe1 (265 bytes x 8), LEDs: 0x82/0x81/0x80");
        println!("open: read-write, non-blocking");
        return ExitCode::Success.into();
    }

    if options.displays {
        let settings = DisplaySettings::new(
            options.config.controller.mk2.brightness,
            options.config.controller.mk2.contrast,
        );
        match settings {
            Ok(settings) => match configure_displays(&mut hid, &settings) {
                Ok(applied) => println!(
                    "settings: brightness {} contrast {} (read back)",
                    applied.brightness(),
                    applied.contrast()
                ),
                Err(error) => println!("settings: {error}"),
            },
            Err(error) => println!("settings: {error}"),
        }
        match send_test_card(&mut hid) {
            Ok(count) => println!("test card: {count} reports sent to both displays"),
            Err(error) => {
                eprintln!("error: {error}");
                return ExitCode::Device.into();
            }
        }
        println!("the screens keep the last frame; the device owns the image until the next write");
        return ExitCode::Success.into();
    }

    if options.leds {
        match send_led_walk(&mut hid, Duration::from_millis(150)) {
            Ok(count) => println!("LED walk: {count} reports, every named light once"),
            Err(error) => {
                eprintln!("error: {error}");
                return ExitCode::Device.into();
            }
        }
        return ExitCode::Success.into();
    }

    if options.controls {
        let mut capture = match &options.capture {
            Some(file) => match replay::Capture::open(file) {
                Ok(capture) => Some(capture),
                Err(error) => {
                    eprintln!("error: {error}");
                    return ExitCode::User.into();
                }
            },
            None => None,
        };
        let mut decoders = replay::Decoders::new();
        let mut buffer = [0u8; 512];
        let start = Instant::now();
        while !interrupted() {
            let elapsed_ns = start.elapsed().as_nanos() as i64;
            match hid.read_report(&mut buffer) {
                Ok(count) if count > 0 => {
                    let report = &buffer[..count];
                    if let Some(capture) = capture.as_mut() {
                        let _ = capture.report(elapsed_ns, report);
                    }
                    let (_, events) = decoders.decode(report, elapsed_ns);
                    for event in &events {
                        if let Some(row) = machinista_app::probe::row(event, elapsed_ns) {
                            println!("{}", row.line());
                        }
                    }
                }
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    for event in decoders.idle(elapsed_ns) {
                        if let Some(row) = machinista_app::probe::row(&event, elapsed_ns) {
                            println!("{}", row.line());
                        }
                    }
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(error) => {
                    eprintln!("error: {error}");
                    return ExitCode::Device.into();
                }
            }
        }
        println!("stopped");
        return ExitCode::Success.into();
    }

    println!("probe mk2: choose --info, --displays, --controls or --leds");
    ExitCode::User.into()
}

#[derive(Default)]
struct CountTransport;

impl OutputTransport for CountTransport {
    fn write_report(&mut self, _report: &[u8]) -> Result<(), String> {
        Ok(())
    }
}

fn probe_mk3(options: ProbeOptions<'_>) -> i32 {
    if options.replay.is_some() {
        println!("probe mk3: replay is not implemented for MK3; use --info or --frames");
        return ExitCode::User.into();
    }
    match discover_mk3(&sysfs_root(), &dev_root()) {
        Mk3Discovery::Ready(device) => {
            if options.info {
                println!(
                    "device: {} at {} (17cc:{:04x})",
                    if device.product == 0x1820 {
                        "Maschine+"
                    } else {
                        "MK3"
                    },
                    device.path.display(),
                    device.product
                );
                println!("hidraw: input and LEDs");
                println!(
                    "display: interface {} (bulk endpoint 4)",
                    display_interface(device.product).unwrap_or(-1)
                );
                println!("input report: 0x01 (42 bytes), pads: 0x02 (64 bytes)");
                println!("display: 0x84 (480x272 RGB565, full frame only)");
                println!("open: hidraw read-write, display on libusb");
                return ExitCode::Success.into();
            }
            if options.frames {
                let mut display = match Mk3Display::open(device.product) {
                    Ok(display) => display,
                    Err(error) => {
                        println!(
                            "probe mk3: no MK3 found on the display interface ({error}); supported ids 17cc:1600 and 17cc:1820"
                        );
                        return ExitCode::Device.into();
                    }
                };
                return match send_mk3_test_frames(&mut display) {
                    Ok(count) => {
                        println!(
                            "frames: {count} full-frame packets on interface {} endpoint 4",
                            display.interface()
                        );
                        ExitCode::Success.into()
                    }
                    Err(error) => {
                        eprintln!("error: {error}");
                        ExitCode::Device.into()
                    }
                };
            }
            println!("probe mk3: choose --info or --frames");
            ExitCode::User.into()
        }
        Mk3Discovery::NotFound => {
            println!("probe mk3: no MK3 found (17cc:1600 or 17cc:1820)");
            ExitCode::Device.into()
        }
    }
}

fn port_names(input: &MidiInput) -> Vec<(String, midir::MidiInputPort)> {
    input
        .ports()
        .into_iter()
        .map(|port| {
            let name = input
                .port_name(&port)
                .unwrap_or_else(|_| "unknown".to_owned());
            (name, port)
        })
        .collect()
}

fn output_ports(output: &MidiOutput) -> Vec<(String, midir::MidiOutputPort)> {
    output
        .ports()
        .into_iter()
        .map(|port| {
            let name = output
                .port_name(&port)
                .unwrap_or_else(|_| "unknown".to_owned());
            (name, port)
        })
        .collect()
}

fn probe_midi(config: &Config, list_only: bool) -> i32 {
    let input = MidiInput::new("machinista probe");
    let output = MidiOutput::new("machinista probe");
    let inputs = match &input {
        Ok(input) => port_names(input),
        Err(_) => Vec::new(),
    };
    let outputs = match &output {
        Ok(output) => output_ports(output),
        Err(_) => Vec::new(),
    };
    match &input {
        Ok(_) => {
            let names: Vec<String> = inputs.iter().map(|(name, _)| name.clone()).collect();
            println!(
                "{}",
                machinista_app::probe::midi::ports_line("inputs", &names)
            );
        }
        Err(error) => println!("midi inputs: unavailable ({error})"),
    }
    match &output {
        Ok(_) => {
            let names: Vec<String> = outputs.iter().map(|(name, _)| name.clone()).collect();
            println!(
                "{}",
                machinista_app::probe::midi::ports_line("outputs", &names)
            );
        }
        Err(error) => println!("midi outputs: unavailable ({error})"),
    }

    if list_only {
        return ExitCode::Success.into();
    }
    let input = match input {
        Ok(input) => input,
        Err(error) => {
            eprintln!("error: cannot start MIDI input: {error}");
            return ExitCode::Device.into();
        }
    };
    let output = match output {
        Ok(output) => output,
        Err(error) => {
            eprintln!("error: cannot start MIDI output: {error}");
            return ExitCode::Device.into();
        }
    };
    let Some((input_name, input_port)) =
        choose_port(&inputs, config.midi.input.as_deref(), "input")
    else {
        println!("midi: no MIDI ports found; connect a keyboard");
        return ExitCode::Success.into();
    };

    if let Some((output_name, output_port)) =
        choose_port(&outputs, config.midi.output.as_deref(), "output")
    {
        match output.connect(&output_port, "machinista probe") {
            Ok(mut connection) => {
                let _ = connection.send(&[0x90, 60, 100]);
                std::thread::sleep(Duration::from_millis(120));
                let _ = connection.send(&[0x80, 60, 0]);
                println!("midi: sent C4 note on/off to {output_name}");
                connection.close();
            }
            Err(error) => println!("midi: cannot send to {output_name}: {error}"),
        }
    }

    install_interrupt_handler();
    let mut parser = machinista_app::probe::midi::MidiParser::new();
    let connection = match input.connect(
        &input_port,
        "machinista probe",
        move |_timestamp, message, _: &mut ()| {
            for event in parser.push(message) {
                println!("{}", machinista_app::probe::midi::line(&event));
            }
        },
        (),
    ) {
        Ok(connection) => connection,
        Err(error) => {
            eprintln!("error: cannot listen on {input_name}: {error}");
            return ExitCode::Device.into();
        }
    };
    println!("midi: listening on {input_name} (Ctrl-C to stop)");
    while !interrupted() {
        std::thread::sleep(Duration::from_millis(100));
    }
    connection.close();
    println!("stopped");
    ExitCode::Success.into()
}

fn choose_port<T>(
    ports: &[(String, T)],
    wanted: Option<&str>,
    direction: &str,
) -> Option<(String, T)>
where
    T: Clone,
{
    if let Some(wanted) = wanted {
        if let Some((name, port)) = ports.iter().find(|(name, _)| name == wanted) {
            return Some((name.clone(), port.clone()));
        }
        if !ports.is_empty() {
            println!("midi: configured {direction} `{wanted}` not found; using the first port");
        }
    }
    ports
        .first()
        .map(|(name, port)| (name.clone(), port.clone()))
}
