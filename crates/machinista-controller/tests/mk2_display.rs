//! MK2 display encoding, the probe test card and the F8/F9 settings (ticket 0129).
//!
//! Constants: `app/mk2_protocol.py:35` (display_reports), `app/mk2_settings.py` (11-byte F8/F9
//! feature reports), `captures/maschine-mk2-hardware-map.json` (2 x 256x64, 8 x 265 bytes).

use machinista_controller::DisplayFrame;
use machinista_controller::mk2::display::{
    CHUNK_BYTES, CHUNKS, HEIGHT, LEFT_REPORT, Mk2DisplayEncoder, PACKED_BYTES, RIGHT_REPORT, WIDTH,
    pack, test_card,
};
use machinista_controller::mk2::settings::{
    DisplayError, DisplaySettings, FeatureReports, configure_displays,
};
use machinista_testkit::{fixture_json, hex};

fn pixels(frame: &DisplayFrame) -> &[u8] {
    match frame {
        DisplayFrame::Mono { pixels, .. } => pixels,
        other => panic!("expected a mono frame, got {other:?}"),
    }
}

#[test]
fn the_test_card_encodes_to_the_oracle_fixture_bytes() {
    let fixture = fixture_json("mk2/display-testcard.json");
    assert_eq!(WIDTH, 256);
    assert_eq!(HEIGHT, 64);
    assert_eq!(CHUNKS, 8);
    assert_eq!(CHUNK_BYTES, 265);
    assert_eq!(PACKED_BYTES, 2048);

    let expected_reports: Vec<Vec<u8>> = fixture["reports"]
        .as_array()
        .expect("reports")
        .iter()
        .map(|row| hex(row.as_str().expect("hex")))
        .collect();
    let expected_packed: Vec<Vec<u8>> = fixture["packed"]
        .as_array()
        .expect("packed")
        .iter()
        .map(|row| hex(row.as_str().expect("hex")))
        .collect();

    let frame = test_card();
    assert_eq!(
        pixels(&frame).len(),
        usize::from(WIDTH) * usize::from(HEIGHT)
    );
    assert_eq!(pack(&frame).to_vec(), expected_packed[0]);

    for (display, offset) in [(0u8, 0usize), (1u8, 8usize)] {
        let mut encoder = Mk2DisplayEncoder::new();
        let reports = encoder.encode(&frame, display).expect("first frame");
        assert_eq!(reports.len(), CHUNKS);
        assert_eq!(reports, expected_reports[offset..offset + 8]);
        assert_eq!(
            reports[0][0],
            if display == 0 {
                LEFT_REPORT
            } else {
                RIGHT_REPORT
            }
        );
    }
}

#[test]
fn bit_packing_is_row_major_and_msb_first() {
    let mut frame = DisplayFrame::Mono {
        width: WIDTH,
        height: HEIGHT,
        pixels: vec![0; usize::from(WIDTH) * usize::from(HEIGHT)],
    };
    if let DisplayFrame::Mono { pixels, .. } = &mut frame {
        pixels[0] = 1;
    }
    let packed = pack(&frame);
    assert_eq!(packed[0], 0b1000_0000, "the leftmost pixel is the MSB");
    assert!(packed[1..].iter().all(|byte| *byte == 0));

    if let DisplayFrame::Mono { pixels, .. } = &mut frame {
        pixels[7] = 1;
    }
    assert_eq!(pack(&frame)[0], 0b1000_0001);

    let full = DisplayFrame::Mono {
        width: WIDTH,
        height: HEIGHT,
        pixels: vec![1; usize::from(WIDTH) * usize::from(HEIGHT)],
    };
    assert!(pack(&full).iter().all(|byte| *byte == 0xff));
}

#[test]
fn an_identical_frame_is_skipped_and_one_changed_pixel_is_sent() {
    let frame = test_card();
    let mut encoder = Mk2DisplayEncoder::new();
    assert!(encoder.encode(&frame, 0).is_some());
    assert!(
        encoder.encode(&frame, 0).is_none(),
        "identical frame is skipped"
    );
    assert!(
        encoder.encode(&frame, 1).is_some(),
        "displays are independent"
    );

    let mut changed = frame.clone();
    if let DisplayFrame::Mono { pixels, .. } = &mut changed {
        pixels[0] = if pixels[0] == 1 { 0 } else { 1 };
    }
    assert!(encoder.encode(&changed, 0).is_some());
}

#[test]
fn a_frame_of_the_wrong_shape_is_rejected() {
    let wrong = DisplayFrame::Mono {
        width: 128,
        height: 64,
        pixels: vec![0; 128 * 64],
    };
    let mut encoder = Mk2DisplayEncoder::new();
    assert!(encoder.encode(&wrong, 0).is_none());
    let wrong_display = test_card();
    assert!(encoder.encode(&wrong_display, 2).is_none());
}

struct FakeFeature {
    reports: [[u8; 11]; 2],
    writes: Vec<[u8; 11]>,
    ignore_writes: bool,
}

impl FakeFeature {
    fn new() -> FakeFeature {
        let mut left = [0u8; 11];
        left[0] = 0xf8;
        left[2] = 1;
        left[3] = 64;
        left[5] = 0xaa;
        left[8] = 80;
        left[9] = 60;
        let mut right = left;
        right[0] = 0xf9;
        right[9] = 55;
        FakeFeature {
            reports: [left, right],
            writes: Vec::new(),
            ignore_writes: false,
        }
    }
}

impl FeatureReports for FakeFeature {
    fn read(&mut self, report: u8) -> Result<[u8; 11], String> {
        Ok(self.reports[if report == 0xf8 { 0 } else { 1 }])
    }

    fn write(&mut self, data: [u8; 11]) -> Result<(), String> {
        self.writes.push(data);
        if !self.ignore_writes {
            self.reports[if data[0] == 0xf8 { 0 } else { 1 }] = data;
        }
        Ok(())
    }
}

#[test]
fn settings_are_read_modify_written_and_verified() {
    let mut device = FakeFeature::new();
    let settings = DisplaySettings::new(40, 90).expect("valid settings");
    let applied = configure_displays(&mut device, &settings).expect("apply");
    assert_eq!(applied, settings);
    assert_eq!(device.writes.len(), 2, "one write per display register");
    assert_eq!(device.reports[0][8], 40);
    assert_eq!(device.reports[0][9], 90);
    assert_eq!(device.reports[1][8], 40);
    assert_eq!(device.reports[1][9], 90);
    assert_eq!(device.reports[0][5], 0xaa, "unknown bytes are preserved");
    assert_eq!(device.reports[0][0], 0xf8);
    assert_eq!(device.reports[1][0], 0xf9);
}

#[test]
fn unchanged_settings_do_not_write() {
    let mut device = FakeFeature::new();
    let settings = DisplaySettings::new(80, 60).expect("valid");
    configure_displays(&mut device, &settings).expect("apply");
    // The left register already matches; the right contrast becomes 60.
    assert_eq!(device.writes.len(), 1);
}

#[test]
fn a_readback_mismatch_is_an_error() {
    let mut device = FakeFeature::new();
    device.ignore_writes = true;
    let error = configure_displays(&mut device, &DisplaySettings::new(10, 20).expect("valid"))
        .expect_err("readback must match");
    assert!(matches!(error, DisplayError::Readback));
}

#[test]
fn out_of_range_settings_are_rejected_at_the_boundary() {
    assert!(DisplaySettings::new(101, 50).is_err());
    assert!(DisplaySettings::new(50, 101).is_err());
    assert!(DisplaySettings::new(0, 0).is_ok());
    assert!(DisplaySettings::new(100, 100).is_ok());
}
