// SPDX-License-Identifier: GPL-2.0-or-later
// Syllable combinations adapted from Phạm Kim Long's X-UniKey 1.0.4,
// ukengine.cpp (VSeqList, VCPairList, getTonePosition). Rust port 2026-12-17.
// Internally, upper-case ASCII codes stand for *shapes*, not letter case.
// A B E O Q U D = â ă ê ô ơ ư đ. Actual case survives every transformation.
use crate::{
    codec,
    method::{Action, Method},
};
pub const CAPACITY: usize = 256;
const RAW: usize = 64;
const MAX: usize = 12;
// Bounded context, including room for a separator, look-ahead and terminator.
pub(crate) const CARET_BUFFER: usize = 16;
const HISTORY: usize = 512;
const VOWELS: &[u8] = b"aABeEioOQuUy";
const TONES: [&str; 12] = [
    "aáàảãạ",
    "âấầẩẫậ",
    "ăắằẳẵặ",
    "eéèẻẽẹ",
    "êếềểễệ",
    "iíìỉĩị",
    "oóòỏõọ",
    "ôốồổỗộ",
    "ơớờởỡợ",
    "uúùủũụ",
    "ưứừửữự",
    "yýỳỷỹỵ",
];

#[derive(Clone, Copy, Default)]
struct Word {
    letters: [u8; MAX],
    caps: u16,
    len: usize,
    // Count unconverted characters beyond the composing prefix.
    extra: usize,
    tone: u8,
    marked: usize,
}
#[derive(Clone, Copy)]
struct Nucleus {
    start: usize,
    end: usize,
}

impl Word {
    // Some keyboard layouts deliver a completed vowel as a single event.
    // Keep its shape so the following tone can still target it (nôij → nội).
    fn push_shaped(&mut self, code: u32) -> bool {
        let Some(ch) = char::from_u32(code) else {
            return false;
        };
        let shape = if matches!(ch, 'đ' | 'Đ') {
            b'D'
        } else {
            let lower = ch.to_lowercase().next().unwrap();
            let Some((shape, tone)) = VOWELS.iter().zip(TONES).find_map(|(&shape, forms)| {
                forms.chars().position(|c| c == lower).map(|t| (shape, t))
            }) else {
                return false;
            };
            if tone != 0 {
                if self.tone != 0 {
                    return false;
                }
                self.marked = self.len;
                self.tone = tone as u8;
            }
            shape
        };
        self.push(if ch.is_uppercase() { b'A' } else { b'a' });
        self.letters[self.len - 1] = shape;
        true
    }

    fn tone_at(&self, i: usize) -> u8 {
        if self.marked == i {
            self.tone
        } else {
            0
        }
    }

    fn glyph(&self, i: usize) -> u16 {
        let base = self.letters[i];
        let ch = if base == b'D' {
            'đ'
        } else if let Some(v) = VOWELS.iter().position(|&b| b == base) {
            let tone = self.tone_at(i);
            TONES[v].chars().nth(tone as usize).unwrap_or(base as char)
        } else {
            base as char
        };
        if self.caps & (1 << i) != 0 {
            ch.to_uppercase().next().unwrap_or(ch) as u16
        } else {
            ch as u16
        }
    }
    fn push(&mut self, c: u8) {
        self.letters[self.len] = c.to_ascii_lowercase();
        self.caps &= !(1 << self.len);
        if c.is_ascii_uppercase() {
            self.caps |= 1 << self.len;
        }
        self.len += 1;
    }
    fn parse(&self, relaxed: bool) -> Option<Nucleus> {
        let word = &self.letters[..self.len];
        let mut start = word.iter().position(|b| VOWELS.contains(b))?;
        // In "gia" and "qua" the i/u belongs to the onset. In "gì" it does not.
        if (word.starts_with(b"gi") || word.starts_with(b"qu"))
            && word.get(2).is_some_and(|v| VOWELS.contains(v))
        {
            start = 2;
        }
        let end = start
            + word[start..]
                .iter()
                .take_while(|b| VOWELS.contains(b))
                .count();
        if relaxed {
            let end = word.iter().rposition(|c| VOWELS.contains(c))? + 1;
            let start = word[..end]
                .iter()
                .rposition(|c| !VOWELS.contains(c))
                .map_or(start, |i| start.max(i + 1));
            return Some(Nucleus { start, end });
        }
        let onset = &word[..start];
        let nucleus = &word[start..end];
        let tail = &word[end..];
        if !matches!(
            onset,
            b"" | b"b"
                | b"c"
                | b"ch"
                | b"d"
                | b"D"
                | b"dz"
                | b"g"
                | b"gh"
                | b"gi"
                | b"h"
                | b"k"
                | b"kh"
                | b"l"
                | b"m"
                | b"n"
                | b"ng"
                | b"ngh"
                | b"nh"
                | b"p"
                | b"ph"
                | b"q"
                | b"qu"
                | b"r"
                | b"s"
                | b"t"
                | b"th"
                | b"tr"
                | b"v"
                | b"x"
                | b"z" // Colloquial onset in zô. After a vowel z remains Telex tone removal.
        ) {
            return None;
        }
        // "k" takes any rime: besides the i, e, ê and y of standard spelling it
        // starts place and family names (Bắc Kạn, Kôn, Kốc).
        // "DBk" and "lBk" are Đắk and Lắk, the only rimes here ending in k.
        if !valid(nucleus, tail)
            && !matches!(
                word,
                b"quyn" | b"quynh" | b"quych" | b"quyu" | b"gieng" | b"giEng" | b"DBk" | b"lBk"
            )
        {
            return None;
        }
        Some(Nucleus { start, end })
    }
    fn place(&mut self, n: Nucleus, modern: bool) {
        let v = &self.letters[n.start..n.end];
        self.marked = n.start
            + match v {
                b"UQ" | b"UQi" | b"UQu" => 1,
                b"oa" | b"oe" | b"uy" if modern => 1,
                _ => v
                    .iter()
                    .position(|c| b"ABEOQU".contains(c))
                    .unwrap_or_else(|| {
                        usize::from(v.len() == 3 || (v.len() == 2 && n.end < self.len))
                    }),
            };
    }
}

