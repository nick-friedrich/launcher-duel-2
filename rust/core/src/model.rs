//! What the launcher shows and what each key does. The two apps only draw this.
use crate::{Clip, Clipboard, Entry, calculate, copy, open, score, search};

pub const WIDTH: f32 = 680.0;
pub const FIELD_HEIGHT: f32 = 60.0;
pub const ROW_HEIGHT: f32 = 48.0;
pub const PADDING: f32 = 8.0;
pub const EMOJI_COLUMNS: usize = 10;
pub const EMOJI_ROW_HEIGHT: f32 = 66.0;
const EMOJI_ROWS: usize = 7;
/// macOS 27.2 has no glyphs for these yet.
const NOT_ON_MACOS_27: emojis::UnicodeVersion = emojis::UnicodeVersion::new(18, 0);
const APP_ROWS: usize = 7;
const CLIP_ROWS: usize = 8;
/// Field, separator and the padding around the results.
const CHROME: f32 = FIELD_HEIGHT + 1.0 + 2.0 * PADDING;
pub const MAX_HEIGHT: f32 = CHROME + EMOJI_ROWS as f32 * EMOJI_ROW_HEIGHT;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Apps,
    Clipboard,
    Emoji,
}

impl Mode {
    pub fn title(self) -> &'static str {
        match self {
            Mode::Apps => "Apps",
            Mode::Clipboard => "Clipboard History",
            Mode::Emoji => "Emoji Picker",
        }
    }

    pub fn placeholder(self) -> &'static str {
        match self {
            Mode::Apps => "Search apps or calculate…",
            Mode::Clipboard => "Search the clipboard…",
            Mode::Emoji => "Search emoji…",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    App(usize),
    Command(Mode),
    Answer(String),
    Clip(usize),
    Emoji(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    /// Nothing to do.
    Stay,
    /// The mode changed and the query is empty now, so clear the text field.
    Switched,
    Hide,
}

pub struct Model {
    pub entries: Vec<Entry>,
    pub clips: Vec<Clip>,
    pub items: Vec<Item>,
    pub picked: usize,
    pub mode: Mode,
    query: String,
    clipboard: Clipboard,
}

impl Model {
    pub fn new(entries: Vec<Entry>, clipboard: Clipboard) -> Self {
        let mut model = Self {
            entries,
            clips: Vec::new(),
            items: Vec::new(),
            picked: 0,
            mode: Mode::Apps,
            query: String::new(),
            clipboard,
        };
        model.reset();
        model
    }

    /// The installed apps. With LAUNCHER_DEMO set, the clipboard is made up.
    pub fn load() -> Self {
        let demo = std::env::var_os("LAUNCHER_DEMO").is_some();
        Self::new(crate::installed(), if demo { Clipboard::demo() } else { Clipboard::watch() })
    }

    /// Back to an empty app search, for when the panel opens.
    pub fn reset(&mut self) {
        self.switch(Mode::Apps);
    }

    fn switch(&mut self, mode: Mode) {
        self.mode = mode;
        self.clips = self.clipboard.clips();
        self.set_query("");
    }

    pub fn set_query(&mut self, query: &str) {
        self.query = query.to_owned();
        self.picked = 0;
        self.items = match self.mode {
            Mode::Apps => self.apps(),
            Mode::Clipboard => {
                let needle = query.trim().to_lowercase();
                let found = self.clips.iter().enumerate().filter(|(_, clip)| match clip {
                    Clip::Text(text) => text.to_lowercase().contains(&needle),
                    Clip::Image { .. } => clip.title().to_lowercase().contains(&needle),
                });
                found.map(|(i, _)| Item::Clip(i)).take(CLIP_ROWS).collect()
            }
            Mode::Emoji => {
                let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
                emojis::iter()
                    .filter(|e| e.unicode_version() < NOT_ON_MACOS_27)
                    .filter(|e| {
                        words.iter().all(|w| {
                            e.name().to_lowercase().contains(w) || e.shortcodes().any(|s| s.contains(w.as_str()))
                        })
                    })
                    .map(|e| Item::Emoji(e.as_str()))
                    .collect()
            }
        };
    }

    fn apps(&self) -> Vec<Item> {
        let mut items: Vec<Item> = calculate(&self.query).map(Item::Answer).into_iter().collect();
        let commands = [Mode::Clipboard, Mode::Emoji];
        items.extend(commands.into_iter().filter(|m| score(m.title(), &self.query).is_some()).map(Item::Command));
        let apps = search(&self.entries, &self.query, APP_ROWS).into_iter().map(Item::App);
        if self.query.trim().is_empty() {
            items.extend(apps);
        } else {
            // A better matching app goes above the commands.
            let value = |item: &Item| match item {
                Item::App(i) => score(&self.entries[*i].name, &self.query),
                Item::Command(m) => score(m.title(), &self.query),
                _ => Some(i32::MAX),
            };
            items.extend(apps);
            items.sort_by_key(|item| std::cmp::Reverse(value(item)));
        }
        items.truncate(APP_ROWS);
        items
    }

    /// The panel's height for what it shows now.
    pub fn height(&self) -> f32 {
        match self.mode {
            Mode::Apps => CHROME + self.items.len().max(1) as f32 * ROW_HEIGHT,
            Mode::Clipboard => CHROME + CLIP_ROWS as f32 * ROW_HEIGHT,
            Mode::Emoji => MAX_HEIGHT,
        }
    }

    pub fn emoji_rows(&self) -> usize {
        self.items.len().div_ceil(EMOJI_COLUMNS)
    }

    /// Moves the selection. Returns false if this key means nothing here.
    pub fn step(&mut self, right: isize, down: isize) -> bool {
        let count = self.items.len() as isize;
        if self.mode != Mode::Emoji && right != 0 {
            return false;
        }
        if count == 0 {
            return true;
        }
        let picked = self.picked as isize;
        self.picked = if self.mode == Mode::Emoji {
            let next = picked + right + down * EMOJI_COLUMNS as isize;
            if (0..count).contains(&next) { next } else { picked }
        } else {
            (picked + down).rem_euclid(count)
        } as usize;
        true
    }

    /// Enter, or a click on the picked item.
    pub fn activate(&mut self) -> Outcome {
        match self.items.get(self.picked).cloned() {
            None => return Outcome::Stay,
            Some(Item::Command(mode)) => {
                self.switch(mode);
                return Outcome::Switched;
            }
            Some(Item::App(i)) => open(&self.entries[i].path),
            Some(Item::Answer(text)) => copy(&Clip::Text(text.into())),
            Some(Item::Clip(i)) => copy(&self.clips[i]),
            Some(Item::Emoji(emoji)) => copy(&Clip::Text(emoji.into())),
        }
        Outcome::Hide
    }

    /// Escape: back to the apps first, then hide.
    pub fn back(&mut self) -> Outcome {
        if self.mode == Mode::Apps {
            return Outcome::Hide;
        }
        self.switch(Mode::Apps);
        Outcome::Switched
    }

    pub fn picked_clip(&self) -> Option<&Clip> {
        match self.items.get(self.picked) {
            Some(Item::Clip(i)) => self.clips.get(*i),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> Model {
        let entries = ["Emacs", "Safari", "System Settings"]
            .map(|n| Entry { name: n.into(), path: Default::default(), icon_png: vec![] });
        Model::new(entries.into(), Clipboard::demo())
    }

    #[test]
    fn answers_come_first_and_shrink_the_panel() {
        let mut m = model();
        let full = m.height();
        m.set_query("6*7");
        assert_eq!(m.items, [Item::Answer("42".into())]);
        assert!(m.height() < full);
    }

    #[test]
    fn a_better_app_goes_above_a_command() {
        let mut m = model();
        m.set_query("em");
        assert_eq!(m.items[0], Item::App(0));
        m.set_query("emoji");
        assert_eq!(m.items[0], Item::Command(Mode::Emoji));
    }

    #[test]
    fn commands_switch_and_escape_goes_back() {
        let mut m = model();
        assert_eq!(m.activate(), Outcome::Switched);
        assert_eq!(m.mode, Mode::Clipboard);
        assert!(matches!(m.picked_clip(), Some(Clip::Image { .. })));
        m.set_query("oat");
        assert_eq!(m.items.len(), 1);
        assert_eq!(m.back(), Outcome::Switched);
        assert_eq!(m.back(), Outcome::Hide);
    }

    #[test]
    fn the_emoji_grid_moves_both_ways_and_stops_at_the_edges() {
        let mut m = model();
        assert!(!m.step(1, 0), "left and right belong to the text field in a list");
        m.set_query("emoji");
        m.activate();
        assert!(m.items.len() > 1500);
        m.step(0, -1);
        assert_eq!(m.picked, 0);
        m.step(1, 1);
        assert_eq!(m.picked, EMOJI_COLUMNS + 1);
        m.set_query("thumbs up");
        assert_eq!(m.items[0], Item::Emoji("👍"));
    }
}
