//! Replay transport: recorded sessions and raw-report captures feed the same event log.
//!
//! Two shapes are accepted (ticket 0133):
//! - a JSON object with an `events` array in the simulator shape (`tools/mk2_sim.py:34`),
//! - JSONL raw reports `{"elapsed_ns": N, "hex": "..."}`, the shape `mk2_monitor --replay` reads,
//!   decoded here with the Rust decoders.

use std::io::ErrorKind;
use std::path::Path;

use machinista_controller::ControlEvent;
use machinista_controller::mk2::input::Mk2InputDecoder;
use machinista_controller::mk2::pads::Mk2PadDecoder;
use serde_json::Value;

use super::EventRow;

/// Why a replay file could not be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayError {
    Io(String),
    Format(String),
}

impl std::fmt::Display for ReplayError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReplayError::Io(message) => write!(formatter, "cannot read replay: {message}"),
            ReplayError::Format(message) => write!(formatter, "invalid replay: {message}"),
        }
    }
}

impl std::error::Error for ReplayError {}

fn hex(text: &str) -> Result<Vec<u8>, ReplayError> {
    if !text.len().is_multiple_of(2) {
        return Err(ReplayError::Format(format!("odd hex length {text:?}")));
    }
    (0..text.len())
        .step_by(2)
        .map(|index| {
            u8::from_str_radix(&text[index..index + 2], 16)
                .map_err(|error| ReplayError::Format(format!("bad hex at {index}: {error}")))
        })
        .collect()
}

fn encoder_name(index: i64) -> String {
    if index == 0 {
        "MASTER".to_owned()
    } else {
        format!("KNOB {index}")
    }
}

fn recorded_row(event: &Value) -> Option<EventRow> {
    let elapsed_ns = event["elapsed_ns"].as_i64().unwrap_or(0);
    let kind = event["kind"].as_str()?;
    let value = event["value"].as_i64().unwrap_or(0);
    let control = match kind {
        "encoder" => encoder_name(event["raw_control"].as_i64().unwrap_or(0)),
        "strip" => "STRIP".to_owned(),
        "pedal" => format!("PEDAL {}", event["raw_control"].as_i64().unwrap_or(0)),
        _ => event["name"].as_str().unwrap_or("-").to_owned(),
    };
    let kind = match kind {
        "button" => "button",
        "encoder" => "encoder",
        "pad_on" => "pad_on",
        "pad_off" => "pad_off",
        "pad_pressure" => "pad_pressure",
        "pad_contact" => "pad_contact",
        "pad_contact_off" => "pad_contact_off",
        "strip" => "strip",
        "pedal" => "pedal",
        _ => return None,
    };
    Some(EventRow {
        elapsed_ns,
        kind,
        control,
        value: value.to_string(),
    })
}

/// Read a replay file into event rows.
pub fn read(path: &Path) -> Result<Vec<EventRow>, ReplayError> {
    let text = std::fs::read_to_string(path).map_err(|error| {
        if error.kind() == ErrorKind::NotFound {
            ReplayError::Io(format!("{}: file not found", path.display()))
        } else {
            ReplayError::Io(format!("{}: {error}", path.display()))
        }
    })?;
    if let Ok(value) = serde_json::from_str::<Value>(&text)
        && let Some(events) = value.get("events").and_then(Value::as_array)
    {
        return Ok(events.iter().filter_map(recorded_row).collect());
    }

    let mut input = Mk2InputDecoder::new();
    let mut pads = Mk2PadDecoder::new();
    let mut rows = Vec::new();
    for (number, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let value: Value = serde_json::from_str(line)
            .map_err(|error| ReplayError::Format(format!("line {}: {error}", number + 1)))?;
        let elapsed_ns = value["elapsed_ns"].as_i64().ok_or_else(|| {
            ReplayError::Format(format!("line {}: missing elapsed_ns", number + 1))
        })?;
        let report = hex(value["hex"]
            .as_str()
            .ok_or_else(|| ReplayError::Format(format!("line {}: missing hex", number + 1)))?)?;
        let mut events = Vec::new();
        if report.first() == Some(&0x01) {
            input.decode(&report, &mut events);
        } else if report.first() == Some(&0x20) {
            pads.decode(&report, elapsed_ns, &mut events);
        } else {
            continue;
        }
        for event in events {
            if let Some(row) = super::row(&event, elapsed_ns) {
                rows.push(row);
            }
        }
    }
    Ok(rows)
}

/// A capture sink: one JSONL line per raw report, no personal data.
pub struct Capture {
    file: std::fs::File,
}

impl Capture {
    /// Create or append to a capture file.
    pub fn open(path: &Path) -> Result<Capture, ReplayError> {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|error| ReplayError::Io(format!("{}: {error}", path.display())))?;
        Ok(Capture { file })
    }

    /// Write one raw report with its monotonic timestamp.
    pub fn report(&mut self, elapsed_ns: i64, report: &[u8]) -> Result<(), ReplayError> {
        use std::io::Write;
        let hex: String = report.iter().map(|byte| format!("{byte:02x}")).collect();
        let line = format!("{{\"elapsed_ns\":{elapsed_ns},\"hex\":\"{hex}\"}}\n");
        self.file
            .write_all(line.as_bytes())
            .map_err(|error| ReplayError::Io(error.to_string()))
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        use std::io::Write;
        let _ = self.file.flush();
    }
}

/// Decoder pair used by the live control loop.
#[derive(Debug, Default)]
pub struct Decoders {
    input: Mk2InputDecoder,
    pads: Mk2PadDecoder,
}

impl Decoders {
    /// A fresh pair with no baseline.
    pub fn new() -> Decoders {
        Decoders::default()
    }

    /// Decode one raw report into events, or `false` for an unknown report.
    pub fn decode(&mut self, report: &[u8], elapsed_ns: i64) -> (bool, Vec<ControlEvent>) {
        let mut events = Vec::new();
        let known = match report.first() {
            Some(0x01) => self.input.decode(report, &mut events),
            Some(0x20) => self.pads.decode(report, elapsed_ns, &mut events),
            _ => false,
        };
        (known, events)
    }

    /// Run the pad release timer when no report arrived.
    pub fn idle(&mut self, elapsed_ns: i64) -> Vec<ControlEvent> {
        let mut events = Vec::new();
        self.pads.flush(elapsed_ns, &mut events);
        events
    }
}
