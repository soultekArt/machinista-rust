//! MK2 `0x20` pad report: pressure, release delay, retrigger guard and cross-talk suppression.
//!
//! A faithful port of `src/controller/mikro_mk1.cpp:57-158` with the MK2 flags the decoder is
//! constructed with (`release_rebound_guard=true`, `mikro_mk2=true`). Thresholds are the oracle's,
//! never re-derived HERE: 8 ms release, 25 ms retrigger, 60-count contact floor, 80 ms rebound
//! guard, 35% cross-talk floor, sensitivity 25/100/200 -> 1600/100/61 at a 100-count baseline.

use crate::ControlEvent;

/// Report id for the pad scan (`mikro_mk1.cpp:56`).
pub const REPORT_ID: u8 = 0x20;
/// Fixed report length: id plus two identical 16-channel scans (`mikro_mk1.cpp:58`).
pub const REPORT_LEN: usize = 65;
/// Release delay in nanoseconds (`mikro_mk1.cpp:8`).
pub const RELEASE_NS: i64 = 8_000_000;
/// Retrigger guard in nanoseconds (`mikro_mk1.cpp:8`).
pub const RETRIGGER_NS: i64 = 25_000_000;
/// A contact at or below this count is idle (`mikro_mk1.cpp:98`).
pub const CONTACT_FLOOR: u16 = 60;
/// Rebound guard after a release (`mikro_mk1.cpp:133`).
pub const REBOUND_GUARD_NS: i64 = 80_000_000;

/// Raw channel to physical pad slot (`app/mk2_protocol.py:17`, `mikro_mk1.cpp:47`).
pub const PAD_SLOTS: [u8; 16] = [12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3];

/// The physical pad slot for a raw channel; pads are numbered bottom-left first.
pub fn pad_slot(channel: u8) -> u8 {
    PAD_SLOTS
        .get(usize::from(channel))
        .copied()
        .unwrap_or(channel)
}

/// The oracle's trigger threshold for a sensitivity setting (25-200) and a baseline count.
pub fn threshold(sensitivity: u16, baseline: i32) -> i32 {
    let sensitivity = sensitivity.clamp(25, 200);
    let exponent = (100.0 - f64::from(sensitivity)) / if sensitivity < 100 { 18.75 } else { 50.0 };
    let scale = 2f64.powf(exponent);
    (baseline as f64 * scale).round().max(61.0) as i32
}

/// MK2 pad decoder. The caller supplies the monotonic timestamp in nanoseconds.
#[derive(Debug, Clone)]
pub struct Mk2PadDecoder {
    sensitivity: u16,
    /// The Mikro MK2 chassis needs the cross-talk/attack qualification; the Maschine MK2 decoder
    /// is built without it (`MikroMk1Decoder pads_{true}` leaves `mikro_mk2_` false).
    chassis_filter: bool,
    scan_peaks: [i32; 16],
    scan_peak_at: [i64; 16],
    attack_pending: [bool; 16],
    attack_peak: [i32; 16],
    attack_at: [i64; 16],
    last_release: [i64; 16],
    contact_floor: [i32; 16],
    held: [bool; 16],
    blocked: [bool; 16],
    releasing: [bool; 16],
    release_at: [i64; 16],
    last_on: [i64; 16],
    peaks: [i32; 16],
    last_pressure: [i32; 16],
}

impl Default for Mk2PadDecoder {
    fn default() -> Mk2PadDecoder {
        Mk2PadDecoder {
            sensitivity: 100,
            chassis_filter: false,
            scan_peaks: [0; 16],
            scan_peak_at: [0; 16],
            attack_pending: [false; 16],
            attack_peak: [0; 16],
            attack_at: [0; 16],
            last_release: [-1; 16],
            contact_floor: [0; 16],
            held: [false; 16],
            blocked: [false; 16],
            releasing: [false; 16],
            release_at: [0; 16],
            last_on: [-1; 16],
            peaks: [0; 16],
            last_pressure: [0; 16],
        }
    }
}

