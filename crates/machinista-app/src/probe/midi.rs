//! MIDI notes in and out (ticket 0135). Clock, sync and MPE stay for the sequencing milestone.
//!
//! The parser is transport-free so tests cover note on/off, velocity 0, running status and channel
//! separation; `midir` only supplies the ports.

/// One note event from the parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoteEvent {
    /// 0-based MIDI channel.
    pub channel: u8,
    /// Note number 0-127.
    pub note: u8,
    /// Velocity 1-127 for on, 0 for off.
    pub velocity: u8,
    /// True for note on, false for note off (including velocity 0).
    pub on: bool,
}

/// The scientific note name, with middle C as C4.
pub fn note_name(note: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let name = NAMES[usize::from(note % 12)];
    let octave = i16::from(note) / 12 - 1;
    format!("{name}{octave}")
}

/// The probe console line for a note.
pub fn line(event: &NoteEvent) -> String {
    format!(
        "midi {} {} velocity {} channel {}",
        if event.on { "note_on " } else { "note_off" },
        note_name(event.note),
        event.velocity,
        event.channel + 1
    )
}

/// A streaming MIDI parser: status bytes, running status and realtime bytes.
#[derive(Debug, Default)]
pub struct MidiParser {
    running: Option<u8>,
    data: Vec<u8>,
}

fn expected_data(status: u8) -> usize {
    match status & 0xF0 {
        0xC0 | 0xD0 => 1,
        _ => 2,
    }
}

impl MidiParser {
    /// A parser with no running status.
    pub fn new() -> MidiParser {
        MidiParser::default()
    }

    /// Feed bytes; returns every complete note event in order.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<NoteEvent> {
        let mut events = Vec::new();
        for byte in bytes {
            if *byte >= 0xF8 {
                // Realtime clock/active sensing: no data bytes, never interrupts running status.
                continue;
            }
            if *byte == 0xF0 || *byte == 0xF7 {
                self.running = None;
                self.data.clear();
                continue;
            }
            if *byte >= 0x80 {
                if !(0x80..=0xEF).contains(byte) {
                    // System common messages end running status.
                    self.running = None;
                    self.data.clear();
                    continue;
                }
                self.running = Some(*byte);
                self.data.clear();
                continue;
            }
            let Some(status) = self.running else {
                continue;
            };
            self.data.push(*byte);
            if self.data.len() < expected_data(status) {
                continue;
            }
            let data = std::mem::take(&mut self.data);
            match status & 0xF0 {
                0x80 => events.push(NoteEvent {
                    channel: status & 0x0F,
                    note: data[0] & 0x7F,
                    velocity: 0,
                    on: false,
                }),
                0x90 => {
                    let velocity = data[1] & 0x7F;
                    events.push(NoteEvent {
                        channel: status & 0x0F,
                        note: data[0] & 0x7F,
                        velocity,
                        on: velocity > 0,
                    });
                }
                _ => {}
            }
        }
        events
    }
}

/// The `probe midi` summary line for the ports of one direction.
pub fn ports_line(direction: &str, names: &[String]) -> String {
    if names.is_empty() {
        format!("midi {direction}: none")
    } else {
        format!("midi {direction}: {}", names.join("; "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_names_follow_middle_c_at_c4() {
        assert_eq!(note_name(60), "C4");
        assert_eq!(note_name(69), "A4");
        assert_eq!(note_name(0), "C-1");
        assert_eq!(note_name(127), "G9");
    }

    #[test]
    fn on_off_and_velocity_zero() {
        let mut parser = MidiParser::new();
        let events = parser.push(&[0x90, 60, 100]);
        assert_eq!(events.len(), 1);
        assert!(events[0].on);
        assert_eq!(events[0].velocity, 100);
        assert_eq!(events[0].channel, 0);

        assert!(!parser.push(&[0x90, 60, 0])[0].on, "velocity 0 is note off");
        assert!(!parser.push(&[0x80, 60, 0])[0].on);
    }

    #[test]
    fn running_status_is_accepted() {
        let mut parser = MidiParser::new();
        let events = parser.push(&[0x90, 60, 100, 62, 90, 64, 0]);
        assert_eq!(events.len(), 3);
        assert_eq!(events[1].note, 62);
        assert!(events[1].on);
        assert!(!events[2].on);
    }

    #[test]
    fn channels_are_separate() {
        let mut parser = MidiParser::new();
        let events = parser.push(&[0x90, 60, 100, 0x91, 60, 100]);
        assert_eq!(events[0].channel, 0);
        assert_eq!(events[1].channel, 1);
    }

    #[test]
    fn realtime_bytes_do_not_break_running_status() {
        let mut parser = MidiParser::new();
        let events = parser.push(&[0x90, 60, 100, 0xF8, 62, 100]);
        assert_eq!(events.len(), 2);
        assert_eq!(events[1].note, 62);
    }

    #[test]
    fn a_message_split_across_pushes_is_joined() {
        let mut parser = MidiParser::new();
        assert!(parser.push(&[0x90, 60]).is_empty());
        assert_eq!(parser.push(&[100]).len(), 1);
    }

    #[test]
    fn the_ports_line_is_clear_when_empty() {
        assert_eq!(ports_line("inputs", &[]), "midi inputs: none");
        assert_eq!(
            ports_line("outputs", &["Keyboard".to_owned()]),
            "midi outputs: Keyboard"
        );
    }
}