// Empty tails also admit incomplete sequences, e.g. ie before the second e.
fn valid(v: &[u8], tail: &[u8]) -> bool {
    match v {
        b"a" | b"e" | b"oa" | b"uy" => matches!(
            tail,
            b"" | b"c" | b"ch" | b"m" | b"n" | b"ng" | b"nh" | b"p" | b"t"
        ),
        b"E" | b"i" => matches!(tail, b"" | b"c" | b"ch" | b"m" | b"n" | b"nh" | b"p" | b"t"),
        b"A" | b"B" | b"o" | b"O" | b"u" | b"U" | b"ie" | b"iE" | b"oB" | b"uo" | b"uO" | b"Uo"
        | b"uQ" | b"UQ" => matches!(tail, b"" | b"c" | b"m" | b"n" | b"ng" | b"p" | b"t"),
        b"Q" => matches!(tail, b"" | b"m" | b"n" | b"p" | b"t"),
        b"y" => matches!(tail, b"" | b"t"),
        b"oe" | b"uye" | b"uyE" => matches!(tail, b"" | b"n" | b"t"),
        // Loanwords with a long o: boóc, soóc, toòng.
        b"oo" => matches!(tail, b"" | b"c" | b"ng"),
        b"ua" | b"uA" => matches!(tail, b"" | b"n" | b"ng" | b"t"),
        b"ue" | b"uE" => matches!(tail, b"" | b"c" | b"ch" | b"n" | b"nh"),
        b"ye" | b"yE" => matches!(tail, b"" | b"m" | b"n" | b"ng" | b"p" | b"t"),
        b"ai" | b"ao" | b"au" | b"ay" | b"Au" | b"Ay" | b"eo" | b"eu" | b"Eu" | b"ia" | b"iu"
        | b"oi" | b"Oi" | b"Qi" | b"ui" | b"uu" | b"Ua" | b"Ui" | b"Uu" | b"ieu" | b"iEu"
        | b"oai" | b"oao" | b"oay" | b"oeo" | b"uay" | b"uAy" | b"uoi" | b"uou" | b"uOi" | b"uQi"
        | b"uQu" | b"uya" | b"uyu" | b"Uoi" | b"Uou" | b"UQi" | b"UQu" | b"yeu" | b"yEu" => {
            tail.is_empty()
        }
        _ => false,
    }
}

// X-UniKey 1.0.4, UkEngine::prepareBuffer and synchKeyStrokeBuffer.
// Completed symbols are stored as single precomposed UTF-16 units; zero
// marks a separator. The open word stays in Word until its separator.
struct History {
    symbols: [u16; HISTORY],
    len: usize,
    keys: [u8; HISTORY],
    key_len: usize,
    // Counts compactions, which invalidate any position taken earlier.
    shifted: u32,
}
impl Default for History {
    fn default() -> Self {
        Self {
            symbols: [0; HISTORY],
            len: 0,
            keys: [0; HISTORY],
            key_len: 0,
            shifted: 0,
        }
    }
}
impl History {
    // Reserve ten positions. If there is no break in the latter half,
    // discard the entire long token instead of restoring a partial word.
    fn prepare(&mut self, active: usize) -> bool {
        let total = self.len + active;
        if total + 9 < HISTORY {
            return true;
        }
        let middle = (total - 1) / 2;
        let cut = (middle..self.len)
            .find(|&i| self.symbols[i] == 0)
            .map(|i| i + 1);
        let remove = cut.unwrap_or(self.len);
        if remove > 0 {
            self.shifted = self.shifted.wrapping_add(1);
        }
        self.symbols.copy_within(remove..self.len, 0);
        self.symbols[self.len - remove..self.len].fill(0);
        self.len -= remove;
        cut.is_some()
    }
    fn record(&mut self, key: u8) {
        if self.key_len == HISTORY {
            let drop = (HISTORY - 1) / 2;
            self.keys.copy_within(drop.., 0);
            self.key_len -= drop;
            self.keys[self.key_len..].fill(0);
        }
        self.keys[self.key_len] = key;
        self.key_len += 1;
    }
    fn undo_key(&mut self, at_break: bool) {
        if self.key_len == 0 {
            return;
        }
        let old = self.key_len;
        self.key_len -= 1;
        if at_break {
            while self.key_len > 0 && self.keys[self.key_len - 1] != 0 {
                self.key_len -= 1;
            }
        }
        self.keys[self.key_len..old].fill(0);
    }
    // Drop the last n finished words, or everything if their position is unknown.
    fn rewind(&mut self, n: usize, known: bool) {
        if n == 0 {
            return;
        }
        if !known {
            self.symbols.fill(0);
            self.len = 0;
            return;
        }
        for _ in 0..n {
            self.backspace();
        }
    }
    fn finish(&mut self, word: Word) {
        for i in 0..word.len {
            self.symbols[self.len + i] = word.glyph(i);
        }
        self.len += word.len;
        // Only the length of a non-composing suffix matters.
        self.symbols[self.len..self.len + word.extra].fill(1);
        self.len += word.extra;
        self.symbols[self.len] = 0;
        self.len += 1;
    }
    fn backspace(&mut self) -> Option<Word> {
        if self.len == 0 {
            return None;
        }
        let end = self.len - 1;
        let start = self.symbols[..end]
            .iter()
            .rposition(|&s| s == 0)
            .map_or(0, |i| i + 1);
        let mut word = Word::default();
        for &symbol in &self.symbols[start..end] {
            if word.len == MAX {
                word.extra += 1;
            } else if symbol < 128 {
                word.push(symbol as u8);
            } else {
                let ok = word.push_shaped(symbol.into());
                debug_assert!(ok);
            }
        }
        self.symbols[start..self.len].fill(0);
        self.len = start;
        (word.len > 0).then_some(word)
    }
}

