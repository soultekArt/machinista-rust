//! MK2 controller screen layouts, ported from the original Fokus V2 renderer.
//!
//! The renderer is a pure function of a [`ScreenState`] snapshot: no filesystem, audio or controller
//! I/O happens here. Golden frames under `fixtures/controller/` are generated from the original
//! Python renderer by `fixtures/generate_controller.py`.

use super::display::{HEIGHT, WIDTH};
use super::fonts::{self, Font};
use crate::DisplayFrame;

/// Logical MK2 display width/height.
pub const W: usize = WIDTH as usize;
/// Logical MK2 display height.
pub const H: usize = HEIGHT as usize;

/// One page name used by the controller state and the screen renderer.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    /// Control home / live status.
    Pad,
    /// Group cards.
    Group,
    /// Pad mute view.
    Mute,
    /// Pad solo view.
    Solo,
    /// Scene tiles.
    Scene,
    /// Pattern tiles.
    Pattern,
    /// Song order.
    Song,
    /// Clip arranger timeline.
    ClipArranger,
    /// Sample browser.
    Browse,
    /// Preset load list.
    PresetLoad,
    /// Step editor.
    Step,
    /// Event property editor.
    Event,
    /// Pattern grid (pad view).
    PatternGrid,
    /// Grid edit (event properties).
    GridEdit,
    /// Project screen.
    Project,
    /// Confirmation dialog.
    Confirm,
    /// Tempo page.
    Tempo,
    /// Grid/swing/quantize options.
    Options,
    /// Record settings (count-in/metronome/quantize).
    RecordSettings,
    /// Unknown page, rendered as a safe blank frame.
    #[default]
    Unknown,
}

impl Page {
    /// Page name matching the original renderer strings.
    pub fn as_str(self) -> &'static str {
        match self {
            Page::Pad => "PAD",
            Page::Group => "GROUP",
            Page::Mute => "MUTE",
            Page::Solo => "SOLO",
            Page::Scene => "SCENE",
            Page::Pattern => "PATTERN",
            Page::Song => "SONG",
            Page::ClipArranger => "CLIP ARRANGER",
            Page::Browse => "BROWSE",
            Page::PresetLoad => "PRESET LOAD",
            Page::Step => "STEP",
            Page::Event => "EVENT",
            Page::PatternGrid => "PATTERN GRID",
            Page::GridEdit => "GRID EDIT",
            Page::Project => "PROJECT",
            Page::Confirm => "CONFIRM",
            Page::Tempo => "TEMPO",
            Page::Options => "OPTIONS",
            Page::RecordSettings => "RECORD SETTINGS",
            Page::Unknown => "UNKNOWN",
        }
    }

    /// Parse a page name.
    pub fn from_name(name: &str) -> Page {
        match name {
            "PAD" => Page::Pad,
            "GROUP" => Page::Group,
            "MUTE" => Page::Mute,
            "SOLO" => Page::Solo,
            "SCENE" => Page::Scene,
            "PATTERN" => Page::Pattern,
            "SONG" => Page::Song,
            "CLIP ARRANGER" => Page::ClipArranger,
            "BROWSE" => Page::Browse,
            "PRESET LOAD" => Page::PresetLoad,
            "STEP" => Page::Step,
            "EVENT" => Page::Event,
            "PATTERN GRID" => Page::PatternGrid,
            "GRID EDIT" => Page::GridEdit,
            "PROJECT" => Page::Project,
            "CONFIRM" => Page::Confirm,
            "TEMPO" => Page::Tempo,
            "OPTIONS" => Page::Options,
            "RECORD SETTINGS" => Page::RecordSettings,
            _ => Page::Unknown,
        }
    }

    /// Whether this is one of the control pages (PAD/CHANNEL/... in the original).
    pub fn is_control(self) -> bool {
        matches!(self, Page::Pad)
    }
}

/// One field in the encoder footer.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct Field {
    /// Label shown above the value.
    pub label: String,
    /// Value shown below the label.
    pub value: String,
}

impl Field {
    /// Construct a footer field.
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Field {
        Field {
            label: label.into(),
            value: value.into(),
        }
    }
}

/// One tile in a matrix view.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Tile {
    /// Tile label.
    pub label: String,
    /// Whether the tile has content.
    pub present: bool,
    /// Whether the tile is selected.
    pub selected: bool,
}

impl Tile {
    /// Build a tile.
    pub fn new(label: impl Into<String>, present: bool, selected: bool) -> Tile {
        Tile {
            label: label.into(),
            present,
            selected,
        }
    }
}

/// Pad status in MUTE/SOLO/SELECT views.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PadStatus {
    /// Selected state.
    pub selected: bool,
    /// Focused state.
    pub focused: bool,
    /// Audible state.
    pub audible: bool,
    /// Held state.
    pub held: bool,
}

/// One group card in the GROUP view.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct GroupCard {
    /// Group letter.
    pub label: String,
    /// Whether the group has content.
    pub present: bool,
    /// Whether this is the current group.
    pub selected: bool,
}

/// One group status row.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct GroupStatus {
    /// Group label.
    pub label: String,
    /// Muted.
    pub muted: bool,
    /// Soloed.
    pub solo: bool,
    /// Focused/current.
    pub focused: bool,
    /// Audible.
    pub audible: bool,
}

/// Song arrangement view.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct ArrangementView {
    /// Scene indices in the song.
    pub song: Vec<usize>,
    /// Selected entry.
    pub index: usize,
    /// Playing entry.
    pub play: Option<usize>,
}

