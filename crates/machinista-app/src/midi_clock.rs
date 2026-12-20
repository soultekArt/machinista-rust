//! MIDI clock output/input state machines and realtime byte helpers (ticket 0158).

use std::time::{Duration, Instant};

use machinista_seq::{bpm_from_clock_frames, midi_clock_frames};

/// Realtime MIDI bytes used by clock sync.
pub const START: u8 = 0xFA;
/// Continue.
pub const CONTINUE: u8 = 0xFB;
/// Stop.
pub const STOP: u8 = 0xFC;
/// Timing clock (24 PPQ).
pub const CLOCK: u8 = 0xF8;

/// One incoming MIDI clock-related action.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ClockInAction {
    /// Start transport from zero.
    Start,
    /// Resume transport.
    Continue,
    /// Stop transport.
    Stop,
    /// A clock tick with an estimated tempo once at least two ticks were seen.
    Tick {
        /// Estimated BPM from the last clock interval, if available.
        bpm: Option<f64>,
    },
}

/// Converts incoming 24-PPQ clock bytes into transport/tempo actions.
#[derive(Debug, Default)]
pub struct ClockIn {
    last_tick: Option<Instant>,
    last_bpm: Option<f64>,
}

impl ClockIn {
    /// Feed one realtime byte; unrelated bytes return `None`.
    pub fn feed(&mut self, byte: u8, now: Instant, sample_rate: u32) -> Option<ClockInAction> {
        match byte {
            START => {
                self.last_tick = None;
                self.last_bpm = None;
                Some(ClockInAction::Start)
            }
            CONTINUE => {
                self.last_tick = None;
                Some(ClockInAction::Continue)
            }
            STOP => {
                self.last_tick = None;
                Some(ClockInAction::Stop)
            }
            CLOCK => {
                let mut bpm = None;
                if let Some(previous) = self.last_tick {
                    let elapsed = now.saturating_duration_since(previous).as_secs_f64();
                    if elapsed > 0.0 {
                        let frames = elapsed * f64::from(sample_rate);
                        let estimate = bpm_from_clock_frames(sample_rate, frames);
                        if estimate.is_finite() && (40.0..=240.0).contains(&estimate) {
                            // Smooth the estimate slightly across clock ticks.
                            let smoothed = self
                                .last_bpm
                                .map(|old| old * 0.8 + estimate * 0.2)
                                .unwrap_or(estimate);
                            self.last_bpm = Some(smoothed);
                            bpm = Some(smoothed);
                        }
                    }
                }
                self.last_tick = Some(now);
                Some(ClockInAction::Tick { bpm })
            }
            _ => None,
        }
    }

    /// Reset after ports reconnect.
    pub fn reset(&mut self) {
        self.last_tick = None;
        self.last_bpm = None;
    }
}

/// Generates Start/Continue/Stop plus 24-PPQ clock bytes from transport state.
#[derive(Debug)]
pub struct ClockOut {
    interval_seconds: f64,
    next_due: Option<Instant>,
    was_playing: bool,
    sent_start: bool,
}

impl ClockOut {
    /// Build a clock generator for `bpm`.
    pub fn new(bpm: f64) -> ClockOut {
        ClockOut {
            interval_seconds: 60.0 / (bpm.max(1.0) * 24.0),
            next_due: None,
            was_playing: false,
            sent_start: false,
        }
    }

    /// Update tempo.
    pub fn set_tempo(&mut self, bpm: f64) {
        if bpm.is_finite() && bpm > 0.0 {
            self.interval_seconds = 60.0 / (bpm * 24.0);
        }
    }

    /// Frame spacing helper for tests/diagnostics.
    pub fn clock_frames(sample_rate: u32, bpm: f64) -> f64 {
        midi_clock_frames(sample_rate, bpm)
    }

    /// Advance to `now` given transport state and position; returns bytes to send.
    pub fn tick(&mut self, now: Instant, playing: bool, position: f64) -> Vec<u8> {
        let mut bytes = Vec::new();
        if playing && !self.was_playing {
            if self.sent_start && position > 0.0 {
                bytes.push(CONTINUE);
            } else {
                bytes.push(START);
                self.sent_start = true;
            }
            self.next_due = Some(now);
        } else if !playing && self.was_playing {
            bytes.push(STOP);
            self.next_due = None;
        }
        if playing {
            let due = self.next_due.unwrap_or(now);
            let mut next = due;
            let mut guard = 0;
            while now >= next && guard < 64 {
                bytes.push(CLOCK);
                next += Duration::from_secs_f64(self.interval_seconds);
                guard += 1;
            }
            // If we fell far behind, resync instead of bursting after a stall.
            if now > next {
                next = now;
            }
            self.next_due = Some(next);
        }
        self.was_playing = playing;
        bytes
    }
}

/// Encode a MIDI note event to its three bytes.
pub fn note_bytes(channel: u8, note: u8, velocity: u8, on: bool) -> [u8; 3] {
    let status = if on { 0x90 } else { 0x80 } | (channel.saturating_sub(1) & 0x0f);
    [status, note & 0x7f, velocity & 0x7f]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_out_emits_start_clocks_and_stop_at_120_bpm() {
        let start = Instant::now();
        let mut out = ClockOut::new(120.0);
        assert!(out.tick(start, false, 0.0).is_empty());
        let first = out.tick(start, true, 0.0);
        assert_eq!(first[0], START);
        assert_eq!(first.len(), 2, "start + first clock");
        // 24 PPQ at 120 BPM is 48 clocks/s => 20.833 ms interval.
        let bytes = out.tick(start + Duration::from_millis(21), true, 1.0);
        assert_eq!(bytes, vec![CLOCK]);
        let later = out.tick(start + Duration::from_millis(84), true, 4.0);
        assert!(
            later.len() >= 3 && later.iter().all(|byte| *byte == CLOCK),
            "{later:?}"
        );
        let stop = out.tick(start + Duration::from_millis(90), false, 4.0);
        assert_eq!(stop, vec![STOP]);
        assert!(ClockOut::clock_frames(48_000, 120.0) - 1_000.0 < 0.01);
    }

    #[test]
    fn clock_in_tracks_start_stop_continue_and_derives_tempo() {
        let start = Instant::now();
        let mut input = ClockIn::default();
        assert_eq!(input.feed(START, start, 48_000), Some(ClockInAction::Start));
        assert_eq!(
            input.feed(CLOCK, start + Duration::from_millis(1), 48_000),
            Some(ClockInAction::Tick { bpm: None })
        );
        let tick = input
            .feed(CLOCK, start + Duration::from_millis(22), 48_000)
            .expect("tick");
        let ClockInAction::Tick { bpm: Some(bpm) } = tick else {
            panic!("no bpm: {tick:?}");
        };
        assert!((bpm - 120.0).abs() < 10.0, "{bpm}");
        assert_eq!(
            input.feed(STOP, start + Duration::from_millis(30), 48_000),
            Some(ClockInAction::Stop)
        );
        assert_eq!(
            input.feed(CONTINUE, start + Duration::from_millis(31), 48_000),
            Some(ClockInAction::Continue)
        );
        assert_eq!(input.feed(0x90, start, 48_000), None);
    }

    #[test]
    fn midi_note_bytes_use_the_right_channel_and_status() {
        assert_eq!(note_bytes(1, 60, 100, true), [0x90, 60, 100]);
        assert_eq!(note_bytes(16, 60, 100, false), [0x8f, 60, 100]);
    }
}
