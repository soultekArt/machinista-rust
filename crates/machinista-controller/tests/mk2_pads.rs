//! MK2 `0x20` pad decoding and pressure logic (ticket 0128).
//!
//! Constants: `src/controller/mikro_mk1.cpp:8` (8 ms release, 25 ms retrigger guard), `:20`
//! (sensitivity threshold), `:57` (pad report layout), `:44` (slot order). Golden bytes from
//! `fixtures/mk2/pads-0x20.json`.

use machinista_controller::ControlEvent;
use machinista_controller::mk2::pads::{Mk2PadDecoder, PAD_SLOTS, pad_slot, threshold};
use machinista_testkit::{fixture_json, hex};

const MS: i64 = 1_000_000;

fn report(pressures: &[(u8, u16)]) -> Vec<u8> {
    let mut bytes = vec![0u8; 65];
    bytes[0] = 0x20;
    for scan in 0..2 {
        for channel in 0..16u8 {
            let value = pressures
                .iter()
                .find(|(slot, _)| *slot == channel)
                .map(|(_, value)| *value)
                .unwrap_or(0)
                & 0x0fff;
            let offset = 1 + scan * 32 + usize::from(channel) * 2;
            bytes[offset] = (value & 0xff) as u8;
            bytes[offset + 1] = (channel << 4) | ((value >> 8) as u8 & 0x0f);
        }
    }
    bytes
}

fn rows(events: &[ControlEvent]) -> Vec<(String, i64, i64)> {
    events
        .iter()
        .map(|event| match *event {
            ControlEvent::PadOn { slot, pressure } => {
                ("pad_on".to_owned(), i64::from(slot), i64::from(pressure))
            }
            ControlEvent::PadPressure { slot, pressure } => (
                "pad_pressure".to_owned(),
                i64::from(slot),
                i64::from(pressure),
            ),
            ControlEvent::PadOff { slot, peak } => {
                ("pad_off".to_owned(), i64::from(slot), i64::from(peak))
            }
            other => panic!("unexpected pad event: {other:?}"),
        })
        .collect()
}

fn expected(events: &serde_json::Value) -> Vec<(String, i64, i64)> {
    events
        .as_array()
        .expect("event array")
        .iter()
        .map(|event| {
            let kind = event["kind"].as_str().expect("kind");
            let control = if kind.starts_with("pad") {
                // The fixture names the physical pad; the decoder reports the slot.
                let name = event["name"].as_str().expect("pad name");
                name.trim_start_matches("PAD_")
                    .parse::<i64>()
                    .expect("pad number")
                    - 1
            } else {
                event["raw_control"].as_i64().expect("control")
            };
            (
                kind.to_owned(),
                control,
                event["value"].as_i64().expect("value"),
            )
        })
        .collect()
}

#[test]
fn the_oracle_pad_fixture_replays_exactly() {
    let fixture = fixture_json("mk2/pads-0x20.json");
    let mut decoder = Mk2PadDecoder::new();
    for step in fixture["steps"].as_array().expect("steps") {
        let bytes = hex(step["report"].as_str().expect("report"));
        let timestamp = step["elapsed_ms"].as_i64().expect("ms") * MS;
        let mut events = Vec::new();
        assert!(decoder.decode(&bytes, timestamp, &mut events));
        assert_eq!(rows(&events), expected(&step["events"]), "step {step}");
    }
}

#[test]
fn the_slot_order_is_the_physical_pad_order() {
    assert_eq!(
        PAD_SLOTS,
        [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3]
    );
    for channel in 0..16u8 {
        assert_eq!(pad_slot(channel), PAD_SLOTS[usize::from(channel)]);
    }
    assert_eq!(pad_slot(12), 0, "raw channel 12 is PAD_1");
    assert_eq!(pad_slot(15), 3, "raw channel 15 is PAD_4");
}

#[test]
fn a_release_needs_eight_milliseconds_before_pad_off() {
    let mut decoder = Mk2PadDecoder::new();
    let mut events = Vec::new();
    decoder.decode(&report(&[(12, 0)]), 0, &mut events);
    decoder.decode(&report(&[(12, 900)]), 10 * MS, &mut events);
    assert_eq!(rows(&events), vec![("pad_on".to_owned(), 0, 900)]);
    events.clear();
    decoder.decode(&report(&[(12, 0)]), 100 * MS, &mut events);
    decoder.flush(107 * MS, &mut events);
    assert!(events.is_empty(), "7 ms is not a release");
    decoder.flush(108 * MS, &mut events);
    assert_eq!(rows(&events), vec![("pad_off".to_owned(), 0, 900)]);
}