// Only a punctuation key that actually ended a word can arm capitalization.
// This matters for VIQR, where a period can be a tone key.
#[derive(Default, Copy, Clone, PartialEq)]
enum Sentence {
    #[default]
    Text,
    Period,
    AfterSpace,
}
impl Sentence {
    fn next(self, separator: u32, raw: Option<&[u8]>) -> Self {
        match separator {
            46 => {
                if raw.is_some_and(|s| {
                    [
                        "mr", "mrs", "ms", "dr", "prof", "ts", "ths", "pgs", "tp", "vd", "vs", "st",
                    ]
                    .iter()
                    .any(|a| s.eq_ignore_ascii_case(a.as_bytes()))
                }) {
                    Self::Text
                } else {
                    Self::Period
                }
            }
            32 if self != Self::Text => Self::AfterSpace,
            34 | 39 | 40 | 41 | 91 | 93 => self, // quotation marks and parentheses
            _ => Self::Text,
        }
    }
}
pub const MACRO_ENTER: u32 = 0x110003;
pub const MACRO_SHIFT: u32 = 0x110004;

#[derive(Default)]
pub struct Engine {
    word: Word,
    history: History,
    reopened: bool,
    in_address: bool,
    // Exact shortcut key and tone position before its vowel was inserted.
    shortcut: Option<(u8, usize)>,
    method: Method,
    encoding: usize,
    auto_restore: bool,
    writing: crate::writing::Writing,
    capitalize: bool,
    sentence: Sentence,
    capitalized: bool,
    relaxed: bool,
    one_word: bool,
    bypass: bool,
    english: bool,
    exact: bool,
    punctuation: bool,
    macro_command: Option<u32>,
    changed: bool,
    phrases: bool,
    prefix: Vec<(String, usize)>,
    modern: bool,
    literal: bool,
    strict: bool,
    expand: bool,
    macros: std::collections::BTreeMap<String, Vec<u16>>,
    typed: usize,
    visible: usize,
    // A partially erased token cannot expand. Track only how much is left.
    erase_to_start: Option<usize>,
    // Kept separately so a suffix typed after expanding can be deleted first.
    expansion_width: usize,
    // Words that digits cut out of the current token, and the history
    // compaction count when the first of them was saved.
    splits: usize,
    split_epoch: u32,
}
pub struct Edit {
    pub erase: usize,
    pub units: [u16; CAPACITY],
    pub count: usize,
}
impl Engine {
    // A correction is a one-shot operation on a verified, already rendered
    // syllable. Never replay it as Telex or add the document to typing history.
    pub(crate) fn caret_tone(&self, code: u32) -> Option<u8> {
        if self.english || self.encoding != 0 || code >= 128 || self.bypass {
            return None;
        }
        match self.method.get(code as u8) {
            Action::Tone(t) => Some(t),
            _ => None,
        }
    }

    // Capture only our own current syllable before a tone or shape change.
    // This is local to one event, never text copied from another application.
    #[cfg(windows)]
    pub(crate) fn replacement_source(&self, code: u32) -> Option<([u16; CARET_BUFFER], usize)> {
        if self.english || self.encoding != 0 || self.bypass || code >= 128
            || !matches!(
                self.method.get(code as u8),
                Action::Tone(_) | Action::Shape(_) | Action::Cross | Action::TelexW
            )
        {
            return None;
        }
        let word = &self.word;
        if word.len == 0 || word.extra != 0 {
            return None;
        }
        let mut units = [0; CARET_BUFFER];
        for (i, unit) in units[..word.len].iter_mut().enumerate() {
            *unit = word.glyph(i);
        }
        Some((units, word.len))
    }

    pub(crate) fn reaccent(&self, code: u32, left: &[u16], right: u16) -> Option<Edit> {
        fn boundary(u: u16) -> bool {
            char::from_u32(u.into())
                .is_some_and(|c| c.is_whitespace() || ".,;!?()[]{}“”«»".contains(c))
        }
        let tone = self.caret_tone(code)?;
        if left.len() > CARET_BUFFER - 2 || (right != 0 && !boundary(right)) {
            return None;
        }
        let start = left.iter().rposition(|&u| boundary(u)).map_or(0, |i| i + 1);
        let syllable = &left[start..];
        if syllable.is_empty() || syllable.len() > MAX {
            return None;
        }
        let mut w = Word::default();
        for &u in syllable {
            if u < 128 && (u as u8).is_ascii_alphabetic() {
                w.push(u as u8);
            } else if !w.push_shaped(u.into()) {
                return None;
            }
            if w.glyph(w.len - 1) != u {
                return None;
            }
        }
        let n = w.parse(false)?;
        if w.tone == tone
            || (matches!(tone, 2..=4)
                && matches!(&w.letters[n.end..w.len], b"c" | b"ch" | b"k" | b"p" | b"t"))
        {
            return None;
        }
        w.tone = tone;
        w.place(n, self.modern);
        let first = (0..w.len).find(|&i| w.glyph(i) != syllable[i])?;
        let count = w.len - first;
        let mut edit = Edit {
            erase: count,
            units: [0; CAPACITY],
            count,
        };
        for i in first..w.len {
            edit.units[i - first] = w.glyph(i);
        }
        Some(edit)
    }

    // Run the sample field independently of the system keyboard hook.
    pub fn preview(&self, text: &str) -> Vec<u16> {
        let mut sample = Self::new(false, self.modern, false);
        sample.method = self.method.clone();
        sample.encoding = self.encoding;
        sample.auto_restore = self.auto_restore;
        sample.capitalize = self.capitalize;
        sample.writing.enabled = self.writing.enabled;
        if self.writing.enabled {
            sample.writing.rules.clone_from(&self.writing.rules);
        }
        sample.relaxed = self.relaxed;
        sample.english = self.english;
        sample.exact = self.exact;
        sample.punctuation = self.punctuation;
        sample.macro_command = self.macro_command;
        sample.phrases = self.phrases;
        sample.strict = self.strict;
        sample.expand = self.expand;
        if self.expand {
            sample.macros.clone_from(&self.macros);
        }
        let mut result = Vec::new();
        for c in text.chars() {
            if let Some(edit) = sample.key(c as u32, false, false) {
                for _ in 0..edit.erase {
                    if self.encoding == codec::COMBINING
                        && !code_point_erase()
                        && result.last().is_some_and(|c| (0x300..=0x36f).contains(c))
                    {
                        result.pop();
                    }
                    result.pop();
                }
                result.extend_from_slice(&edit.units[..edit.count]);
            } else {
                result.extend_from_slice(c.encode_utf16(&mut [0; 2]));
            }
        }
        result
    }