/// One grid cell.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GridCell {
    /// Column is within the pattern.
    pub valid: bool,
    /// Event present.
    pub present: bool,
    /// Event selected.
    pub selected: bool,
    /// Cursor on this cell.
    pub cursor: bool,
}

/// One row of the pattern grid.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct GridRow {
    /// Row caption.
    pub caption: String,
    /// Focused row.
    pub focused: bool,
    /// Cells.
    pub cells: Vec<GridCell>,
}

/// Pattern grid view.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Default)]
pub struct GridView {
    /// Footer.
    pub footer: String,
    /// Rows.
    pub rows: Vec<GridRow>,
    /// First visible step.
    pub first: usize,
    /// Last visible step.
    pub last: usize,
    /// Follow playback.
    pub follow: bool,
    /// Visible columns.
    pub columns: usize,
    /// Playhead x.
    pub playhead: Option<f64>,
}

/// One browser entry.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct BrowserEntry {
    /// Display label.
    pub label: String,
    /// Folder flag.
    pub folder: bool,
}

/// Sample browser view.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct BrowserView {
    /// Folder title.
    pub title: String,
    /// Entries.
    pub entries: Vec<BrowserEntry>,
    /// Selected index.
    pub index: usize,
    /// Prehear flag.
    pub prehear: bool,
    /// Sound target label.
    pub sample_target: String,
    /// Error to show as a message.
    pub error: String,
}

/// Utility screen rows.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct UtilityView {
    /// Header line.
    pub header: String,
    /// Body rows.
    pub body: Vec<String>,
    /// Footer line on the left display.
    pub footer: String,
}

/// Selected clip summary.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Default)]
pub struct ClipSummary {
    /// Group.
    pub group: usize,
    /// Pattern.
    pub pattern: usize,
    /// Start tick.
    pub start: f64,
    /// Length in ticks.
    pub length: f64,
    /// Offset in ticks.
    pub offset: f64,
    /// Linked clips count.
    pub links: usize,
}

/// Clip arranger state.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Default)]
pub struct ClipArrangerView {
    /// First visible tick.
    pub first: f64,
    /// Last visible tick.
    pub last: f64,
    /// Groups shown.
    pub groups: Vec<(usize, String)>,
    /// Clips: group, start, length, id, selected.
    pub clips: Vec<(usize, f64, f64, String, bool)>,
    /// Selected clip.
    pub selected: Option<ClipSummary>,
    /// Arranger group.
    pub group: usize,
    /// Cursor tick.
    pub cursor: f64,
    /// Playback phase.
    pub phase: Option<f64>,
    /// Follow flag.
    pub follow: bool,
    /// Eight fields.
    pub rows: Vec<Field>,
    /// Selected field.
    pub field: usize,
}

/// Complete immutable screen snapshot passed to the renderer.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct ScreenState {
    /// Current page.
    pub page: Page,
    /// Current group (0-based).
    pub group: usize,
    /// Project name.
    pub project: String,
    /// Live tempo in BPM.
    pub tempo: f64,
    /// Live position string (`bar:beat:sixteenth`).
    pub position: String,
    /// Transport title string (`STOP P01 1/1 BAR`).
    pub transport: String,
    /// Transport playing.
    pub playing: bool,
    /// Pattern recording armed or active.
    pub recording: bool,
    /// Count-in running.
    pub count_in: bool,
    /// Metronome enabled.
    pub metronome: bool,
    /// Whether the current utility page belongs to the settings views.
    pub settings_page: bool,
    /// Selected pattern index.
    pub pattern: usize,
    /// Selected pad index.
    pub pad: usize,
    /// Selected scene index.
    pub scene: usize,
    /// Eight softkeys.
    pub keys: Vec<String>,
    /// Active left softkeys.
    pub active_left: Vec<usize>,
    /// Active right softkeys.
    pub active_right: Vec<usize>,
    /// Title.
    pub title: String,
    /// Detail.
    pub detail: String,
    /// Choice/right title override.
    pub choice: Option<String>,
    /// Headings.
    pub headings: (String, String),
    /// Page index.
    pub page_index: usize,
    /// Page total.
    pub page_total: usize,
    /// Fields.
    pub fields: Vec<Option<Field>>,
    /// Message.
    pub message: String,
    /// Whether the PAD control page has the mono-channel branch.
    pub has_channel_art: bool,
    /// Channel modules.
    pub channel_modules: Option<Vec<String>>,
    /// Selected channel module.
    pub channel_module: Option<String>,
    /// Signal route.
    pub signal_route: Option<(String, String)>,
    /// Group cards.
    pub group_cards: Option<Vec<GroupCard>>,
    /// Group status rows.
    pub group_status: Vec<GroupStatus>,
    /// Tiles.
    pub tiles: Option<Vec<Tile>>,
    /// Pad status.
    pub pad_status: Option<Vec<PadStatus>>,
    /// Song arrangement.
    pub arrangement: Option<ArrangementView>,
    /// Steps.
    pub steps: Option<Vec<bool>>,
    /// Step bank.
    pub step_bank: usize,
    /// Step cell count.
    pub step_cell_count: usize,
    /// Playing step cell.
    pub step_play_cell: Option<usize>,
    /// Fixed velocity.
    pub fixed_velocity: bool,
    /// Follow flag.
    pub follow: bool,
    /// Pattern grid.
    pub grid: Option<GridView>,
    /// Browser.
    pub browser: Option<BrowserView>,
    /// Utility.
    pub utility: Option<UtilityView>,
    /// Clip arranger.
    pub clip_arranger: Option<ClipArrangerView>,
    /// Optional selected field highlight (grid/footer).
    pub extra_mode: Option<String>,
}

