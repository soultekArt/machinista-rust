//! MK2 `0x01` input decoding, pinned by the oracle fixture (ticket 0127).
//!
//! Constants: `app/mk2_protocol.py:9` (BUTTONS), `:59` (ButtonsDecoder);
//! `src/controller/maschine_mk2.cpp:17` (report layout).

use machinista_controller::ControlEvent;
use machinista_controller::mk2::input::{Mk2InputDecoder, REPORT_ID, REPORT_LEN, button_name};
use machinista_testkit::fixture_json;
use serde_json::Value;

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&text[index..index + 2], 16).expect("hex"))
        .collect()
}

fn report(buttons: u64, master: u8, knobs: [u16; 8]) -> Vec<u8> {
    assert_eq!(REPORT_LEN, 25);
    let mut bytes = vec![REPORT_ID; 1];
    bytes.extend_from_slice(&buttons.to_le_bytes()[..7]);
    bytes.push(master & 0x0f);
    for knob in knobs {
        bytes.extend_from_slice(&knob.to_le_bytes());
    }
    bytes
}

/// The fixture's event rows: kind, raw control or encoder index, value.
fn rows(events: &[ControlEvent]) -> Vec<(String, i64, i64)> {
    events
        .iter()
        .map(|event| match *event {
            ControlEvent::Button { control, pressed } => (
                "button".to_owned(),
                i64::from(control),
                if pressed { 1 } else { 0 },
            ),
            ControlEvent::Encoder { index, delta } => {
                ("encoder".to_owned(), i64::from(index), i64::from(delta))
            }
            other => panic!("unexpected MK2 input event: {other:?}"),
        })
        .collect()
}

fn expected(events: &Value) -> Vec<(String, i64, i64)> {
    events
        .as_array()
        .expect("event array")
        .iter()
        .map(|event| {
            (
                event["kind"].as_str().expect("kind").to_owned(),
                event["raw_control"].as_i64().expect("raw_control"),
                event["value"].as_i64().expect("value"),
            )
        })
        .collect()
}

#[test]
fn the_oracle_fixture_replays_exactly() {
    let fixture = fixture_json("mk2/input-0x01.json");
    let mut decoder = Mk2InputDecoder::new();
    for step in fixture["steps"].as_array().expect("steps") {
        let bytes = hex(step["report"].as_str().expect("report"));
        let mut events = Vec::new();
        assert!(
            decoder.decode(&bytes, &mut events),
            "step at {} ms rejected",
            step["elapsed_ms"]
        );
        assert_eq!(rows(&events), expected(&step["events"]), "step {step}");
        for event in &events {
            if let ControlEvent::Button { control, .. } = *event {
                let expected_name = step["events"]
                    .as_array()
                    .expect("array")
                    .iter()
                    .find(|row| row["raw_control"].as_i64() == Some(i64::from(control)))
                    .and_then(|row| row["name"].as_str())
                    .expect("button name");
                assert_eq!(button_name(control), expected_name);
            }
        }
    }
}

#[test]
fn the_first_frame_is_a_baseline_and_repeats_are_silent() {
    let mut decoder = Mk2InputDecoder::new();
    let mut events = Vec::new();
    assert!(decoder.decode(&report(0, 4, [7; 8]), &mut events));
    assert!(events.is_empty());
    assert!(decoder.decode(&report(0, 4, [7; 8]), &mut events));
    assert!(events.is_empty());
}

#[test]
fn a_press_release_pair_emits_two_edges() {
    let mut decoder = Mk2InputDecoder::new();
    let mut events = Vec::new();
    decoder.decode(&report(0, 0, [0; 8]), &mut events);
    decoder.decode(&report(1 << 8, 0, [0; 8]), &mut events);
    assert_eq!(
        rows(&events),
        vec![("button".to_owned(), 8, 1)],
        "CONTROL uses bit 8"
    );
    events.clear();
    decoder.decode(&report(0, 0, [0; 8]), &mut events);
    assert_eq!(rows(&events), vec![("button".to_owned(), 8, 0)]);
}