    pub fn new(vni: bool, modern: bool, literal: bool) -> Self {
        Self {
            method: Method::builtin(vni as usize),
            modern,
            literal,
            ..Self::default()
        }
    }
    pub fn reset(&mut self) {
        self.writing.reset();
        self.history = History::default();
        self.expansion_width = 0;
        self.in_address = false;
        self.bypass = false;
        self.sentence = Sentence::Text;
        self.prefix.clear();
        self.clear_word();
    }
    fn clear_word(&mut self) {
        self.word = Word::default();
        self.reopened = false;
        self.shortcut = None;
        self.typed = 0;
        self.visible = 0;
        self.erase_to_start = None;
        self.splits = 0;
        self.changed = false;
        self.one_word = false;
        self.capitalized = false;
    }
    /// A word is open, so what comes next may still change it.
    #[cfg(windows)]
    pub(crate) fn composing(&self) -> bool {
        self.typed != 0 || self.visible != 0
    }
    pub fn options(&mut self, free: bool, expand: bool) {
        self.reset();
        self.strict = !free;
        self.expand = expand;
        self.macros.clear();
        self.phrases = false;
    }
    pub fn configure(&mut self, id: usize, encoding: usize, flags: u32, map: &str) -> bool {
        let method = match id {
            0..=4 => Method::builtin(id),
            5 => {
                let Some(m) = Method::parse(map) else {
                    return false;
                };
                m
            }
            _ => return false,
        };
        if encoding >= codec::COUNT {
            return false;
        }
        self.reset();
        self.method = method;
        self.encoding = encoding;
        self.auto_restore = flags & 1 != 0;
        self.relaxed = flags & 2 != 0;
        self.english = flags & 4 != 0;
        self.exact = flags & 8 != 0;
        self.punctuation = flags & 16 != 0;
        self.macro_command = match (flags >> 7) & 3 {
            1 => Some(MACRO_ENTER),
            2 => Some(MACRO_SHIFT),
            _ => None, // Space, including older configurations
        };
        self.capitalize = flags & 32 != 0;
        self.writing.configure(flags & 64 != 0);
        true
    }
    pub fn disable_rule(&mut self, key: &str) -> bool {
        self.writing.disable(key)
    }
    pub fn add_rule(&mut self, key: &str, value: &str) -> bool {
        if !crate::writing::valid(key, value) {
            return false;
        }
        self.writing
            .rules
            .insert(key.to_lowercase(), value.to_owned());
        true
    }
    pub fn set_expansion(&mut self, enabled: bool) {
        if self.expand != enabled {
            self.reset();
            self.expand = enabled;
        }
    }
    pub fn suppress_expansion(&mut self) {
        self.writing.block();
        self.sentence = Sentence::Text;
        self.typed = RAW + 1;
        self.erase_to_start = None;
        self.expansion_width = 0;
        self.prefix.clear();
    }
    pub fn english(&mut self, value: bool) {
        if self.english != value {
            self.reset();
            self.english = value
        }
    }
    // Whether an expansion still fits once written in the current encoding.
    pub fn macro_fits(&self, value: &str) -> bool {
        macro_units(value, self.encoding) < CAPACITY
    }
    pub fn add(&mut self, key: &str, value: &str) -> bool {
        if !valid_macro(key, value) || !self.macro_fits(value) {
            return false;
        }
        let value = value.encode_utf16().collect();
        self.phrases |= key.contains(' ');
        self.macros.insert(key.to_owned(), value);
        true
    }
    fn raw(&self) -> Option<&[u8]> {
        if self.typed == 0 || self.typed > RAW || self.in_address {
            return None;
        }
        let end = self.history.key_len;
        Some(&self.history.keys[end.checked_sub(self.typed)?..end])
    }
    fn expansion(&self) -> Option<(usize, &[u16])> {
        if !self.expand || self.macros.is_empty() {
            return None;
        }
        let raw = self.raw()?;
        let matches = |a: &[u8], b: &[u8]| a == b || !self.exact && a.eq_ignore_ascii_case(b);
        self.macros
            .iter()
            .filter_map(|(key, value)| {
                let mut parts = key.rsplit(' ');
                if !matches(parts.next()?.as_bytes(), raw) {
                    return None;
                }
                let mut erase = self.visible;
                let mut past = self.prefix.iter().rev();
                for part in parts {
                    let (word, width) = past.next()?;
                    if !matches(part.as_bytes(), word.as_bytes()) {
                        return None;
                    }
                    erase += width + 1;
                }
                Some((erase, value.as_slice(), key.len()))
            })
            .max_by_key(|x| x.2)
            .map(|(erase, value, _)| (erase, value))
    }
    fn restore(&self) -> Option<Edit> {
        if !self.changed || self.english || self.visible == 0 {
            return None;
        }
        let raw = self.raw()?;
        let mut edit = Edit {
            erase: self.visible,
            count: raw.len(),
            units: [0; CAPACITY],
        };
        for (dst, &b) in edit.units.iter_mut().zip(raw) {
            *dst = b as u16
        }
        Some(edit)
    }
    fn auto(&self) -> bool {
        self.auto_restore
            && !self.one_word
            && self.changed
            && self.raw().is_some()
            && (self.word.extra > 0 || self.word.parse(false).is_none())
    }
    fn macro_edit(&self) -> Option<Edit> {
        let (erase, value) = self.expansion()?;
        if erase > CAPACITY {
            return None;
        }
        let mut edit = Edit::text(&String::from_utf16_lossy(value), self.encoding)?;
        edit.erase = erase;
        Some(edit)
    }
    fn finish_expansion(&mut self, edit: &Edit) {
        self.reset();
        // The replacement is opaque to composition. Remember only its erase
        // width, including the separator if one was emitted.
        self.expansion_width = edit.width(self.encoding);
    }
    fn separator(&mut self, code: u32) -> Option<Edit> {
        let next = if self.capitalize && !self.in_address {
            self.sentence.next(code, self.raw())
        } else {
            Sentence::Text
        };
        let expand = if code == 32 {
            self.macro_command.is_none()
        } else {
            self.punctuation
        };
        let mut out = if expand { self.macro_edit() } else { None };
        if out.is_none() && !self.in_address && matches!(code, 32 | 33 | 44 | 59 | 63) {
            if let Some((original, fixed)) = self.writing.correction(code) {
                let encoding = if self.english { 0 } else { self.encoding };
                if let (Some(mut undo), Some(mut change)) = (
                    Edit::text(&original, encoding),
                    Edit::text(&fixed, encoding),
                ) {
                    change.erase = undo.width(encoding);
                    undo.erase = change.width(encoding) + 1;
                    change.units[change.count] = code as u16;
                    change.count += 1;
                    self.reset();
                    self.writing.undo = Some(undo);
                    self.sentence = next;
                    return Some(change);
                }
            }
        }
        let restored = out.is_none() && self.auto();
        if restored {
            self.writing.reset();
            out = self.restore();
            if self.capitalized {
                if let Some(edit) = &mut out {
                    edit.units[0] = (edit.units[0] as u8).to_ascii_uppercase() as u16;
                }
            }
        }
        if let Some(edit) = &mut out {
            edit.units[edit.count] = code as u16;
            edit.count += 1;
            if restored {
                // The restored text replaces the words that digits cut out of it.
                // Forget those, or Backspace could reopen text that is gone.
                let known = self.history.shifted == self.split_epoch;
                self.history.rewind(self.splits, known);
                // Preserve earlier words after an automatic English correction.
                self.word = Word::default();
                for &u in &edit.units[..edit.count - 1] {
                    if self.word.len < MAX {
                        self.word.push(u as u8)
                    } else {
                        self.word.extra += 1
                    }
                }
                self.prefix.clear();
                self.prepare();
                self.end_word();
            } else {
                self.finish_expansion(edit);
            }
        } else {
            self.writing.finish(code);
            if code == 32 && self.phrases && self.expand && self.raw().is_some() {
                let word = String::from_utf8_lossy(self.raw().unwrap()).into_owned();
                self.prefix.push((word, self.visible));
                // Keep only a suffix that can still become a configured phrase.
                while !self.prefix.is_empty()
                    && !self.macros.keys().any(|k| {
                        let mut parts = k.split(' ');
                        self.prefix.iter().all(|(word, _)| {
                            parts.next().is_some_and(|part| {
                                part == word || !self.exact && part.eq_ignore_ascii_case(word)
                            })
                        }) && parts.next().is_some()
                    })
                {
                    self.prefix.remove(0);
                }
            } else {
                self.prefix.clear()
            }
            self.end_word();
        }
        self.sentence = next;
        out
    }
    // Never restore abbreviation keys, and never track previous address-bar words.
    fn boundary(&mut self) {
        if !self.in_address {
            self.history.finish(self.word);
        }
        self.word = Word::default();
        self.shortcut = None;
    }
    fn prepare(&mut self) {
        if !self.in_address && !self.history.prepare(self.word.len + self.word.extra) {
            self.clear_word();
        }
    }
    fn end_word(&mut self) {
        self.expansion_width = 0;
        if !self.in_address {
            // Only keep key boundaries for past words, never old abbreviation text.
            let end = self.history.key_len;
            for key in self.history.keys[..end].iter_mut().rev() {
                if *key == 0 {
                    break;
                }
                *key = 1;
            }
            self.history.record(0);
        }
        self.boundary();
        self.clear_word();
    }