impl ScreenState {
    /// Ensure an eight-key list and eight-field list, padding with blanks.
    pub fn normalized(&self) -> ScreenState {
        let mut clone = self.clone();
        clone.keys.resize(8, String::new());
        clone.fields.resize(8, None);
        clone
    }
}

struct Canvas {
    w: usize,
    p: Vec<u8>,
    bg: u8,
    ink: u8,
}

impl Canvas {
    fn new(w: usize) -> Canvas {
        let ink = if w == 128 { 0 } else { 1 };
        Canvas {
            w,
            p: vec![1 - ink; w * H],
            bg: 1 - ink,
            ink,
        }
    }

    fn rect(&mut self, x: i32, y: i32, width: i32, height: i32, ink: Option<u8>, fill: bool) {
        let ink = ink.unwrap_or(self.ink);
        let w = self.w as i32;
        let y0 = y.max(1);
        let y1 = (y + height).min(63);
        let x0 = x.max(1);
        let x1 = (x + width).min(w - 1);
        for yy in y0..y1 {
            for xx in x0..x1 {
                if fill || yy == y || yy == y + height - 1 || xx == x || xx == x + width - 1 {
                    self.p[(yy as usize) * self.w + (xx as usize)] = ink;
                }
            }
        }
    }

    fn line(&mut self, x: f64, y: f64, xx: f64, yy: f64, ink: Option<u8>) {
        let n = ((xx - x).abs().max((yy - y).abs())).max(1.0);
        let n = n as i64;
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let px = (x + (xx - x) * t).round_ties_even() as i32;
            let py = (y + (yy - y) * t).round_ties_even() as i32;
            self.rect(px, py, 1, 1, ink, true);
        }
    }

    fn digit_width(&self, font: Font) -> usize {
        ('0'..='9')
            .map(|c| {
                fonts::glyph(font, c)
                    .split('|')
                    .next()
                    .unwrap_or("000")
                    .len()
            })
            .max()
            .unwrap_or(3)
    }

    fn text_width(&self, value: &str, font: Font) -> usize {
        let value = display_text(value).to_uppercase();
        let digit = self.digit_width(font);
        let mut width = 0usize;
        for (index, c) in value.chars().enumerate() {
            let cell = if c.is_ascii_digit() {
                digit
            } else {
                fonts::glyph(font, c)
                    .split('|')
                    .next()
                    .unwrap_or("000")
                    .len()
            };
            if index > 0 {
                width += 1;
            }
            width += cell;
        }
        width
    }

    #[allow(clippy::too_many_arguments)]
    fn text_raw(
        &mut self,
        x: i32,
        y: i32,
        value: &str,
        limit: Option<i32>,
        font: Font,
        ink: Option<u8>,
        center: Option<i32>,
    ) {
        // FokusMK2 Canvas.text pre-elides with an ellipsis when a whole glyph does not fit.
        let mut value = display_text(value).to_uppercase();
        if let Some(limit) = limit
            && self.text_width(&value, font) > limit.max(0) as usize
        {
            while !value.is_empty()
                && self.text_width(&format!("{value}..."), font) > limit.max(0) as usize
            {
                value.pop();
            }
            value.push_str("...");
        }
        let limit = limit.unwrap_or((self.w as i32 - x - 2).max(0));
        while !value.is_empty() && self.text_width(&value, font) > limit.max(0) as usize {
            value.pop();
        }
        let width_for = |c: char, digit: usize| -> usize {
            if c.is_ascii_digit() {
                digit
            } else {
                fonts::glyph(font, c)
                    .split('|')
                    .next()
                    .unwrap_or("000")
                    .len()
            }
        };
        let digit = self.digit_width(font);
        let mut x = x;
        if let Some(center) = center {
            let total = self.text_width(&value, font) as i32;
            x = x.max(center - total / 2);
        }
        for c in value.chars() {
            let rows: Vec<&str> = fonts::glyph(font, c).split('|').collect();
            for (yy, row) in rows.iter().enumerate() {
                for (xx, bit) in row.chars().enumerate() {
                    if bit == '1' {
                        self.rect(x + xx as i32, y + yy as i32, 1, 1, ink, true);
                    }
                }
            }
            x += width_for(c, digit) as i32 + 1;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn fitted(
        &mut self,
        x: i32,
        y: i32,
        value: &str,
        limit: i32,
        font: Font,
        ink: Option<u8>,
        center: Option<i32>,
    ) {
        let mut value = display_text(value);
        if self.text_width(&value, font) > limit.max(0) as usize {
            let chars: Vec<char> = value.chars().collect();
            let mut left = chars.len().div_ceil(2);
            let mut right = chars.len() - left;
            while left + right > 0 {
                let mut candidate: String = chars[..left].iter().collect();
                candidate.push_str("...");
                if right > 0 {
                    candidate.extend(chars[chars.len() - right..].iter());
                }
                if self.text_width(&candidate, font) <= limit.max(0) as usize {
                    value = candidate;
                    break;
                }
                if left > right {
                    left -= 1;
                } else {
                    right -= 1;
                }
            }
            if value == display_text(&value)
                && self.text_width(&value, font) > limit.max(0) as usize
            {
                // fall through; text_raw will trim the tail if needed
            }
        }
        self.text_raw(x, y, &value, Some(limit), font, ink, center);
    }

    fn header(&mut self, keys: &[String], active: &[usize]) {
        for (i, key) in keys.iter().take(4).enumerate() {
            if key.is_empty() || key == "-" {
                continue;
            }
            let x = 2 + i as i32 * 63;
            let chosen = active.contains(&i);
            if chosen {
                self.rect(x, 1, 61, 10, None, true);
            }
            let font = bold_font(self, key, 57);
            let ink = Some(if chosen { self.bg } else { self.ink });
            self.fitted(x + 2, 3, key, 57, font, ink, Some(x + 30));
        }
        self.rect(2, 12, 252, 1, None, true);
    }

    fn title(&mut self, title: &str, detail: &str, compact: bool) {
        self.rect(2, 14, 252, 9, Some(self.bg), true);
        let font = if compact {
            Font::Regular5
        } else {
            Font::Regular7
        };
        let y = if compact { 14 } else { 15 };
        let detail_clean = display_text(detail);
        let space = if detail.is_empty() {
            0
        } else {
            (self.text_width(&detail_clean, Font::Regular5) + 6).min(116)
        };
        let limit = 248 - space as i32;
        self.fitted(4, y, title, limit, font, None, None);
        if !detail.is_empty() {
            self.fitted(
                252 - space as i32,
                if compact { 14 } else { 16 },
                &detail_clean,
                space as i32 - 2,
                Font::Regular5,
                None,
                None,
            );
        }
    }

    fn settings_rows(&mut self, rows: &[String], y: i32) {
        let any_selected = rows.iter().any(|row| row.starts_with('>'));
        for (i, row) in rows.iter().take(3).enumerate() {
            let selected = row.starts_with('>');
            let value = row.trim_start_matches(['>', ' ']).to_owned();
            let yy = y + i as i32 * 11;
            if selected {
                self.rect(3, yy - 1, 250, 10, None, true);
            }
            let font = if selected || (i == 0 && !any_selected) {
                Font::Bold7
            } else {
                Font::Regular7
            };
            let ink = Some(if selected { self.bg } else { self.ink });
            self.fitted(5, yy, &value, 246, font, ink, None);
        }
    }

    fn rows(&mut self, rows: &[String], y: i32, step: i32) {
        for (i, row) in rows.iter().enumerate() {
            let selected = row.starts_with('>');
            let value = row.trim_start_matches(['>', ' ']).to_owned();
            let yy = y + i as i32 * step;
            if selected {
                self.rect(3, yy - 1, 250, 7, None, true);
            }
            let ink = Some(if selected { self.bg } else { self.ink });
            self.fitted(5, yy, &value, 246, Font::Regular5, ink, None);
        }
    }

    fn message(&mut self, message: &str) {
        if !message.is_empty() {
            self.rect(3, 24, 250, 9, None, true);
            let ink = Some(self.bg);
            self.fitted(5, 26, message, 246, Font::Regular5, ink, None);
        }
    }

    fn header_base(&mut self, keys: &[String], active: &[usize]) {
        for (i, key) in keys.iter().take(4).enumerate() {
            if key.is_empty() || key == "-" {
                continue;
            }
            let x = 2 + i as i32 * 63;
            let chosen = active.contains(&i);
            if chosen {
                self.rect(x, 2, 61, 9, None, true);
            }
            let mut font = Font::Bold7;
            if self.text_width(key, font) > 59 {
                font = Font::Regular5;
            }
            let ink = Some(if chosen { self.bg } else { self.ink });
            self.text_raw(x + 1, 4, key, Some(59), font, ink, Some(x + 61 / 2));
        }
        self.rect(2, 12, 252, 1, None, true);
    }

    fn title_base(&mut self, title: &str, detail: &str) {
        self.rect(2, 15, 252, 8, Some(self.bg), true);
        let detail = display_text(detail);
        let space = if detail.is_empty() {
            0
        } else {
            (detail.len() as i32 * 6 + 3).min(128)
        };
        self.fitted(3, 16, title, 250 - space, Font::Regular7, None, None);
        if !detail.is_empty() {
            self.text_raw(
                256 - space,
                17,
                &detail,
                Some(space - 2),
                Font::Regular5,
                None,
                None,
            );
        }
    }

    fn finish(self) -> DisplayFrame {
        DisplayFrame::Mono {
            width: WIDTH,
            height: HEIGHT,
            pixels: self.p,
        }
    }
}

fn display_text(value: &str) -> String {
    let mut out = String::new();
    for c in value.chars() {
        match c {
            '‘' | '’' => out.push('\''),
            '“' | '”' => out.push('"'),
            '–' | '—' | '−' => out.push('-'),
            '…' => out.push_str("..."),
            'ø' => out.push('o'),
            'Ø' => out.push('O'),
            'æ' => out.push_str("ae"),
            'Æ' => out.push_str("AE"),
            'œ' => out.push_str("oe"),
            'Œ' => out.push_str("OE"),
            'ß' => out.push_str("ss"),
            'ł' => out.push('l'),
            'Ł' => out.push('L'),
            '♯' => out.push('#'),
            '♭' => out.push('b'),
            '→' => out.push('>'),
            '←' => out.push('<'),
            '×' => out.push('x'),
            '°' => out.push_str(" DEG"),
            _ => out.push(c),
        }
    }
    out.chars()
        .filter(|c| !is_combining(*c))
        .map(|c| if (' '..='~').contains(&c) { c } else { ' ' })
        .collect()
}

fn is_combining(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036f | 0x1ab0..=0x1aff | 0x1dc0..=0x1dff | 0x20d0..=0x20ff | 0xfe20..=0xfe2f)
}

