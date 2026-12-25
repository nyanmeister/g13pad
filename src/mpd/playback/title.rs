// SPDX-License-Identifier: GPL-3.0-or-later
//! The song and artist rows: each text is set once, in the pixel font or by the headless
//! font helper, and drawn from a tiny packed strip. The watcher never keeps an egui/font
//! atlas resident.
use super::small;
use crate::lcd::{Bitmap, W};
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    sync::{Arc, Condvar, Mutex},
    thread,
    time::{Duration, Instant},
};
/// What a text too wide for the panel does: `title WORD` in the `mpd` config file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Long {
    /// Cut between words into pages that stand still.
    #[default]
    Pages,
    /// Stands, slides to its end and stands there.
    Glide,
    /// Always moving, the end chased by the start.
    Scroll,
}
/// The `mpd` file in the config directory. A line it does not know changes nothing, and
/// the last of two that disagree wins.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Look {
    pub long: Long,
    /// `rows one`: artist and song share a row, and the last-played date has one.
    pub one_row: bool,
}
impl Look {
    pub fn load() -> Self {
        let text = std::fs::read_to_string(crate::config_dir().join("mpd"));
        Self::parse(&text.unwrap_or_default())
    }
    pub fn parse(text: &str) -> Self {
        let mut look = Self::default();
        for line in text.lines() {
            match line.split_whitespace().collect::<Vec<_>>()[..] {
                ["title", "pages"] => look.long = Long::Pages,
                ["title", "glide"] => look.long = Long::Glide,
                ["title", "scroll"] => look.long = Long::Scroll,
                ["rows", "one"] => look.one_row = true,
                ["rows", "two"] => look.one_row = false,
                _ => {}
            }
        }
        look
    }
    /// Whether the font helper sets `text`: when the pixel font cannot, and always for one
    /// row that scrolls, the screen's original look.
    fn wants_helper(self, text: &str) -> bool {
        let original = self.one_row && self.long == Long::Scroll;
        !text.is_empty() && (original || !small::covers(text))
    }
}
/// How long a text stands at each end of a glide, how long a pixel of movement takes, and
/// how long a page stands.
const HOLD: Duration = Duration::from_secs(2);
const PIXEL: Duration = Duration::from_millis(50);
const PAGE: Duration = Duration::from_secs(4);
pub(super) struct Strip {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
    /// The columns of each character, first to past the last. An empty one is a place
    /// where a line may break: a space, or beside a character of a script without spaces.
    pub glyphs: Vec<(usize, usize)>,
}
impl Strip {
    pub fn get(&self, x: usize, y: usize) -> bool {
        let bit = y * self.width + x;
        self.pixels[bit / 8] & (1 << (bit % 8)) != 0
    }
    /// Where each page starts and ends: as many whole words as fit the panel. Only a word
    /// wider than the panel is cut, between letters.
    pub fn pages(&self) -> Vec<(usize, usize)> {
        let mut pages: Vec<(usize, usize)> = Vec::new();
        let mut add = |start: usize, end: usize| match pages.last_mut() {
            Some(page) if end - page.0 <= W => page.1 = page.1.max(end),
            _ => pages.push((start, end)),
        };
        for word in self.glyphs.split(|(start, end)| start >= end) {
            let (Some(first), Some(last)) = (word.first(), word.last()) else {
                continue;
            };
            if last.1.saturating_sub(first.0) <= W {
                add(first.0, last.1.max(first.1));
            } else {
                word.iter().for_each(|(start, end)| add(*start, *end));
            }
        }
        pages
    }
    /// Draw the strip with its top at row `top`, as it stands once it has been up for `age`.
    pub fn draw(&self, bm: &mut Bitmap, top: usize, long: Long, age: Duration) {
        let steps = (age.as_millis() / PIXEL.as_millis()) as usize;
        let hold = (HOLD.as_millis() / PIXEL.as_millis()) as usize;
        let beyond = self.width.saturating_sub(W);
        // The first column shown, how many of them, and the width after which it repeats.
        let (start, shown, span) = match long {
            _ if beyond == 0 => (0, W, W),
            Long::Pages => {
                let pages = self.pages();
                let page = (age.as_millis() / PAGE.as_millis()) as usize % pages.len().max(1);
                let (start, end) = pages.get(page).copied().unwrap_or((0, W));
                (start, end - start, self.width)
            }
            Long::Glide => {
                let step = steps % (2 * hold + beyond);
                (step.saturating_sub(hold).min(beyond), W, self.width)
            }
            Long::Scroll => (steps % (self.width + W / 2), W, self.width + W / 2),
        };
        for y in 0..self.height {
            for x in 0..shown.min(W) {
                let column = (start + x) % span;
                bm.set(x, top + y, column < self.width && self.get(column, y));
            }
        }
    }
}
struct Row {
    text: String,
    /// Nothing yet while the font helper works on it.
    strip: Option<Strip>,
}
struct State {
    since: Instant,
    look: Look,
    rows: Vec<Row>,
    stop: bool,
}
impl State {
    fn pending(&self, text: &str) -> bool {
        self.rows
            .iter()
            .any(|r| r.strip.is_none() && r.text == text)
    }
}
pub(super) struct Rows {
    state: Arc<(Mutex<State>, Condvar)>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Rows {
    pub fn start() -> Self {
        let state = Arc::new((
            Mutex::new(State {
                since: Instant::now(),
                look: Look::default(),
                rows: Vec::new(),
                stop: false,
            }),
            Condvar::new(),
        ));
        let shared = state.clone();
        let worker = thread::spawn(move || loop {
            let mut state = shared.0.lock().unwrap();
            let text = loop {
                if state.stop {
                    return;
                }
                if let Some(row) = state.rows.iter().find(|r| r.strip.is_none()) {
                    break row.text.clone();
                }
                state = shared.1.wait(state).unwrap();
            };
            drop(state);
            let strip = rasterize(&text, &shared);
            let mut state = shared.0.lock().unwrap();
            if let Some(row) = state
                .rows
                .iter_mut()
                .find(|r| r.strip.is_none() && r.text == text)
            {
                // Without the helper the pixel font does what it can.
                row.strip = Some(strip.unwrap_or_else(|| small::strip(&text)));
            }
        });
        Self {
            state,
            worker: Some(worker),
        }
    }
    #[cfg(test)]
    pub fn wait(&self) {
        while self
            .state
            .0
            .lock()
            .unwrap()
            .rows
            .iter()
            .any(|r| r.strip.is_none())
        {
            thread::sleep(Duration::from_millis(5));
        }
    }
    /// Show these texts, one to a row. The same ones again change nothing.
    pub fn request(&self, texts: &[&str], look: Look) {
        let mut state = self.state.0.lock().unwrap();
        if state.look == look
            && state
                .rows
                .iter()
                .map(|r| r.text.as_str())
                .eq(texts.iter().copied())
        {
            return;
        }
        let row = |text: &&str| Row {
            text: text.to_string(),
            strip: (!look.wants_helper(text)).then(|| small::strip(text)),
        };
        state.rows = texts.iter().map(row).collect();
        state.look = look;
        state.since = Instant::now();
        self.state.1.notify_one();
    }
    pub fn age(&self) -> Duration {
        self.state.0.lock().unwrap().since.elapsed()
    }
    /// The requested rows, ten pixels apart from the top. A row still being set is blank.
    pub fn paint(&self, bm: &mut Bitmap, age: Duration) {
        let state = self.state.0.lock().unwrap();
        for (i, row) in state.rows.iter().enumerate() {
            if let Some(strip) = &row.strip {
                strip.draw(bm, i * 10, state.look.long, age);
            }
        }
    }
}
impl Drop for Rows {
    fn drop(&mut self) {
        self.state.0.lock().unwrap().stop = true;
        self.state.1.notify_one();
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
    }
}
fn rasterize(text: &str, state: &Arc<(Mutex<State>, Condvar)>) -> Option<Strip> {
    if text.chars().count() > 256 {
        return None;
    }
    let executable = std::env::current_exe().ok()?;
    let directory = executable.parent()?;
    // Cargo keeps a test binary some levels below the programs it built.
    #[cfg(test)]
    let directory = directory
        .ancestors()
        .find(|d| d.join("g13map-editor").is_file())
        .unwrap_or(directory);
    let helper = directory.join("g13map-editor");
    let helper = if helper.is_file() {
        helper
    } else {
        std::path::PathBuf::from("/usr/bin/g13map-editor")
    };
    let mut child = Command::new(helper)
        .arg("--lcd-row")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    if child.stdin.take()?.write_all(text.as_bytes()).is_err() {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return None;
                }
                break;
            }
            Ok(None) => {}
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
        let stale = {
            let s = state.0.lock().unwrap();
            s.stop || !s.pending(text)
        };
        if stale || Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        thread::sleep(Duration::from_millis(10));
    }
    let mut bytes = Vec::new();
    child
        .stdout
        .take()?
        .take(6283)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() < 10 || &bytes[..4] != b"MPR2" {
        return None;
    }
    let width = u32::from_le_bytes(bytes[4..8].try_into().ok()?) as usize;
    let height = u16::from_le_bytes(bytes[8..10].try_into().ok()?) as usize;
    let size = 10 + (width * height).div_ceil(8);
    if width == 0 || width > 2560 || height == 0 || height > 10 || bytes.len() < size {
        return None;
    }
    let column = |b: &[u8]| usize::from(u16::from_le_bytes([b[0], b[1]])).min(width);
    let glyphs = bytes[size..].as_chunks::<4>().0.iter();
    Some(Strip {
        width,
        height,
        pixels: bytes[10..size].to_vec(),
        glyphs: glyphs.map(|b| (column(b), column(&b[2..]))).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first eight rows of the panel with `strip` drawn as it stands at `ms`.
    fn shown(strip: &Strip, long: Long, ms: u64) -> String {
        let mut bm = Bitmap::blank();
        strip.draw(&mut bm, 0, long, Duration::from_millis(ms));
        let row = |y| (0..W).map(move |x| (x, y));
        (0..8)
            .flat_map(row)
            .map(|(x, y)| if bm.get(x, y) { '#' } else { '.' })
            .collect()
    }

    #[test]
    fn the_pixel_font_is_proportional_and_knows_what_it_lacks() {
        // i and l are three columns wide, H five; one between letters, four between words:
        // 3+1+3 = 7, and 5+4+3 = 12.
        assert_eq!(small::strip("il").width, 7);
        let strip = small::strip("H i");
        assert_eq!((strip.width, strip.height), (12, 8));
        assert_eq!(strip.glyphs, [(0, 5), (6, 6), (9, 12)]);
        // H: full uprights in rows 1 to 7, the bar in row 4.
        let lit = |x, y| strip.get(x, y);
        assert!(!lit(0, 0) && lit(0, 1) && lit(0, 7) && lit(4, 1) && lit(2, 4) && !lit(2, 3));
        // Accents, and the punctuation tags are full of; a table shifted by one would give
        // these the neighbours' shapes. e acute: the accent leans right over a plain e.
        let accent = small::strip("\u{e9}");
        assert!(accent.get(3, 0) && accent.get(2, 1) && !accent.get(1, 0));
        // The closing quote leans the other way than the opening one beside it.
        let quote = small::strip("\u{2019}");
        assert!(quote.width == 3 && quote.get(2, 1) && quote.get(0, 3) && !quote.get(0, 1));
        assert!(small::covers(
            "Bj\u{f6}rk \u{2019}\u{201c}\u{201d}\u{2013}\u{2014}\u{2026}\u{20ac}\u{178}"
        ));
        for text in ["\u{65e5}", "\u{159}", "\u{7f}", "\u{81}", "\0"] {
            assert!(!small::covers(text), "{text:?}");
            assert_eq!(
                small::strip(text).pixels,
                small::strip("?").pixels,
                "{text:?}"
            );
        }
    }

    #[test]
    fn pages_hold_whole_words_and_lose_none() {
        // H is 5 columns, so four are 23 and a word with its gap 27. Six words end at
        // column 5*27+23 = 158 and a seventh would not fit.
        let strip = small::strip(&["HHHH"; 9].join(" "));
        assert_eq!(strip.pages(), [(0, 158), (162, 239)]);
        // A word crossing the edge moves whole to the next page: five words end at
        // 5*23+4*4 = 131, the next starts at 135 and is 41 wide.
        let crossing = small::strip(&format!("{} HHHHHHH", ["HHHH"; 5].join(" ")));
        assert_eq!(crossing.pages(), [(0, 131), (135, 176)]);
        // Filling the panel to its last column still fits: 135 + 25 = 160.
        let full = small::strip(&format!("{} HHHll", ["HHHH"; 5].join(" ")));
        assert_eq!(full.pages(), [(0, 160)]);
        // One word wider than the panel (30 letters, 179 columns) is cut before the letter
        // that crosses the edge, the 27th at column 156.
        let word = small::strip(&"H".repeat(30));
        assert_eq!(word.pages(), [(0, 155), (156, 179)]);
        // 40 l are 159 columns and one page; 39 and an H are 155 + 1 + 5 = 161, one too many.
        assert_eq!(small::strip(&"l".repeat(40)).pages(), [(0, 159)]);
        let over = small::strip(&format!("{}H", "l".repeat(39)));
        assert_eq!(over.pages(), [(0, 155), (156, 161)]);
    }

    #[test]
    fn a_page_shows_its_own_words_and_nothing_of_the_next() {
        // Nine words, then the page turns at 4 s to the last three, drawn from the left.
        let strip = small::strip(&["HHHH"; 9].join(" "));
        let words = |n| shown(&small::strip(&vec!["HHHH"; n].join(" ")), Long::Pages, 0);
        let at = |ms| shown(&strip, Long::Pages, ms);
        assert!(at(0) == words(6) && at(3999) == words(6));
        assert!(at(4000) == words(3) && at(7999) == words(3) && at(8000) == words(6));
        // Six words fit and never turn.
        let short = small::strip(&["HHHH"; 6].join(" "));
        assert!(shown(&short, Long::Pages, 5000) == words(6));
    }

    #[test]
    fn a_glide_holds_both_ends_and_a_scroll_never_stops() {
        // 239 columns, 79 past the panel: 2 s still, 79 steps of 50 ms, 2 s still.
        let strip = small::strip(&["HHHH"; 9].join(" "));
        let at = |ms| shown(&strip, Long::Glide, ms);
        assert!(at(0) == at(2049) && at(2049) != at(2050) && at(2050) != at(2100));
        assert!(at(5949) != at(5950) && at(5950) == at(7949) && at(7950) == at(0));
        // Scrolling repeats after the text and half a panel: 239 + 80 steps.
        let at = |ms| shown(&strip, Long::Scroll, ms);
        assert!(at(0) != at(50) && at(319 * 50) == at(0) && at(318 * 50) != at(0));
        // Text that fits stands still in both.
        let short = small::strip("HHHH");
        assert!(shown(&short, Long::Scroll, 0) == shown(&short, Long::Scroll, 5000));
        assert!(shown(&short, Long::Glide, 0) == shown(&short, Long::Glide, 5000));
    }

    #[test]
    fn the_config_file_is_read_line_by_line_and_the_last_word_wins() {
        let look = |long, one_row| Look { long, one_row };
        assert_eq!(Look::parse(""), look(Long::Pages, false));
        assert_eq!(
            Look::parse("title scroll\nrows one\n"),
            look(Long::Scroll, true)
        );
        assert_eq!(
            Look::parse(" title  glide \ntitle nonsense"),
            look(Long::Glide, false)
        );
        assert_eq!(
            Look::parse("rows one\nrows two\n# title scroll"),
            look(Long::Pages, false)
        );
    }

    #[test]
    fn the_font_helper_sets_what_the_pixel_font_cannot_and_the_original_look() {
        let original = Look::parse("rows one\ntitle scroll");
        for (look, text, helper) in [
            (Look::default(), "Bj\u{f6}rk", false),
            (Look::default(), "\u{65e5}\u{672c}", true),
            (Look::parse("title scroll"), "Abc", false),
            (Look::parse("rows one"), "Abc", false),
            (original, "Abc", true),
            (original, "", false),
        ] {
            assert_eq!(look.wants_helper(text), helper, "{look:?} {text:?}");
        }
    }
}