    pub fn plain_space(&mut self) -> bool {
        if self.bypass {
            self.reset();
            return true;
        }
        self.writing.undo = None;
        if (self.macro_command.is_none() && self.expansion().is_some())
            || self.auto()
            || self.writing.correction(32).is_some()
        {
            return false;
        }
        self.prepare();
        self.bypass = false;
        self.separator(32);
        true
    }
    // F8..F10 are represented by commands outside the Unicode scalar range.
    pub fn key(&mut self, code: u32, address: bool, secure: bool) -> Option<Edit> {
        if secure || (address && self.literal) {
            self.reset();
            return None;
        }
        if address != self.in_address {
            self.reset();
            self.in_address = address
        }
        if matches!(code, MACRO_ENTER | MACRO_SHIFT) {
            let edit = if self.macro_command == Some(code) && !self.bypass && !address {
                self.macro_edit()
            } else {
                None
            };
            // An unmatched Shift is transparent, even to the undo history.
            if let Some(change) = &edit {
                self.finish_expansion(change);
            } else if code == MACRO_ENTER {
                self.reset();
            }
            return edit;
        }
        if let Some(edit) = self.writing.undo.take() {
            if code == 8 {
                self.reset();
                self.suppress_expansion();
                return Some(edit);
            }
        }
        if code >= 0x110000 {
            if address || self.english {
                return None;
            }
            match code {
                0x110000 => {
                    // Only a restore that happened ends the word; when there was
                    // nothing to restore the writer is still in the same word.
                    let edit = self.restore();
                    if edit.is_some() {
                        self.reset();
                    }
                    return edit;
                }
                0x110001 => self.bypass = true,
                0x110002 => self.one_word = true,
                _ => self.reset(),
            }
            return None;
        }
        if std::mem::take(&mut self.bypass) || code < 32 && code != 8 || code == 127 {
            self.reset();
            return None;
        }
        if code == 8 {
            return self.backspace(address);
        }
        self.prepare();
        if code > 127 {
            let cap = std::mem::take(&mut self.sentence) == Sentence::AfterSpace;
            let original = code;
            let code = if cap {
                char::from_u32(code)
                    .filter(|_| Word::default().push_shaped(code))
                    .and_then(|ch| ch.to_uppercase().next())
                    .map_or(code, |ch| ch as u32)
            } else {
                code
            };
            self.shortcut = None;
            self.typed = RAW + 1;
            self.erase_to_start = None;
            if !address {
                self.writing.track(code, None);
                self.history.record(1);
            }
            if self.english {
                return (code != original).then(|| Edit::letter(code as u16));
            }
            if self.word.len == MAX && Word::default().push_shaped(code) {
                self.word.extra = self.word.extra.saturating_add(1)
            } else if self.word.len == MAX || !self.word.push_shaped(code) {
                self.reset();
                return None;
            }
            if self.encoding > 0 || original != code {
                let mut edit = Edit::letter(code as u16);
                edit.encode(self.encoding);
                return Some(edit);
            }
            return None;
        }
        let c = code as u8;
        let action = if self.english {
            Action::Plain
        } else {
            self.method.get(c)
        };
        if code == 32 || c.is_ascii_punctuation() && action == Action::Plain {
            return self.separator(code);
        }
        if action == Action::Escape {
            self.reset();
            self.bypass = true;
            return Some(Edit {
                erase: 0,
                count: 0,
                units: [0; CAPACITY],
            });
        }
        let reopened = std::mem::take(&mut self.reopened);
        let old = self.word;
        let mut edit = if self.english {
            None
        } else {
            self.compose(code, reopened, address, action)
        };
        if c.is_ascii_punctuation() && !matches!(action, Action::Direct(..)) && edit.is_none() {
            self.word = old;
            return self.separator(code);
        }
        let composed = edit.is_some();
        if std::mem::take(&mut self.sentence) == Sentence::AfterSpace && old.len == 0 {
            // Change the internal letter too so dd, aa and later tone edits retain case.
            if !self.english
                && self.word.len == 1
                && (c.is_ascii_lowercase() || matches!(action, Action::Direct(..)))
            {
                self.word.caps |= 1;
                self.capitalized = true;
                edit = Some(Edit::letter(self.word.glyph(0)));
            } else if self.english && c.is_ascii_lowercase() {
                self.capitalized = true;
                edit = Some(Edit::letter(c.to_ascii_uppercase() as u16));
            }
        }
        if !address {
            self.writing.track(code, edit.as_ref());
        }
        self.encode_edit(old, &mut edit);
        if c.is_ascii_punctuation()
            && matches!(action, Action::Direct(..))
            && self.shortcut.is_none()
        {
            self.prefix.clear();
            return edit;
        }
        if !address {
            if self.typed < RAW {
                self.typed += 1;
                self.history.record(c);
            } else {
                self.typed = RAW + 1;
                self.history.record(1);
            }
            let (removed, added) = edit.as_ref().map_or((0, 1), |delta| {
                self.changed |= composed;
                (delta.erase, delta.width(self.encoding))
            });
            self.visible = self.visible.saturating_sub(removed) + added;
            // After a partial deletion even newly typed letters belong to the
            // same untrusted token until it has been completely erased.
            if self.typed > RAW {
                self.erase_to_start = self
                    .erase_to_start
                    .and_then(|n| n.checked_sub(removed))
                    .map(|n| n + added);
            }
        }
        edit
    }