fn bold_font(canvas: &Canvas, value: &str, width: i32) -> Font {
    if canvas.text_width(value, Font::Bold7) <= width.max(0) as usize {
        Font::Bold7
    } else {
        Font::Bold7Compact
    }
}

fn caption(label: &str) -> String {
    let upper = label.replace('_', " ").to_uppercase();
    match upper.as_str() {
        "PROBABILITY" => "PROB.".to_owned(),
        "COUNT BARS" => "COUNT-IN".to_owned(),
        "BRIGHTNESS" => "BRIGHT.".to_owned(),
        "PAD CURVE" => "CURVE".to_owned(),
        "TARGET SLOT" => "TARGET".to_owned(),
        "RECORD QUANTIZE" => "REC QUANT.".to_owned(),
        "SONG SCROLL" => "SCROLL".to_owned(),
        "SONG ZOOM" => "ZOOM".to_owned(),
        "MIDI CHANNEL" => "MIDI CH.".to_owned(),
        "AUDIO BUFFER" => "BUFFER".to_owned(),
        "FIRST SOUND" => "FIRST".to_owned(),
        "CHOKE GROUP" => "CHOKE".to_owned(),
        "METRO LEVEL" => "METRO LVL".to_owned(),
        "RESONANCE" => "RESON.".to_owned(),
        "HEADPHONE LEVEL" => "HEADPHONES".to_owned(),
        "SPEAKER LEVEL" => "SPEAKERS".to_owned(),
        "CHORD MODE" => "CHORD".to_owned(),
        "CHORD TYPE" => "TYPE".to_owned(),
        _ => upper,
    }
}

