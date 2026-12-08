//! The probe console wiring: transports, the test card, the LED walk and the event log.
//!
//! The native probe is the demoable Milestone 0 surface (ticket 0133). Everything here is behind
//! [`OutputTransport`] so a fake transport can assert the exact report sequence.

pub mod midi;
pub mod replay;
pub mod session;

use std::time::Duration;

use machinista_controller::ControlEvent;
use machinista_controller::mk2::display::{Mk2DisplayEncoder, test_card};
use machinista_controller::mk2::input::button_name;
use machinista_controller::mk2::leds::test_pattern;
use machinista_controller::mk2::pads::PAD_SLOTS;

/// Where output reports go: the real hidraw node or a test fake.
pub trait OutputTransport {
    /// Write one 265/57/49/32-byte report.
    fn write_report(&mut self, report: &[u8]) -> Result<(), String>;
}

impl OutputTransport for machinista_controller::mk2::open::Mk2Hid {
    fn write_report(&mut self, report: &[u8]) -> Result<(), String> {
        machinista_controller::mk2::open::Mk2Hid::write_report(self, report)
            .map_err(|error| error.to_string())
    }
}

/// Send the test card to both displays; returns the report count.
pub fn send_test_card(transport: &mut impl OutputTransport) -> Result<usize, String> {
    let frame = test_card();
    let mut encoder = Mk2DisplayEncoder::new();
    let mut sent = 0;
    for display in 0..2 {
        let reports = encoder
            .encode(&frame, display)
            .ok_or_else(|| format!("cannot encode display {display}"))?;
        for report in reports {
            transport.write_report(&report)?;
            sent += 1;
        }
    }
    Ok(sent)
}

/// Walk every named light once. `delay` spaces the steps on real hardware; tests pass zero.
pub fn send_led_walk(
    transport: &mut impl OutputTransport,
    delay: Duration,
) -> Result<usize, String> {
    let mut sent = 0;
    for state in test_pattern() {
        let (mono, group, pad) = state.reports();
        transport.write_report(&mono)?;
        transport.write_report(&group)?;
        transport.write_report(&pad)?;
        sent += 3;
        if !delay.is_zero() {
            std::thread::sleep(delay);
        }
    }
    Ok(sent)
}

/// Where MK3 display packets go: libusb in production, a fake in tests.
pub trait BulkSink {
    fn send(&mut self, packet: &[u8]) -> Result<(), String>;
}

/// Send the two full-frame test-card packets; returns the count.
pub fn send_mk3_test_frames(sink: &mut impl BulkSink) -> Result<usize, String> {
    let frames = machinista_controller::mk3::display::test_card_frames()
        .map_err(|error| error.to_string())?;
    for frame in &frames {
        sink.send(frame)?;
    }
    Ok(frames.len())
}

impl BulkSink for machinista_controller::mk3::open::Mk3Display {
    fn send(&mut self, packet: &[u8]) -> Result<(), String> {
        machinista_controller::mk3::open::Mk3Display::send(self, packet)
            .map_err(|error| error.to_string())
    }
}

/// One event-log row: time, kind, control, value (the probe console's fixed columns).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventRow {
    pub elapsed_ns: i64,
    pub kind: &'static str,
    pub control: String,
    pub value: String,
}

impl EventRow {
    /// The probe console's line format.
    pub fn line(&self) -> String {
        format!(
            "{:>10.3}s {:<12} {:<14} {}",
            self.elapsed_ns as f64 / 1_000_000_000.0,
            self.kind,
            self.control,
            self.value
        )
    }
}

fn pad_name(slot: u8) -> String {
    format!("PAD_{}", u16::from(slot) + 1)
}

/// Turn a decoded event into a log row at `elapsed_ns`.
pub fn row(event: &ControlEvent, elapsed_ns: i64) -> Option<EventRow> {
    let (kind, control, value) = match *event {
        ControlEvent::Button { control, pressed } => (
            "button",
            button_name(control).to_owned(),
            if pressed {
                "1".to_owned()
            } else {
                "0".to_owned()
            },
        ),
        ControlEvent::Encoder { index, delta } => (
            "encoder",
            if index == 0 {
                "MASTER".to_owned()
            } else {
                format!("KNOB {index}")
            },
            delta.to_string(),
        ),
        ControlEvent::PadOn { slot, pressure } => ("pad_on", pad_name(slot), pressure.to_string()),
        ControlEvent::PadPressure { slot, pressure } => {
            ("pad_pressure", pad_name(slot), pressure.to_string())
        }
        ControlEvent::PadOff { slot, peak } => ("pad_off", pad_name(slot), peak.to_string()),
        ControlEvent::Strip { value } => ("strip", "STRIP".to_owned(), value.to_string()),
        ControlEvent::Pedal { index, value } => {
            ("pedal", format!("PEDAL {index}"), value.to_string())
        }
        ControlEvent::Disconnected => ("disconnected", "-".to_owned(), "0".to_owned()),
        _ => return None,
    };
    Some(EventRow {
        elapsed_ns,
        kind,
        control,
        value,
    })
}

/// The slot order, for the probe help and the LED legend.
pub fn slot_names() -> Vec<String> {
    PAD_SLOTS.iter().map(|slot| pad_name(*slot)).collect()
}