    fn encode_edit(&self, old: Word, edit: &mut Option<Edit>) {
        if self.encoding != 0 {
            if let Some(delta) = edit {
                delta.erase = old.width(delta.erase, self.encoding);
                delta.encode(self.encoding);
            }
        }
    }

    fn backspace(&mut self, address: bool) -> Option<Edit> {
        let remaining = if !self.expand || address || self.macros.is_empty() {
            None
        } else if self.typed == 0 && self.expansion_width > 0 {
            Some(std::mem::take(&mut self.expansion_width))
        } else if self.raw().is_some() {
            Some(self.visible)
        } else {
            self.erase_to_start
        };
        self.writing.block();
        self.sentence = Sentence::Text;
        self.prefix.clear();
        let old = self.word;
        self.history.undo_key(old.len == 1 && old.extra == 0);
        let mut edit = None;
        if old.len == 0 {
            self.clear_word();
            if let Some(word) = self.history.backspace() {
                self.word = word;
                self.reopened = true;
            }
        } else if !self.english {
            let reopened = std::mem::take(&mut self.reopened);
            edit = self.compose(8, reopened, address, Action::Plain);
            self.encode_edit(old, &mut edit);
            if edit.is_none() && old.extra == 0 && self.encoding != 0 {
                let width = old.width(1, self.encoding);
                if width > 1 {
                    edit = Some(Edit {
                        erase: width,
                        count: 0,
                        units: [0; CAPACITY],
                    });
                }
            }
        }
        self.typed = RAW + 1;
        // A surviving tone may move on deletion. Account for the replacement
        // as well as the characters it erases, in the target's own units.
        self.erase_to_start = remaining.and_then(|n| match &edit {
            Some(delta) => n
                .checked_sub(delta.erase)
                .map(|left| left + delta.width(self.encoding)),
            None => n.checked_sub(1),
        });
        if self.erase_to_start == Some(0) && self.word.len == 0 && self.word.extra == 0 {
            // Preserve previous words for a further Backspace across a space.
            self.clear_word();
        }
        edit
    }

    fn telex_shortcut(
        &mut self,
        c: u8,
        address: bool,
        action: Action,
        relaxed: bool,
    ) -> Option<Edit> {
        let previous = self.shortcut.take();
        let (shape, upper) = match action {
            Action::Direct(shape, upper) => (shape, upper),
            Action::TelexW if !address => (b'U', c.is_ascii_uppercase()),
            _ => return None,
        };
        let is_w = action == Action::TelexW;
        let w = &mut self.word;
        let repeated = previous.filter(|&(key, _)| key == c);
        let old = *w;
        if let Some((_, marked)) = repeated {
            // Undo any tone movement as well, e.g. ]s[[ → ứ[.
            w.marked = marked;
            w.len -= 1;
            w.push(c);
        } else {
            // After a vowel, w remains the usual Telex modifier (aw, ow, uw).
            if is_w && w.letters[..w.len].iter().any(|v| VOWELS.contains(v)) {
                return None;
            }

            w.push(if upper { b'A' } else { b'a' });
            w.letters[w.len - 1] = shape;
            if let Some(n) = w.parse(relaxed) {
                w.place(n, self.modern);
            } else if is_w {
                *w = old;
                return None;
            }
            self.shortcut = Some((c, old.marked));
        }
        let mut first = w.len - 1;
        if old.tone != 0 && old.marked != w.marked {
            first = first.min(old.marked).min(w.marked);
        }
        let mut edit = Edit {
            erase: old.len - first,
            units: [0; CAPACITY],
            count: w.len - first,
        };
        for i in first..w.len {
            edit.units[i - first] = w.glyph(i);
        }
        if repeated.is_some() && !is_w && c.is_ascii_punctuation() {
            // The second bracket changes the first one into one literal separator.
            self.word.len -= 1;
            self.end_word();
        }
        Some(edit)
    }