fn parameters(canvas: &mut Canvas, fields: &[Option<Field>]) {
    if !fields.iter().any(Option::is_some) {
        return;
    }
    let bg = canvas.bg;
    canvas.rect(2, 46, 252, 15, Some(bg), true);
    canvas.rect(2, 46, 252, 1, None, true);
    for (i, field) in fields.iter().enumerate().take(4) {
        let Some(field) = field else { continue };
        let x = 3 + i as i32 * 63;
        let label_text = caption(&field.label);
        canvas.fitted(
            x + 1,
            48,
            &label_text,
            58,
            Font::Regular5,
            None,
            Some(x + 29),
        );
        let value = field.value.clone();
        let font = bold_font(canvas, &value, 58);
        canvas.fitted(x + 1, 54, &value, 58, font, None, Some(x + 29));
    }
}

fn arrow(canvas: &mut Canvas, x: f64, y: f64, end: f64) {
    canvas.line(x, y, end, y, None);
    canvas.line(end - 3.0, y - 3.0, end, y, None);
    canvas.line(end - 3.0, y + 3.0, end, y, None);
}

fn folder(canvas: &mut Canvas, x: i32, y: i32, selected: bool) {
    let ink = Some(if selected { canvas.bg } else { canvas.ink });
    canvas.rect(x, y, 5, 2, ink, true);
    canvas.rect(x, y + 2, 10, 6, ink, false);
}

fn route(canvas: &mut Canvas, data: &(String, String), y: i32) {
    let (src, dst) = data;
    let w = canvas.w as i32;
    let left = (w - 28).max(0) / 2;
    let left = left.max(36);
    let right = w - left - 24;
    canvas.rect(4, y, left, 13, None, false);
    canvas.text_raw(7, y + 4, src, Some(left - 6), Font::Bold5, None, None);
    arrow(
        canvas,
        f64::from(5 + left),
        f64::from(y + 6),
        f64::from(16 + left),
    );
    canvas.rect(18 + left, y, right, 13, None, false);
    canvas.text_raw(
        21 + left,
        y + 4,
        dst,
        Some(right - 6),
        Font::Bold5,
        None,
        None,
    );
}

fn tiles(canvas: &mut Canvas, items: &[Tile], status: Option<&[PadStatus]>, mode: &str) {
    for (i, item) in items.iter().enumerate() {
        let x = 4 + (i % 4) as i32 * 62;
        let y = 24 + (3 - i / 4) as i32 * 8;
        let (selected, focused, audible, held) = match status.and_then(|s| s.get(i)) {
            Some(status) => (status.selected, status.focused, status.audible, status.held),
            None => (item.selected, false, true, false),
        };
        let mut label = item.label.clone();
        if status.is_some() {
            if selected && mode == "SELECT" {
                label.push_str(" +");
            } else if selected && mode == "MUTE" {
                label.push_str(" M");
            } else if selected && mode == "SOLO" {
                label.push_str(" S");
            }
        }
        let bg = canvas.bg;
        let ink = canvas.ink;
        if selected {
            canvas.rect(x, y, 59, 7, None, true);
        } else {
            canvas.rect(x, y, 59, 7, None, false);
            if !item.present {
                canvas.rect(x + 52, y + 3, 3, 1, None, true);
            }
        }
        canvas.text_raw(
            x + 2,
            y + 1,
            &label,
            Some(55),
            Font::Regular5,
            Some(if selected { bg } else { ink }),
            None,
        );
        if status.is_some() {
            if focused {
                canvas.rect(x - 2, y, 1, 7, None, true);
            }
            if held {
                canvas.rect(
                    x + 48,
                    y + 2,
                    3,
                    3,
                    Some(if selected { bg } else { ink }),
                    true,
                );
            }
            if item.present && !audible && mode != "SELECT" {
                canvas.rect(
                    x + 39,
                    y + 3,
                    6,
                    1,
                    Some(if selected { bg } else { ink }),
                    true,
                );
            }
        }
    }
}