#[test]
fn encoder_deltas_cover_forward_backward_and_both_wraps() {
    let mut decoder = Mk2InputDecoder::new();
    let mut events = Vec::new();
    decoder.decode(&report(0, 0, [0, 0, 0, 0, 0, 0, 0, 999]), &mut events);

    // Master forward 0 -> 1, knobs: 1 forward, 2 backward, 8 wraps 999 -> 0.
    events.clear();
    decoder.decode(&report(0, 1, [5, 9, 0, 0, 0, 0, 0, 0]), &mut events);
    assert_eq!(
        rows(&events),
        vec![
            ("encoder".to_owned(), 0, 1),
            ("encoder".to_owned(), 1, 5),
            ("encoder".to_owned(), 2, 9),
            ("encoder".to_owned(), 8, 1),
        ]
    );
    events.clear();
    decoder.decode(&report(0, 3, [4, 0, 0, 0, 0, 0, 0, 0]), &mut events);
    assert_eq!(
        rows(&events),
        vec![
            ("encoder".to_owned(), 0, 2),
            ("encoder".to_owned(), 1, -1),
            ("encoder".to_owned(), 2, -9),
        ]
    );
    // Master wraps 15 -> 0 (+1).
    events.clear();
    decoder.decode(&report(0, 15, [4, 0, 0, 0, 0, 0, 0, 0]), &mut events);
    events.clear();
    decoder.decode(&report(0, 0, [4, 0, 0, 0, 0, 0, 0, 0]), &mut events);
    assert_eq!(rows(&events), vec![("encoder".to_owned(), 0, 1)]);
}

#[test]
fn a_half_wrap_is_ignored_on_both_moduli() {
    let mut decoder = Mk2InputDecoder::new();
    let mut events = Vec::new();
    decoder.decode(&report(0, 0, [0; 8]), &mut events);
    events.clear();
    // Master 0 -> 8 is exactly half a revolution; knob 1 0 -> 500 is half the dial.
    decoder.decode(&report(0, 8, [500, 0, 0, 0, 0, 0, 0, 0]), &mut events);
    assert!(events.is_empty(), "{events:?}");
}

#[test]
fn malformed_reports_emit_nothing_and_leave_the_state_alone() {
    let mut decoder = Mk2InputDecoder::new();
    let mut events = Vec::new();
    decoder.decode(&report(0, 0, [0; 8]), &mut events);

    let mut short = report(0, 0, [0; 8]);
    short.pop();
    assert!(!decoder.decode(&short, &mut events));
    let mut wrong_id = report(0, 0, [0; 8]);
    wrong_id[0] = 0x02;
    assert!(!decoder.decode(&wrong_id, &mut events));
    let mut bad_nibble = report(0, 0, [0; 8]);
    bad_nibble[8] = 16;
    assert!(!decoder.decode(&bad_nibble, &mut events));
    let mut bad_counter = report(0, 0, [0; 8]);
    bad_counter[9..11].copy_from_slice(&1000u16.to_le_bytes());
    assert!(!decoder.decode(&bad_counter, &mut events));
    assert!(events.is_empty());

    // None of the rejected reports moved the baseline: bit 8 is still a fresh press.
    assert!(decoder.decode(&report(1 << 8, 0, [0; 8]), &mut events));
    assert_eq!(rows(&events), vec![("button".to_owned(), 8, 1)]);
}

#[test]
fn arbitrary_bytes_never_panic() {
    // A deterministic LCG (no extra dependency): every length and content is fair game.
    let mut state = 0x1234_5678_9abc_def0u64;
    let mut decoder = Mk2InputDecoder::new();
    for round in 0..1_000 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let length = (state % 40) as usize;
        let mut bytes = Vec::with_capacity(length);
        for _ in 0..length {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            bytes.push((state >> 33) as u8);
        }
        let mut events = Vec::new();
        let _ = decoder.decode(&bytes, &mut events);
        assert!(events.len() <= 57, "round {round}");
        // Events never carry a raw report back out.
        for event in events {
            assert!(matches!(
                event,
                ControlEvent::Button { .. } | ControlEvent::Encoder { .. }
            ));
        }
    }
}