    fn compose(
        &mut self,
        code: u32,
        reopened: bool,
        address: bool,
        action: Action,
    ) -> Option<Edit> {
        let relaxed = self.relaxed || self.one_word;
        if code == 8 && self.word.extra > 0 {
            self.word.extra -= 1;
            return None;
        }
        if action == Action::Plain && (code as u8).is_ascii_digit() {
            if !self.in_address {
                if self.splits == 0 {
                    self.split_epoch = self.history.shifted;
                }
                self.splits += 1;
            }
            self.boundary();
            return None;
        }
        if self.word.len == MAX
            && code != 8
            && !self.shortcut.is_some_and(|(key, _)| key == code as u8)
        {
            self.shortcut = None;
            self.word.extra = self.word.extra.saturating_add(1);
            return None;
        }
        if let Some(edit) = self.telex_shortcut(code as u8, address, action, relaxed) {
            return Some(edit);
        }
        let w = &mut self.word;
        if code == 8 {
            let old_mark = w.marked;
            w.len = w.len.saturating_sub(1);
            w.letters[w.len] = 0;
            w.caps &= !(1 << w.len);
            if w.marked >= w.len {
                w.tone = 0;
            }
            if w.len == 0 {
                *w = Word::default();
            } else if w.tone != 0 && !address {
                // Like X-UniKey's processBackspace, move a surviving tone
                // when deleting a final consonant changes its vowel position.
                if let Some(n) = w.parse(relaxed) {
                    w.place(n, self.modern);
                    if w.marked != old_mark {
                        let start = old_mark.min(w.marked);
                        let mut edit = Edit {
                            erase: w.len + 1 - start,
                            units: [0; CAPACITY],
                            count: w.len - start,
                        };
                        for i in start..w.len {
                            edit.units[i - start] = w.glyph(i);
                        }
                        return Some(edit);
                    }
                }
            }
            return None;
        }
        let old = *w;
        let c = code as u8;
        let tone = if let Action::Tone(t) = action {
            Some(t as usize)
        } else {
            None
        };
        let dd = action == Action::Cross;
        let shape = match action {
            Action::Shape(s) => s,
            Action::TelexW => b'w',
            _ => 0,
        };
        let mut consumed = false;
        if dd
            && (!self.strict || w.len == 1)
            && w.len > 0
            && matches!(w.letters[0], b'd' | b'D')
            && (w.len == 1 || w.parse(relaxed).is_some())
        {
            consumed = w.letters[0] == b'd';
            w.letters[0] = if consumed { b'D' } else { b'd' };
        } else if let Some(n) = w.parse(relaxed) {
            if self.strict && n.end < w.len && !(tone.is_some() && w.tone != 0) {
                w.push(c);
                return None;
            }
            if let Some(t) = tone {
                // Reapplying the same tone after deleting Space confirms it.
                // Ordinary doubled tone keys still undo the tone (ass → as).
                if reopened && t != 0 && w.tone == t as u8 {
                    return Some(Edit {
                        erase: 0,
                        units: [0; CAPACITY],
                        count: 0,
                    });
                }
                // Explicit tone corrections take precedence over spelling heuristics.
                // khachf must produce the same result as khafch.
                let closed = !relaxed
                    && w.tone == 0
                    && matches!(&w.letters[n.end..w.len], b"c" | b"k" | b"p" | b"t");
                if !(closed && (2..=4).contains(&t)) && (t > 0 || w.tone > 0) {
                    consumed = w.tone != t as u8;
                    w.tone = if consumed { t as u8 } else { 0 };
                    w.place(n, self.modern);
                }
            } else if shape != 0 {
                let result = reshape(w, n, shape);
                if result.is_some() && w.parse(relaxed).is_some() {
                    consumed = result == Some(true);
                    w.place(n, self.modern);
                } else {
                    *w = old;
                }
            }
        }
        if !consumed {
            w.push(c);
            if let Some(n) = w.parse(relaxed) {
                let vowels = &w.letters[n.start..n.end];
                if (n.end < w.len && matches!(vowels, b"Uo" | b"uQ"))
                    || matches!(vowels, b"uQi" | b"uQu")
                {
                    w.letters[n.start..n.start + 2].copy_from_slice(b"UQ");
                }
                if w.tone != 0 {
                    w.place(n, self.modern);
                }
            }
        }
        // An unaccented word has no marked letter, even though its default
        // index is 0. For "thi" + "f" only "i" changes, never the "th".
        let first = (0..old.len)
            .find(|&i| old.letters[i] != w.letters[i] || old.tone_at(i) != w.tone_at(i))?;
        let mut edit = Edit {
            erase: old.len - first,
            units: [0; CAPACITY],
            count: w.len - first,
        };
        for i in first..w.len {
            edit.units[i - first] = w.glyph(i);
        }
        Some(edit)
    }
}

// UTF-16 units that an expansion writes in this encoding. The engine appends
// the key that ended the word, so at most CAPACITY - 1 are usable.
pub fn macro_units(value: &str, encoding: usize) -> usize {
    if encoding == 0 || value.is_ascii() {
        return value.encode_utf16().count();
    }
    codec::encode(value, encoding).encode_utf16().count()
}

#[cfg(any(windows, test))]
pub fn valid_macro_for(key: &str, value: &str, encoding: usize) -> bool {
    valid_macro(key, value) && macro_units(value, encoding) < CAPACITY
}

pub fn valid_macro(key: &str, value: &str) -> bool {
    !key.is_empty()
        && key.len() <= RAW
        && key
            .split(' ')
            .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric()))
        && !value.trim().is_empty()
        && !value.chars().any(char::is_control)
        && value.encode_utf16().count() < CAPACITY
}