fn render_clip_arranger(state: &ScreenState, clip: &ClipArrangerView) -> (Canvas, Canvas) {
    let mut p = Canvas::new(256);
    let mut q = Canvas::new(256);
    let keys: Vec<String> = state.keys.to_vec();
    p.header_base(&keys[..4], &state.active_left);
    q.header_base(&keys[4..], &state.active_right);
    p.title_base("CLIPS", &position_text(clip.cursor));
    let group_first = (clip.group / 4) * 4;
    let groups: Vec<&(usize, String)> = clip
        .groups
        .iter()
        .filter(|(g, _)| *g >= group_first && *g < group_first + 4)
        .collect();
    let x0 = 15.0;
    let span = (clip.last - clip.first).max(1.0);
    let width = 236.0;
    for (row, (g, label)) in groups.iter().enumerate() {
        let y = 26 + row as i32 * 5;
        p.text_raw(3, y, label, Some(11), Font::Regular5, None, None);
        for (cg, start, length, _id, selected) in &clip.clips {
            if *cg != *g {
                continue;
            }
            let left = x0 + (((*start - clip.first).max(0.0)) * width / span).round_ties_even();
            let right =
                x0 + (((*start + *length - clip.first).min(span)) * width / span).round_ties_even();
            let chosen = *selected;
            p.rect(
                left as i32,
                y,
                (right - left - 1.0).max(1.0) as i32,
                4,
                None,
                !chosen,
            );
            if chosen && right - left > 5.0 {
                p.rect(
                    left as i32 + 2,
                    y + 1,
                    (right - left - 5.0).max(1.0) as i32,
                    2,
                    None,
                    true,
                );
            }
        }
    }
    let phase = clip.phase.unwrap_or(clip.cursor);
    if clip.first <= phase && phase <= clip.last {
        let x = x0 + ((phase - clip.first) * width / span).round_ties_even();
        p.rect(x as i32, 25, 1, 21, None, true);
    }
    let selected_text = match &clip.selected {
        Some(selected) => format!("START {}", position_text(selected.start)),
        None => format!("ADD AT {}", position_text(clip.cursor)),
    };
    p.text_raw(4, 48, &selected_text, Some(244), Font::Regular5, None, None);
    q.title_base(
        &clip
            .selected
            .as_ref()
            .map(|s| format!("PATTERN {}", s.pattern + 1))
            .unwrap_or_else(|| "NO CLIP".to_owned()),
        "",
    );
    if let Some(selected) = &clip.selected {
        q.text_raw(
            4,
            27,
            &format!("LENGTH {}", duration_text(selected.length)),
            Some(246),
            Font::Regular5,
            None,
            None,
        );
        q.text_raw(
            4,
            37,
            &format!("OFFSET {}", position_text(selected.offset)),
            Some(246),
            Font::Regular5,
            None,
            None,
        );
        q.text_raw(
            4,
            47,
            &format!("LINKED / {} CLIPS", selected.links),
            Some(246),
            Font::Regular5,
            None,
            None,
        );
    } else {
        q.text_raw(
            4,
            28,
            "ADD OR COPY FROM SCENE SONG",
            Some(246),
            Font::Regular5,
            None,
            None,
        );
    }
    let rows: Vec<Option<Field>> = clip.rows.iter().cloned().map(Some).collect();
    parameters(&mut p, &rows[..rows.len().min(4)]);
    if rows.len() > 4 {
        parameters(&mut q, &rows[4..rows.len().min(8)]);
    }
    if !state.message.is_empty() {
        q.message(&state.message);
    }
    (p, q)
}

fn position_text(tick: f64) -> String {
    let tick = tick.max(0.0) as i64;
    format!(
        "{}:{}:{}",
        tick / 384 + 1,
        (tick % 384) / 96 + 1,
        (tick % 96) / 24 + 1
    )
}

fn duration_text(tick: f64) -> String {
    let tick = tick.max(0.0);
    if (tick % 384.0).abs() < 1e-9 {
        format!("{} BAR", tick / 384.0)
    } else {
        format!("{} BEAT", tick / 96.0)
    }
}