#[test]
fn the_retrigger_guard_swallows_a_rebound_inside_25_ms() {
    let mut decoder = Mk2PadDecoder::new();
    let mut events = Vec::new();
    decoder.decode(&report(&[]), 0, &mut events);
    decoder.decode(&report(&[(12, 900)]), 10 * MS, &mut events);
    decoder.decode(&report(&[]), 15 * MS, &mut events);
    decoder.flush(23 * MS, &mut events);
    assert_eq!(
        rows(&events),
        vec![
            ("pad_on".to_owned(), 0, 900),
            ("pad_off".to_owned(), 0, 900)
        ]
    );
    events.clear();
    // 20 ms after the attack: a complete contact is blocked, not queued.
    decoder.decode(&report(&[(12, 900)]), 30 * MS, &mut events);
    assert!(events.is_empty(), "{events:?}");
    // A different pad is independent.
    decoder.decode(&report(&[(12, 0), (15, 900)]), 30 * MS, &mut events);
    assert_eq!(rows(&events), vec![("pad_on".to_owned(), 3, 900)]);
}

#[test]
fn the_peak_is_held_across_a_softening_press() {
    let mut decoder = Mk2PadDecoder::new();
    let mut events = Vec::new();
    decoder.decode(&report(&[]), 0, &mut events);
    decoder.decode(&report(&[(12, 400)]), MS, &mut events);
    decoder.decode(&report(&[(12, 900)]), 2 * MS, &mut events);
    decoder.decode(&report(&[(12, 500)]), 3 * MS, &mut events);
    events.clear();
    decoder.decode(&report(&[(12, 0)]), 4 * MS, &mut events);
    decoder.flush(12 * MS, &mut events);
    assert_eq!(rows(&events), vec![("pad_off".to_owned(), 0, 900)]);
}

#[test]
fn a_strong_pad_suppresses_a_weak_coupled_channel() {
    // The chassis filter is the Mikro MK2 path; the Maschine MK2 decoder is built without it.
    let mut decoder = Mk2PadDecoder::with_chassis_filter();
    let mut events = Vec::new();
    decoder.decode(&report(&[]), 0, &mut events);
    decoder.decode(&report(&[(12, 2000)]), MS, &mut events);
    events.clear();
    // 600 counts is above the 60-count contact floor but under the 35% cross-talk floor (700).
    decoder.decode(&report(&[(12, 2000), (15, 600)]), 2 * MS, &mut events);
    assert!(
        rows(&events).iter().all(|row| row.1 != 3),
        "coupled pad slipped through: {events:?}"
    );
}

#[test]
fn the_second_scan_cannot_double_report_one_press() {
    let mut decoder = Mk2PadDecoder::new();
    let mut events = Vec::new();
    decoder.decode(&report(&[]), 0, &mut events);
    decoder.decode(&report(&[(12, 900)]), MS, &mut events);
    assert_eq!(rows(&events), vec![("pad_on".to_owned(), 0, 900)]);
    assert_eq!(events.len(), 1);
}

#[test]
fn sensitivity_maps_to_the_documented_thresholds() {
    assert_eq!(threshold(25, 100), 1600);
    assert_eq!(threshold(100, 100), 100);
    assert_eq!(threshold(200, 100), 61, "the 61-count floor wins");
    assert_eq!(threshold(100, 160), 160);
}

#[test]
fn malformed_and_idle_reports_emit_nothing() {
    let mut decoder = Mk2PadDecoder::new();
    let mut events = Vec::new();
    let mut wrong_id = report(&[(12, 900)]);
    wrong_id[0] = 0x21;
    assert!(!decoder.decode(&wrong_id, 0, &mut events));
    assert!(!decoder.decode(&report(&[])[..64], 0, &mut events));
    let mut duplicate = report(&[]);
    // Two entries with the same channel in one scan are not a hardware report.
    duplicate[4] = 0;
    assert!(!decoder.decode(&duplicate, 0, &mut events));
    assert!(events.is_empty());
    assert!(decoder.decode(&report(&[]), MS, &mut events));
    assert!(events.is_empty());
}

#[test]
fn arbitrary_bytes_never_panic() {
    let mut state = 0x0bad_f00d_dead_beefu64;
    let mut decoder = Mk2PadDecoder::new();
    for round in 0..500 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let length = (state % 80) as usize;
        let mut bytes = Vec::with_capacity(length);
        for _ in 0..length {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            bytes.push((state >> 33) as u8);
        }
        let mut events = Vec::new();
        let _ = decoder.decode(&bytes, round * MS, &mut events);
        decoder.flush(round * MS + 8 * MS, &mut events);
    }
}
