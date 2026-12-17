// SPDX-License-Identifier: GPL-2.0-or-later
// Syllable combinations adapted from Phạm Kim Long's X-UniKey 1.0.4,
// ukengine.cpp (VSeqList, VCPairList, getTonePosition). Rust port 2026-12-17.
// Internally, upper-case ASCII codes stand for *shapes*, not letter case.
// A B E O Q U D = â ă ê ô ơ ư đ. Actual case survives every transformation.
const MAX: usize = 12;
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
    fn parse(&self) -> Option<Nucleus> {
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
        if onset == b"k" && !b"eiEy".contains(&nucleus[0]) {
            return None;
        }
        if !valid(nucleus, tail) && !matches!(word, b"quyn" | b"quynh" | b"gieng" | b"giEng") {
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
        b"ua" | b"uA" => matches!(tail, b"" | b"n" | b"ng" | b"t"),
        b"ue" | b"uE" => matches!(tail, b"" | b"c" | b"ch" | b"n" | b"nh"),
        b"ye" | b"yE" => matches!(tail, b"" | b"m" | b"n" | b"ng" | b"p" | b"t"),
        b"ai" | b"ao" | b"au" | b"ay" | b"Au" | b"Ay" | b"eo" | b"eu" | b"Eu" | b"ia" | b"iu"
        | b"oi" | b"Oi" | b"Qi" | b"ui" | b"uu" | b"Ua" | b"Ui" | b"Uu" | b"ieu" | b"iEu"
        | b"oai" | b"oay" | b"oeo" | b"uay" | b"uAy" | b"uoi" | b"uou" | b"uOi" | b"uQi"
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
}
impl Default for History {
    fn default() -> Self {
        Self {
            symbols: [0; HISTORY],
            len: 0,
            keys: [0; HISTORY],
            key_len: 0,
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

#[derive(Default)]
pub struct Engine {
    word: Word,
    history: History,
    reopened: bool,
    in_address: bool,
    // Exact shortcut key and tone position before its vowel was inserted.
    shortcut: Option<(u8, usize)>,
    vni: bool,
    modern: bool,
    literal: bool,
    strict: bool,
    expand: bool,
    macros: Vec<(String, Vec<u16>)>,
    typed: usize,
    visible: usize,
}
pub struct Edit {
    pub erase: usize,
    pub units: [u16; 64],
    pub count: usize,
}
impl Engine {
    // Run the sample field independently of the system keyboard hook.
    pub fn preview(&self, text: &str) -> Vec<u16> {
        let mut sample = Self::new(self.vni, self.modern, false);
        sample.strict = self.strict;
        sample.expand = self.expand;
        if self.expand {
            sample.macros.clone_from(&self.macros);
        }
        let mut result = Vec::new();
        for c in text.chars() {
            if let Some(edit) = sample.key(c as u32, false, false) {
                result.truncate(result.len().saturating_sub(edit.erase));
                result.extend_from_slice(&edit.units[..edit.count]);
            } else {
                result.extend_from_slice(c.encode_utf16(&mut [0; 2]));
            }
        }
        result
    }

    pub fn new(vni: bool, modern: bool, literal: bool) -> Self {
        Self {
            vni,
            modern,
            literal,
            ..Self::default()
        }
    }
    pub fn reset(&mut self) {
        self.history = History::default();
        self.in_address = false;
        self.clear_word();
    }
    fn clear_word(&mut self) {
        self.word = Word::default();
        self.reopened = false;
        self.shortcut = None;
        self.typed = 0;
        self.visible = 0;
    }
    pub fn options(&mut self, free: bool, expand: bool) {
        self.reset();
        self.strict = !free;
        self.expand = expand;
        self.macros.clear();
    }
    pub fn add(&mut self, key: &str, value: &str) -> bool {
        if key.is_empty()
            || key.len() > 16
            || !key.bytes().all(|b| b.is_ascii_alphanumeric())
            || value.trim().is_empty()
            || value.chars().any(char::is_control)
            || value.encode_utf16().count() > 60
        {
            return false;
        }
        let value = value.encode_utf16().collect();
        if let Some(item) = self
            .macros
            .iter_mut()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
        {
            item.1 = value;
        } else {
            self.macros.push((key.to_ascii_lowercase(), value));
        }
        true
    }
    fn expansion(&self) -> Option<&[u16]> {
        if !self.expand || self.typed == 0 || self.macros.is_empty() {
            return None;
        }
        if self.typed > 16 {
            return None;
        }
        let end = self.history.key_len;
        let raw = &self.history.keys[end.checked_sub(self.typed)?..end];
        self.macros
            .iter()
            .find(|(key, _)| key.as_bytes() == raw)
            .map(|(_, text)| text.as_slice())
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

    // A real Space is a word boundary even when another key follows in
    // the same event burst. Only an exact shortcut needs a target check.
    pub fn plain_space(&mut self) -> bool {
        if self.expansion().is_some() {
            return false;
        }
        self.prepare();
        self.end_word();
        true
    }

    pub fn key(&mut self, code: u32, address: bool, secure: bool) -> Option<Edit> {
        if secure || (address && self.literal) {
            self.reset();
            return None;
        }
        if address != self.in_address {
            self.reset();
            self.in_address = address;
        }
        if code != 8 {
            self.prepare();
        }
        if code == 8 && self.word.len == 0 {
            self.clear_word();
            if let Some(word) = self.history.backspace() {
                self.word = word;
                self.reopened = true;
            }
            self.history.undo_key(self.word.len == 0);
            self.typed = 17;
            return None;
        }
        let reopened = std::mem::take(&mut self.reopened);
        if code < 32 && code != 8 || code == 127 {
            self.reset();
            return None;
        }
        if code < 128
            && (code as u8).is_ascii_punctuation()
            && (self.vni || !matches!(code, 91 | 93 | 123 | 125))
        {
            self.end_word();
            return None;
        }
        if code != 32 && !address {
            if code == 8 {
                self.history
                    .undo_key(self.word.len == 1 && self.word.extra == 0);
            } else {
                let key = if self.expand
                    && !self.macros.is_empty()
                    && self.typed < 16
                    && code < 128
                    && (code as u8).is_ascii_alphanumeric()
                {
                    (code as u8).to_ascii_lowercase()
                } else {
                    1
                };
                self.history.record(key);
            }
        }
        if code > 127 {
            self.shortcut = None;
            if self.word.len == MAX && Word::default().push_shaped(code) {
                self.word.extra = self.word.extra.saturating_add(1);
                self.typed = 17;
            } else if self.word.len < MAX && self.word.push_shaped(code) {
                self.typed = 17; // The abbreviation alphabet is ASCII only.
            } else {
                self.reset();
            }
            return None;
        }
        if code == 32 {
            // Do not send user-defined expansions to a browser search provider.
            let expansion = if address { None } else { self.expansion() };
            let Some(value) = expansion else {
                self.end_word();
                return None;
            };
            let mut edit = Edit {
                erase: self.visible,
                units: [0; 64],
                count: value.len() + 1,
            };
            edit.units[..value.len()].copy_from_slice(value);
            edit.units[value.len()] = 32;
            self.reset();
            return Some(edit);
        }
        if address {
            self.typed = 0;
            self.visible = 0;
            return self.compose(code, reopened, address);
        }
        if !self.expand || self.macros.is_empty() {
            return self.compose(code, reopened, address);
        }
        if code < 128 && (code as u8).is_ascii_alphanumeric() {
            self.typed = (self.typed + 1).min(17);
            let edit = self.compose(code, reopened, address);
            if let Some(change) = &edit {
                self.visible = self.visible.saturating_sub(change.erase) + change.count;
            } else {
                self.visible = (self.visible + 1).min(64);
            }
            return edit;
        }
        // Editing an abbreviation cancels expansion until the next word.
        if code == 8 || matches!(code, 91 | 93 | 123 | 125) {
            self.typed = 17;
        } else {
            self.reset();
        }
        self.compose(code, reopened, address)
    }

    fn telex_shortcut(&mut self, c: u8, address: bool) -> Option<Edit> {
        let previous = self.shortcut.take();
        let shape = match c {
            b'[' | b'{' => b'Q',
            b']' | b'}' => b'U',
            b'w' | b'W' if !address => b'U',
            _ => return None,
        };
        let is_w = c.is_ascii_alphabetic();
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
            let upper = matches!(c, b'{' | b'}' | b'W');
            w.push(if upper { b'A' } else { b'a' });
            w.letters[w.len - 1] = shape;
            if let Some(n) = w.parse() {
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
            units: [0; 64],
            count: w.len - first,
        };
        for i in first..w.len {
            edit.units[i - first] = w.glyph(i);
        }
        if repeated.is_some() && !is_w {
            // The second bracket changes the first one into one literal separator.
            self.word.len -= 1;
            self.end_word();
        }
        Some(edit)
    }

    fn compose(&mut self, code: u32, reopened: bool, address: bool) -> Option<Edit> {
        if code == 8 && self.word.extra > 0 {
            self.word.extra -= 1;
            return None;
        }
        if !self.vni && (code as u8).is_ascii_digit() {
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
        if !self.vni {
            if let Some(edit) = self.telex_shortcut(code as u8, address) {
                return Some(edit);
            }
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
                if let Some(n) = w.parse() {
                    w.place(n, self.modern);
                    if w.marked != old_mark {
                        let start = old_mark.min(w.marked);
                        let mut edit = Edit {
                            erase: w.len + 1 - start,
                            units: [0; 64],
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
        if !(code as u8).is_ascii_alphabetic() && !(self.vni && (code as u8).is_ascii_digit()) {
            *w = Word::default();
            return None;
        }
        let old = *w;
        let c = code as u8;
        let key = c.to_ascii_lowercase();
        let tone = if self.vni {
            b"012345".iter().position(|&v| v == key)
        } else {
            b"zsfrxj".iter().position(|&v| v == key)
        };
        let dd = key == if self.vni { b'9' } else { b'd' };
        let shape = if self.vni {
            match key {
                b'6' => b'^',
                b'7' => b'+',
                b'8' => b'(',
                _ => 0,
            }
        } else if b"aeow".contains(&key) {
            key
        } else {
            0
        };
        let mut consumed = false;
        if dd
            && (!self.strict || w.len == 1)
            && w.len > 0
            && matches!(w.letters[0], b'd' | b'D')
            && (w.len == 1 || w.parse().is_some())
        {
            consumed = w.letters[0] == b'd';
            w.letters[0] = if consumed { b'D' } else { b'd' };
        } else if let Some(n) = w.parse() {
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
                        units: [0; 64],
                        count: 0,
                    });
                }
                // Explicit tone corrections take precedence over spelling heuristics.
                // khachf must produce the same result as khafch.
                let closed = w.tone == 0 && matches!(&w.letters[n.end..w.len], b"c" | b"p" | b"t");
                if !(closed && (2..=4).contains(&t)) && (t > 0 || w.tone > 0) {
                    consumed = w.tone != t as u8;
                    w.tone = if consumed { t as u8 } else { 0 };
                    w.place(n, self.modern);
                }
            } else if shape != 0 {
                let result = reshape(w, n, shape);
                if result.is_some() && w.parse().is_some() {
                    consumed = result == Some(true);
                    w.place(n, self.modern);
                } else {
                    *w = old;
                }
            }
        }
        if !consumed {
            w.push(c);
            if let Some(n) = w.parse() {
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
            units: [0; 64],
            count: w.len - first,
        };
        for i in first..w.len {
            edit.units[i - first] = w.glyph(i);
        }
        Some(edit)
    }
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
            (b'w' | b'+', b'o' | b'O' | b'Q') => (b'o', b'Q'),
            (b'w' | b'+', b'u' | b'U') => (b'u', b'U'),
            _ => continue,
        };
        let adding = *base != target;
        *base = if adding { target } else { plain };
        return Some(adding);
    }
    None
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
