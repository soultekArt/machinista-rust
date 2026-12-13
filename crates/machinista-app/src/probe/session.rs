//! Hotplug supervision and the soak summary (ticket 0136).
//!
//! A disconnected controller is a normal state: the supervisor retries every 1-2 seconds, opens the
//! device when it appears and drops only that device's handle when it leaves. The logic is a plain
//! state machine so the unplug/replug path is testable without hardware.

use std::time::Duration;

/// What one supervision tick did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// The controller appeared and was opened (first connect or a reconnect).
    Connected,
    /// The controller left; the session must be closed.
    Disconnected,
    /// Nothing changed.
    Idle,
}

/// The connect/disconnect state machine.
#[derive(Debug, Clone)]
pub struct Supervisor {
    connected: bool,
    reconnects: u32,
    retry_ms: u64,
}

impl Supervisor {
    /// A supervisor that retries at `retry_ms`, clamped to the documented 250-10000 ms.
    pub fn new(retry_ms: u64) -> Supervisor {
        Supervisor {
            connected: false,
            reconnects: 0,
            retry_ms: retry_ms.clamp(250, 10_000),
        }
    }

    /// The retry interval actually used.
    pub fn retry_ms(&self) -> u64 {
        self.retry_ms
    }

    /// The retry interval as a duration for the sleep between scans.
    pub fn retry(&self) -> Duration {
        Duration::from_millis(self.retry_ms)
    }

    /// Sessions started so far.
    pub fn reconnects(&self) -> u32 {
        self.reconnects
    }

    /// Is a session open right now?
    pub fn connected(&self) -> bool {
        self.connected
    }

    /// Feed the current presence of the device; one transition per change, never a duplicate.
    pub fn tick(&mut self, present: bool) -> Action {
        match (present, self.connected) {
            (true, false) => {
                self.connected = true;
                self.reconnects += 1;
                Action::Connected
            }
            (false, true) => {
                self.connected = false;
                Action::Disconnected
            }
            _ => Action::Idle,
        }
    }
}

/// Counters the soak prints, never paths or secrets.
#[derive(Debug, Clone, Default)]
pub struct Soak {
    events: u64,
    frames: u64,
    write_errors: u64,
    reconnects: u32,
}

impl Soak {
    /// An empty summary.
    pub fn new() -> Soak {
        Soak::default()
    }

    /// Count decoded input events.
    pub fn events(&mut self, count: usize) {
        self.events += count as u64;
    }

    /// Count display frames sent.
    pub fn frames(&mut self, count: usize) {
        self.frames += count as u64;
    }

    /// Count a failed display/LED write.
    pub fn write_error(&mut self) {
        self.write_errors += 1;
    }

    /// Count a reconnect.
    pub fn reconnect(&mut self) {
        self.reconnects += 1;
    }

    /// The partial or final summary line.
    pub fn summary(&self, elapsed: Duration) -> String {
        format!(
            "soak: {:.1}s events {} frames {} write_errors {} reconnects {}",
            elapsed.as_secs_f64(),
            self.events,
            self.frames,
            self.write_errors,
            self.reconnects
        )
    }
}

/// Parse `30s`, `30m` or `1500ms` into a duration.
pub fn parse_duration(text: &str) -> Result<Duration, String> {
    let text = text.trim();
    let (number, multiplier) = if let Some(value) = text.strip_suffix("ms") {
        (value, 1u64)
    } else if let Some(value) = text.strip_suffix('s') {
        (value, 1_000)
    } else if let Some(value) = text.strip_suffix('m') {
        (value, 60_000)
    } else {
        return Err(format!("`{text}` has no unit; use 30s, 30m or 1500ms"));
    };
    let value: u64 = number
        .trim()
        .parse()
        .map_err(|_| format!("`{text}` is not a number and a unit"))?;
    if value == 0 {
        return Err("the soak duration must be above zero".to_owned());
    }
    Ok(Duration::from_millis(value * multiplier))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unplug_and_replug_starts_exactly_two_sessions() {
        let mut supervisor = Supervisor::new(1500);
        assert_eq!(supervisor.tick(false), Action::Idle);
        assert_eq!(supervisor.tick(true), Action::Connected);
        assert_eq!(supervisor.tick(true), Action::Idle, "no duplicate session");
        assert_eq!(supervisor.tick(false), Action::Disconnected);
        assert_eq!(supervisor.tick(false), Action::Idle);
        assert_eq!(supervisor.tick(true), Action::Connected);
        assert_eq!(supervisor.reconnects(), 2);
        assert!(supervisor.connected());
    }

    #[test]
    fn the_retry_interval_is_the_documented_one_or_two_seconds() {
        assert_eq!(Supervisor::new(1500).retry_ms(), 1500);
        assert_eq!(Supervisor::new(0).retry_ms(), 250, "never busy-spin");
        assert_eq!(Supervisor::new(60_000).retry_ms(), 10_000);
        assert_eq!(Supervisor::new(1000).retry(), Duration::from_millis(1000));
    }

    #[test]
    fn durations_need_a_unit() {
        assert_eq!(parse_duration("30s"), Ok(Duration::from_secs(30)));
        assert_eq!(parse_duration("30m"), Ok(Duration::from_secs(1800)));
        assert_eq!(parse_duration("1500ms"), Ok(Duration::from_millis(1500)));
        assert!(parse_duration("30").is_err());
        assert!(parse_duration("0s").is_err());
        assert!(parse_duration("soon").is_err());
    }

    #[test]
    fn the_summary_carries_counts_only() {
        let mut soak = Soak::new();
        soak.events(3);
        soak.frames(16);
        soak.write_error();
        soak.reconnect();
        let summary = soak.summary(Duration::from_secs(2));
        assert_eq!(
            summary,
            "soak: 2.0s events 3 frames 16 write_errors 1 reconnects 1"
        );
        assert!(!summary.contains('/'), "no paths in the summary");
    }
}