/// Render a snapshot into both MK2 displays (left, right).
pub fn render(state: &ScreenState) -> (DisplayFrame, DisplayFrame) {
    let state = state.normalized();
    if let Some(clip) = &state.clip_arranger {
        let (p, q) = render_clip_arranger(&state, clip);
        return (p.finish(), q.finish());
    }
    let mut p = Canvas::new(256);
    let mut q = Canvas::new(256);
    p.header(&state.keys[..4], &state.active_left);
    q.header(&state.keys[4..8], &state.active_right);
    p.title(&state.title, &state.detail, false);
    let counter = if state.page_total > 1 {
        format!("{}/{}", state.page_index + 1, state.page_total)
    } else {
        String::new()
    };
    let right_title = state
        .choice
        .as_ref()
        .filter(|choice| !choice.is_empty())
        .cloned()
        .or_else(|| {
            if state.headings.1.is_empty() {
                None
            } else {
                Some(state.headings.1.clone())
            }
        })
        .unwrap_or_else(|| state.page.as_str().to_owned());
    q.title(&right_title, &counter, false);

    if state.page.is_control() {
        if state.has_channel_art {
            let bg = p.bg;
            p.rect(2, 24, 252, 22, Some(bg), true);
        } else {
            p.text_raw(
                4,
                27,
                &state.headings.0,
                Some(246),
                Font::Regular5,
                None,
                None,
            );
        }
        if let Some(modules) = &state.channel_modules {
            let cell = 252 / modules.len().max(1) as i32;
            let bg = q.bg;
            q.rect(2, 14, 252, 9, Some(bg), true);
            for (i, module) in modules.iter().enumerate() {
                let x = 3 + i as i32 * cell;
                let selected = state.channel_module.as_deref() == Some(module.as_str());
                if selected {
                    q.rect(x, 14, cell - 3, 9, None, true);
                }
                let font = if selected {
                    Font::Bold7
                } else {
                    Font::Regular7
                };
                let ink = Some(if selected { q.bg } else { q.ink });
                q.fitted(
                    x + 2,
                    15,
                    module,
                    cell - 7,
                    font,
                    ink,
                    Some(x + (cell - 3) / 2),
                );
            }
            q.text_raw(
                4,
                25,
                &state.headings.0,
                Some(200),
                Font::Regular5,
                None,
                None,
            );
            if !counter.is_empty() {
                q.text_raw(220, 25, &counter, Some(30), Font::Regular5, None, None);
            }
        }
        if let Some(route_data) = &state.signal_route {
            let y = if state.channel_modules.is_some() {
                33
            } else {
                28
            };
            route(&mut q, route_data, y);
        }
    }

    if let Some(tiles_list) = &state.tiles {
        tiles(
            &mut q,
            tiles_list,
            state.pad_status.as_deref(),
            state.page.as_str(),
        );
        if let Some(pad_status) = &state.pad_status {
            let page = state.page.as_str();
            p.title(&format!("{page} / GROUP {}", state.group + 1), "", false);
            if matches!(state.page, Page::Mute | Page::Solo) {
                let count = pad_status.iter().filter(|status| status.selected).count();
                let noun = if state.page == Page::Mute {
                    "MUTES"
                } else {
                    "SOLOS"
                };
                p.text_raw(
                    5,
                    27,
                    &format!("{count} SOUND {noun}"),
                    Some(242),
                    Font::Bold7,
                    None,
                    None,
                );
                p.text_raw(
                    5,
                    37,
                    "GROUPS / M: MUTED / S: SOLO",
                    Some(242),
                    Font::Regular5,
                    None,
                    None,
                );
                for (i, group) in state.group_status.iter().enumerate() {
                    let x = 5 + i as i32 * 31;
                    let active = group.muted || group.solo;
                    p.rect(x, 46, 28, 13, None, active);
                    let label = format!(
                        "{}{}",
                        group.label,
                        if group.muted {
                            " M"
                        } else if group.solo {
                            " S"
                        } else if !group.audible {
                            " -"
                        } else {
                            ""
                        }
                    );
                    let ink = Some(if active { p.bg } else { p.ink });
                    p.text_raw(x + 2, 50, &label, Some(24), Font::Regular5, ink, None);
                    if group.focused {
                        p.rect(x, 60, 28, 1, None, true);
                    }
                }
            } else {
                let count = pad_status.iter().filter(|status| status.selected).count();
                p.text_raw(
                    5,
                    27,
                    &format!("{count} SELECTED"),
                    Some(242),
                    Font::Bold7,
                    None,
                    None,
                );
                p.text_raw(
                    5,
                    39,
                    "FILLED: ACTIVE / SIDE MARK: FOCUS",
                    Some(242),
                    Font::Regular5,
                    None,
                    None,
                );
                p.text_raw(
                    5,
                    51,
                    "+: SELECTED / DOT: HELD",
                    Some(242),
                    Font::Regular5,
                    None,
                    None,
                );
            }
        }
    }

    if state.page == Page::Step
        && let Some(steps) = &state.steps
    {
        for (i, on) in steps.iter().take(16).enumerate() {
            let x = 5 + i as i32 * 15;
            q.rect(x, 29, 12, 14, None, *on);
            if state.step_play_cell == Some(state.step_bank * 16 + i) {
                q.rect(x, 25, 12, 2, None, true);
            }
        }
        let end = (state.step_bank * 16 + 16).min(state.step_cell_count);
        p.text_raw(
            4,
            37,
            &format!("STEPS {}-{}", state.step_bank * 16 + 1, end),
            Some(246),
            Font::Regular5,
            None,
            None,
        );
    }

    if let Some(grid) = &state.grid {
        q.title("PATTERN EDITOR", &counter, true);
        p.text_raw(4, 29, &grid.footer, Some(246), Font::Regular5, None, None);
        p.text_raw(
            4,
            39,
            &format!(
                "STEPS {}-{} / FOLLOW {}",
                grid.first,
                grid.last,
                if grid.follow { "ON" } else { "OFF" }
            ),
            Some(246),
            Font::Regular5,
            None,
            None,
        );
        let columns = grid.columns.max(1) as i32;
        for (row_index, row) in grid.rows.iter().enumerate() {
            let y = 20 + row_index as i32 * 5;
            if row.focused {
                q.rect(2, y, 31, 5, None, true);
            }
            q.text_raw(
                3,
                y,
                &row.caption,
                Some(29),
                Font::Regular5,
                Some(if row.focused { q.bg } else { q.ink }),
                None,
            );
            for (col, cell) in row.cells.iter().enumerate() {
                if !cell.valid {
                    continue;
                }
                let x = 36 + (col as i32 * 212) / columns;
                let cellw = (212 / columns - 2).max(2);
                if cell.present {
                    q.rect(x + 1, y + 1, (cellw - 2).max(1), 3, None, true);
                }
                if cell.selected {
                    let bg = q.bg;
                    q.rect(x, y, cellw, 5, Some(bg), true);
                    q.rect(x, y, cellw, 5, None, false);
                }
                if cell.cursor {
                    q.rect(x, y, cellw, 5, None, false);
                }
                if col % 4 == 0 {
                    q.rect(x, y, 1, 5, None, true);
                }
            }
        }
        if let Some(head) = grid.playhead {
            let x = (36.0 + ((head - 29.0) / 96.0 * 212.0).round_ties_even()).clamp(36.0, 247.0)
                as usize;
            for y in 20..45 {
                let index = y * 256 + x;
                q.p[index] ^= 1;
            }
        }
    }

    if let Some(browser) = &state.browser {
        let first = browser.index.saturating_sub(1).min(browser.entries.len());
        p.title(
            &format!("LIBRARY / {}", browser.title),
            &browser.sample_target,
            false,
        );
        for (i, entry) in browser.entries.iter().skip(first).take(3).enumerate() {
            let yy = 24 + i as i32 * 7;
            let chosen = first + i == browser.index;
            if chosen {
                p.rect(3, yy, 250, 7, None, true);
            }
            let ink = Some(if chosen { p.bg } else { p.ink });
            if entry.folder {
                folder(&mut p, 5, yy, chosen);
            } else {
                p.rect(6, yy + 1, 6, 5, ink, false);
            }
            p.fitted(20, yy + 1, &entry.label, 229, Font::Bold5, ink, None);
        }
        q.title(
            &format!("PREHEAR {}", if browser.prehear { "ON" } else { "OFF" }),
            "",
            false,
        );
        if let Some(selected) = browser.entries.get(browser.index) {
            if selected.folder {
                folder(&mut q, 8, 30, false);
            }
            q.fitted(24, 31, &selected.label, 225, Font::Bold7, None, None);
        } else {
            q.fitted(24, 31, "EMPTY FOLDER", 225, Font::Bold7, None, None);
        }
    }

    if let Some(utility) = &state.utility {
        p.title(&utility.header, "", false);
        q.title(state.page.as_str(), &counter, false);
        let fourth_field = state.fields.iter().skip(4).any(Option::is_some);
        let body = if fourth_field {
            &utility.body[..utility.body.len().min(3)]
        } else {
            &utility.body[..utility.body.len().min(4)]
        };
        if state.settings_page && state.fields.iter().skip(4).all(Option::is_none) {
            q.settings_rows(body, 26);
        } else {
            q.rows(body, 24, 7);
        }
        p.fitted(4, 29, &utility.footer, 246, Font::Regular5, None, None);
        if utility.body.len() > 3 && fourth_field {
            p.fitted(4, 38, &utility.body[3], 246, Font::Regular5, None, None);
        }
    }

    if let Some(cards) = &state.group_cards {
        let bg = q.bg;
        q.rect(2, 24, 252, 37, Some(bg), true);
        for (i, card) in cards.iter().enumerate() {
            let x = 4 + (i % 4) as i32 * 63;
            let y = 25 + (i / 4) as i32 * 18;
            q.rect(x, y, 59, 16, None, card.selected);
            let ink = Some(if card.selected { q.bg } else { q.ink });
            q.text_raw(x + 3, y + 2, &card.label, Some(53), Font::Bold5, ink, None);
            let status = state.group_status.get(i);
            let text = if status.is_some_and(|s| s.muted) {
                "MUTED"
            } else if status.is_some_and(|s| s.solo) {
                "SOLO"
            } else if card.present {
                "LOADED"
            } else {
                "EMPTY"
            };
            q.text_raw(x + 3, y + 9, text, Some(53), Font::Regular5, ink, None);
        }
    }

    if let Some(arrangement) = &state.arrangement {
        let p_bg = p.bg;
        let q_bg = q.bg;
        p.rect(2, 24, 252, 22, Some(p_bg), true);
        q.rect(2, 24, 252, 22, Some(q_bg), true);
        let first = arrangement.index.saturating_sub(3);
        for (col, scene) in arrangement.song.iter().skip(first).take(8).enumerate() {
            let (canvas_bg, canvas_ink) = if col < 4 {
                (p.bg, p.ink)
            } else {
                (q.bg, q.ink)
            };
            let chosen = first + col == arrangement.index;
            let x = 4 + (col % 4) as i32 * 63;
            let target = if col < 4 { &mut p } else { &mut q };
            target.rect(x, 26, 58, 17, None, chosen);
            target.text_raw(
                x + 4,
                31,
                &format!("S{:02}", scene + 1),
                Some(50),
                Font::Bold7,
                Some(if chosen { canvas_bg } else { canvas_ink }),
                Some(x + 29),
            );
            if arrangement.play == Some(first + col) {
                target.rect(x, 44, 58, 1, None, true);
            }
        }
        if arrangement.song.is_empty() {
            p.text_raw(
                5,
                30,
                "EMPTY ARRANGEMENT",
                Some(240),
                Font::Bold7,
                None,
                None,
            );
        }
    }

    parameters(&mut p, &state.fields[..4]);
    parameters(&mut q, &state.fields[4..8]);
    if state.page.is_control() {
        p.rect(2, 46, 252, 1, None, true);
        q.rect(2, 46, 252, 1, None, true);
    }
    if !state.message.is_empty()
        && state.page != Page::ClipArranger
        && !matches!(state.page, Page::Unknown)
    {
        q.message(&state.message);
    }
    (p.finish(), q.finish())
}