impl Mk2PadDecoder {
    /// A decoder at sensitivity 100 (the oracle default).
    pub fn new() -> Mk2PadDecoder {
        Mk2PadDecoder::default()
    }

    /// The Mikro MK2 variant: enable the chassis cross-talk and attack qualification.
    pub fn with_chassis_filter() -> Mk2PadDecoder {
        Mk2PadDecoder {
            chassis_filter: true,
            ..Mk2PadDecoder::default()
        }
    }

    /// Set the pad sensitivity, 25-200 (`mikro_mk1.cpp:9`).
    pub fn set_sensitivity(&mut self, value: u16) {
        self.sensitivity = value.clamp(25, 200);
    }

    fn attack_threshold(&self, baseline: i32) -> i32 {
        threshold(self.sensitivity, baseline)
    }

    /// Decode one pad report and then run the release timer for `timestamp_ns`.
    ///
    /// Returns `false` and changes nothing for a wrong length, wrong id or a scan that repeats a
    /// channel; a short report never panics.
    pub fn decode(
        &mut self,
        report: &[u8],
        timestamp_ns: i64,
        events: &mut Vec<ControlEvent>,
    ) -> bool {
        if report.len() != REPORT_LEN || report[0] != REPORT_ID {
            return false;
        }
        for scan in 0..2 {
            let mut seen = 0u32;
            for index in 0..16 {
                let offset = 1 + scan * 32 + index * 2;
                let channel = report[offset + 1] >> 4;
                if seen & (1 << channel) != 0 {
                    return false;
                }
                seen |= 1 << channel;
            }
        }

        for scan in 0..2 {
            let mut cross_floor = [0i32; 16];
            let mut other_sources = [0usize; 16];
            if self.chassis_filter {
                for index in 0..16 {
                    let offset = 1 + scan * 32 + index * 2;
                    let channel = usize::from(report[offset + 1] >> 4);
                    let value =
                        i32::from(report[offset]) | (i32::from(report[offset + 1] & 0x0f) << 8);
                    if value >= self.scan_peaks[channel]
                        || timestamp_ns - self.scan_peak_at[channel] >= 16_000_000
                    {
                        self.scan_peaks[channel] = value;
                        self.scan_peak_at[channel] = timestamp_ns;
                    }
                }
                for channel in 0..16 {
                    let mut other = 0;
                    for (candidate, peak) in self.scan_peaks.iter().enumerate() {
                        if candidate != channel && *peak > other {
                            other = *peak;
                            other_sources[channel] = candidate;
                        }
                    }
                    if other >= 1000 {
                        let floor =
                            (f64::from(other) * (0.35 * self.scale()).clamp(0.15, 0.70)).ceil();
                        cross_floor[channel] = floor as i32;
                    }
                }
            }

            for index in 0..16 {
                let offset = 1 + scan * 32 + index * 2;
                let channel = usize::from(report[offset + 1] >> 4);
                let pressure =
                    i32::from(report[offset]) | (i32::from(report[offset + 1] & 0x0f) << 8);
                if pressure <= i32::from(CONTACT_FLOOR) {
                    self.attack_pending[channel] = false;
                }
                if pressure <= i32::from(CONTACT_FLOOR)
                    && (self.held[channel]
                        || self.blocked[channel]
                        || self.contact_floor[channel] != 0)
                {
                    // A falling pressure spike is not yet a real release.
                    if !self.releasing[channel] {
                        self.releasing[channel] = true;
                        self.release_at[channel] = timestamp_ns;
                    }
                } else if pressure > i32::from(CONTACT_FLOOR) {
                    if !self.held[channel] && pressure < cross_floor[channel] {
                        self.attack_pending[channel] = false;
                        continue;
                    }
                    if self.chassis_filter && !self.held[channel] {
                        // Chassis impulses and late coupled pads have brief, rapidly decaying
                        // attacks. Qualify only ambiguous contacts; dominant strikes dispatch
                        // immediately (`mikro_mk1.cpp:101-117`).
                        if !self.attack_pending[channel] {
                            self.attack_pending[channel] = true;
                            self.attack_at[channel] = timestamp_ns;
                            self.attack_peak[channel] = pressure;
                        }
                        self.attack_peak[channel] = self.attack_peak[channel].max(pressure);
                        let source = other_sources[channel];
                        let age = timestamp_ns - self.last_on[source];
                        let coupled = self.held[source]
                            && self.last_on[source] >= 0
                            && (4_000_000..REBOUND_GUARD_NS).contains(&age)
                            && pressure * 100 < self.scan_peaks[source] * 70;
                        let ambiguous = pressure < 1000 || coupled;
                        if ambiguous {
                            if pressure < self.attack_threshold(160)
                                || pressure * 4 < self.attack_peak[channel] * 3
                            {
                                self.attack_at[channel] = timestamp_ns;
                                self.attack_peak[channel] = pressure;
                                continue;
                            }
                            if timestamp_ns - self.attack_at[channel] < 3_000_000 {
                                continue;
                            }
                        }
                    }
                    self.releasing[channel] = false;
                    if self.contact_floor[channel] == 0 {
                        // Soft contacts can graze the sensor again after a long hold; raise the
                        // next-contact floor briefly after a release (`mikro_mk1.cpp:127-135`).
                        let recent = self.last_release[channel] >= 0
                            && timestamp_ns - self.last_release[channel] < REBOUND_GUARD_NS;
                        self.contact_floor[channel] =
                            self.attack_threshold(if recent { 150 } else { 100 });
                    }
                    if !self.held[channel]
                        && !self.blocked[channel]
                        && pressure >= self.contact_floor[channel]
                    {
                        if self.last_on[channel] >= 0
                            && timestamp_ns - self.last_on[channel] < RETRIGGER_NS
                        {
                            // Ignore the rebound as a complete contact; do not fire it later.
                            self.blocked[channel] = true;
                        } else {
                            self.held[channel] = true;
                            self.last_on[channel] = timestamp_ns;
                            self.peaks[channel] = pressure;
                            self.last_pressure[channel] = pressure;
                            events.push(ControlEvent::PadOn {
                                slot: pad_slot(channel as u8),
                                pressure: pressure as u16,
                            });
                        }
                    } else if self.held[channel] {
                        self.peaks[channel] = self.peaks[channel].max(pressure);
                        if (pressure - self.last_pressure[channel]).abs() >= 32 {
                            self.last_pressure[channel] = pressure;
                            events.push(ControlEvent::PadPressure {
                                slot: pad_slot(channel as u8),
                                pressure: pressure as u16,
                            });
                        }
                    }
                }
            }
        }
        self.flush(timestamp_ns, events);
        true
    }

    /// Run the release timer: a pad lifts once it has been idle for 8 ms.
    pub fn flush(&mut self, timestamp_ns: i64, events: &mut Vec<ControlEvent>) {
        for channel in 0..16 {
            if !self.releasing[channel] || timestamp_ns - self.release_at[channel] < RELEASE_NS {
                continue;
            }
            self.releasing[channel] = false;
            if self.held[channel] {
                events.push(ControlEvent::PadOff {
                    slot: pad_slot(channel as u8),
                    peak: self.peaks[channel] as u16,
                });
                self.last_release[channel] = timestamp_ns;
            }
            self.held[channel] = false;
            self.blocked[channel] = false;
            self.peaks[channel] = 0;
            self.last_pressure[channel] = 0;
            self.contact_floor[channel] = 0;
        }
    }

    fn scale(&self) -> f64 {
        let exponent = (100.0 - f64::from(self.sensitivity))
            / if self.sensitivity < 100 { 18.75 } else { 50.0 };
        2f64.powf(exponent)
    }
}