// Some(false) reverses a previous mark and emits the repeated key literally.
fn reshape(w: &mut Word, n: Nucleus, key: u8) -> Option<bool> {
    let v = &mut w.letters[n.start..n.end];
    if key == b'w' && matches!(&*v, b"ua" | b"Ua") {
        let adding = v[0] == b'u';
        v[0] = if adding { b'U' } else { b'u' };
        return Some(adding);
    }
    if v.len() >= 2 && matches!(&v[..2], b"uo" | b"uO" | b"Uo" | b"uQ" | b"UQ") {
        match key {
            b'w' | b'+' => {
                let adding = &v[..2] != b"UQ";
                let pair = if !adding {
                    b"uo"
                } else if v.len() == 2 && n.end == w.len && &v[..2] == b"uo" {
                    b"uQ"
                } else {
                    b"UQ"
                };
                v[..2].copy_from_slice(pair);
                return Some(adding);
            }
            b'o' | b'^' if &v[..2] != b"uO" => {
                v[..2].copy_from_slice(b"uO");
                return Some(true);
            }
            _ => {}
        }
    }
    for base in v.iter_mut().rev() {
        let (plain, target) = match (key, *base) {
            (b'a' | b'^', b'a' | b'A' | b'B') => (b'a', b'A'),
            (b'e' | b'^', b'e' | b'E') => (b'e', b'E'),
            (b'o' | b'^', b'o' | b'O' | b'Q') => (b'o', b'O'),
            (b'w' | b'(', b'a' | b'A' | b'B') => (b'a', b'B'),
            (b'w' | b'+' | b'q', b'o' | b'O' | b'Q') => (b'o', b'Q'),
            (b'w' | b'+' | b'u', b'u' | b'U') => (b'u', b'U'),
            _ => continue,
        };
        let adding = *base != target;
        *base = if adding { target } else { plain };
        return Some(adding);
    }
    None
}

// Backspace in Windows text boxes removes one code point, so a combining mark
// is erased on its own and each part of a letter takes a Backspace. Elsewhere
// a letter with its marks is erased as one.
thread_local! {
    static CODE_POINT_ERASE: std::cell::Cell<bool> = const { std::cell::Cell::new(cfg!(windows)) };
}
/// Chromium text boxes remove one code point per Backspace on every system,
/// while Cocoa ones remove a letter with its marks. The caller picks per target.
pub fn set_code_point_erase(on: bool) {
    CODE_POINT_ERASE.set(on);
}
fn code_point_erase() -> bool {
    CODE_POINT_ERASE.get()
}

impl Word {
    fn width(&self, n: usize, encoding: usize) -> usize {
        if encoding < codec::COMBINING || encoding == codec::COMBINING && !code_point_erase() {
            return n;
        }
        (self.len.saturating_sub(n)..self.len)
            .map(|i| {
                codec::encode(&String::from_utf16_lossy(&[self.glyph(i)]), encoding)
                    .chars()
                    .count()
            })
            .sum()
    }
}
impl Edit {
    fn text(value: &str, encoding: usize) -> Option<Self> {
        let text = codec::encode(value, encoding);
        let count = text.encode_utf16().count();
        if count == 0 || count >= CAPACITY {
            return None;
        }
        let mut edit = Self {
            erase: 0,
            count,
            units: [0; CAPACITY],
        };
        for (dst, u) in edit.units.iter_mut().zip(text.encode_utf16()) {
            *dst = u;
        }
        Some(edit)
    }
    fn letter(unit: u16) -> Self {
        let mut units = [0; CAPACITY];
        units[0] = unit;
        Self {
            erase: 0,
            count: 1,
            units,
        }
    }
    fn encode(&mut self, encoding: usize) {
        let text = codec::encode(
            &String::from_utf16_lossy(&self.units[..self.count]),
            encoding,
        );
        self.count = 0;
        for unit in text.encode_utf16() {
            self.units[self.count] = unit;
            self.count += 1
        }
    }
    fn width(&self, encoding: usize) -> usize {
        if encoding == codec::COMBINING && !code_point_erase() {
            self.units[..self.count]
                .iter()
                .filter(|&&c| !(0x300..=0x36f).contains(&c))
                .count()
        } else {
            self.count
        }
    }
}
#[cfg(test)]
mod history_tests {
    use super::*;
    #[test]
    fn bounded_and_compacted_at_a_word_break() {
        let mut e = Engine::default();
        for _ in 0..100_000 {
            e.key(97, false, false);
            e.plain_space();
            assert!(e.history.len <= HISTORY - 9 && e.history.key_len <= HISTORY);
        }
        e.reset();
        for _ in 0..251 {
            e.key(97, false, false);
            e.plain_space();
        }
        e.key(97, false, false);
        assert_eq!(e.history.len, 502);
        e.plain_space();
        assert_eq!(e.history.len, 252); // drop through separator at 251
        assert_eq!(e.history.key_len, 504);
        for _ in 0..5 {
            e.key(97, false, false);
            e.plain_space();
        }
        assert_eq!(e.history.key_len, 259);
        e.reset();
        assert!(e.history.symbols.iter().all(|&c| c == 0));
        assert!(e.history.keys.iter().all(|&c| c == 0));
        eprintln!(
            "Fixed history uses {} bytes",
            std::mem::size_of::<History>()
        );
    }
}
#[cfg(test)]
mod capacity_tests {
    use super::*;
    #[test]
    fn macros_are_checked_in_the_encoding_they_are_written_in() {
        // Table: encoding, how many ắ still fit, and the first count that does not.
        for (encoding, fits, over) in [(0, 255, 256), (1, 127, 128), (3, 127, 128), (4, 85, 86)] {
            let ok = "ắ".repeat(fits);
            let long = "ắ".repeat(over);
            assert!(valid_macro_for("tp", &ok, encoding), "{encoding}");
            assert!(!valid_macro_for("tp", &long, encoding), "{encoding}");
            let mut e = Engine::default();
            e.options(true, true);
            assert!(e.configure(0, encoding, 0, ""));
            assert!(e.macro_fits(&ok) && !e.macro_fits(&long), "{encoding}");
            // What passes the check really expands, with the key that ended the word.
            assert!(e.add("tp", &ok));
            e.key('t' as u32, false, false);
            e.key('p' as u32, false, false);
            assert!(!e.plain_space(), "{encoding} should expand");
        }
        // Emoji take two units each.
        assert!(valid_macro_for("tp", &"🌏".repeat(127), 0));
        assert!(!valid_macro_for("tp", &"🌏".repeat(128), 0));
        assert_eq!(macro_units("ắ", 4), 3);
    }
}
