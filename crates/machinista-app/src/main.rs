//! The `machinista` binary. This ticket wires configuration, logging and the CLI; the controller
//! probe (tickets 0132-0134) and the audio engine (Milestone 1) land in their own tickets.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use clap::{Parser, Subcommand};
use machinista_app::probe::{
    EventRow, OutputTransport, replay, send_led_walk, send_mk3_test_frames, send_test_card,
    session::{Action, Soak, Supervisor, parse_duration},
};
use machinista_controller::mk2::open::{
    DEV_ROOT, Discovery, Mk2Hid, SYSFS_CLASS_HIDRAW, UDEV_RELOAD, discover, hidraw_nodes, udev_rule,
};
use machinista_controller::mk2::settings::{DisplaySettings, configure_displays};
use machinista_controller::mk3::open::{
    Mk3Discovery, Mk3Display, discover as discover_mk3, display_interface,
};
use machinista_core::{Config, ExitCode, LogLevel, VERSION, Xdg, init_logging};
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
    /// Log level: error, warn, info, debug or trace.
    #[arg(long, global = true, value_name = "LEVEL")]
    log_level: Option<LogLevel>,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Start the application (audio and the song model arrive in later milestones).
    Run,
    /// List the controller and MIDI devices.
    Devices,
    /// Check the configuration paths and the log location.
    Doctor,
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
    let action = cli.command.unwrap_or(Command::Run);
    tracing::info!(
        command = action.name(),
        config = %config_path.display(),
        level = %level,
        "machinista"
    );
    match action {
        Command::Run => {
            println!(
                "machinista {VERSION}: the controller app starts in Milestone 1 (see docs/oracle.md)"
            );
            ExitCode::Success.into()
        }
        Command::Devices => devices(),
        Command::Doctor => doctor(&config_path, &config, level, &xdg),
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
        } => {
            if surface == "midi" {
                return probe_midi(&config, list);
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

fn devices() -> i32 {
    match discover(&sysfs_root(), &dev_root()) {
        Discovery::Ready(device) => {
            println!("controller: MK2 at {} (17cc:1140)", device.path.display());
            println!("input report: 0x01 (25 bytes), pads: 0x20 (65 bytes)");
            ExitCode::Success.into()
        }
        Discovery::PermissionDenied(device) => {
            println!(
                "controller: MK2 at {} is not readable",
                device.path.display()
            );
            println!("install this udev rule:\n{}", udev_block());
            ExitCode::Device.into()
        }
        Discovery::NotFound => {
            println!("controller: no controller found (17cc:1140)");
            print_hidraw_nodes();
            println!("hint: check the cable and port; a charge-only cable or a hub can hide it");
            ExitCode::Success.into()
        }
        Discovery::Malformed { path, detail } => {
            println!(
                "controller: unusable hidraw node {} ({detail})",
                path.display()
            );
            ExitCode::Device.into()
        }
        Discovery::Io { path, detail } => {
            println!("controller: {} ({detail})", path.display());
            ExitCode::Device.into()
        }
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
            Command::Run => "run",
            Command::Devices => "devices",
            Command::Doctor => "doctor",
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
    let input = match MidiInput::new("machinista probe") {
        Ok(input) => input,
        Err(error) => {
            eprintln!("error: cannot start MIDI input: {error}");
            return ExitCode::Device.into();
        }
    };
    let output = match MidiOutput::new("machinista probe") {
        Ok(output) => output,
        Err(error) => {
            eprintln!("error: cannot start MIDI output: {error}");
            return ExitCode::Device.into();
        }
    };
    let inputs = port_names(&input);
    let outputs = output_ports(&output);
    let input_names: Vec<String> = inputs.iter().map(|(name, _)| name.clone()).collect();
    let output_names: Vec<String> = outputs.iter().map(|(name, _)| name.clone()).collect();
    println!(
        "{}",
        machinista_app::probe::midi::ports_line("inputs", &input_names)
    );
    println!(
        "{}",
        machinista_app::probe::midi::ports_line("outputs", &output_names)
    );

    if list_only {
        return ExitCode::Success.into();
    }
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
