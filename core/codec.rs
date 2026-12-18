// SPDX-License-Identifier: GPL-2.0-or-later
// vietnamese.tsv adapted from X-UniKey 1.0.4 src/vnconv/data.cpp,
// Phạm Kim Long. NFC, shaped vowel + tone, TCVN3, VNI-WIN, VIQR.
use std::{collections::HashMap, sync::LazyLock};

pub const COUNT: usize = 5;
pub const COMBINING: usize = 1;
const TCVN: usize = 2;
const VNI: usize = 3;
const VIQR: usize = 4;
type Table = HashMap<&'static str, &'static str>;
static TABLES: LazyLock<[(Table, Table); COUNT]> = LazyLock::new(|| {
    let mut tables: [(Table, Table); COUNT] = Default::default();
    for line in include_str!("vietnamese.tsv").lines() {
        let mut fields = line.split('\t');
        let ch = fields.next().unwrap();
        for ((encode, decode), value) in tables[1..].iter_mut().zip(fields) {
            encode.insert(ch, value);
            // In TCVN3 many upper/lowercase pairs share a byte. Prefer lower case.
            decode.insert(value, ch);
        }
    }
    tables
});

pub fn encode(s: &str, encoding: usize) -> String {
    if encoding == 0 {
        return s.into();
    }
    let mut result = String::new();
    let map = &TABLES[encoding].0;
    for c in s.chars() {
        let mut buf = [0; 4];
        let key = c.encode_utf8(&mut buf);
        result.push_str(map.get(key).copied().unwrap_or(key));
    }
    result
}

// Every multi-character code has a prefix that is itself a code or
// a plain letter. Detect joins when appending the next output character.
// Track only the last unescaped unit, regardless of the input size.
pub fn text(s: &str, encoding: usize) -> Option<String> {
    if encoding == 0 || encoding == COMBINING {
        return Some(encode(s, encoding));
    }
    let (encode, decode) = TABLES.get(encoding)?;
    let viqr = encoding == VIQR;
    let mut result = String::with_capacity(s.len());
    let mut previous = 0;
    for (i, c) in s.char_indices() {
        let key = &s[i..i + c.len_utf8()];
        let code = if c.is_ascii() {
            key
        } else if let Some(&code) = encode.get(key) {
            code
        } else if viqr {
            key
        } else {
            return None;
        };
        let start = result.len();
        if viqr && c == '\\' {
            result.push_str(r"\\");
            previous = result.len();
            continue;
        }
        result.push_str(code);
        // VNI suffixes are non-ASCII. TCVN has no multi-character codes.
        let first = code.as_bytes()[0];
        let may_join = if viqr {
            b"dD^(+'`?~.".contains(&first)
        } else {
            encoding == VNI && !first.is_ascii()
        };
        if may_join && previous < start {
            let end = start + code.chars().next()?.len_utf8();
            if decode.contains_key(&result[previous..end]) {
                if !viqr {
                    return None;
                }
                if code == key {
                    result.insert(start, '\\');
                    previous = result.len();
                } else {
                    // dđ must escape the first d, keeping the code dd intact.
                    result.insert(previous, '\\');
                    previous = start + 1;
                }
                continue;
            }
        }
        previous = start;
    }
    Some(result)
}

pub fn convert(mut s: &str, from: usize, to: usize) -> Option<String> {
    if from == 0 {
        return text(s, to);
    }
    let mut unicode = String::new();
    let map = &TABLES[from].1;
    while !s.is_empty() {
        if from == VIQR && s.starts_with('\\') && s.len() > 1 {
            let ch = s[1..].chars().next().unwrap();
            unicode.push(ch);
            s = &s[1 + ch.len_utf8()..];
            continue;
        }
        // At most two UTF-8 BMP letters or three VIQR ASCII bytes.
        if let Some((n, ch)) = (1..=6)
            .rev()
            .find_map(|n| map.get(s.get(..n)?).map(|ch| (n, ch)))
        {
            unicode.push_str(ch);
            s = &s[n..];
        } else {
            let ch = s.chars().next().unwrap();
            unicode.push(ch);
            s = &s[ch.len_utf8()..];
        }
    }
    text(&unicode, to)
}

// File input/output uses native bytes for the two legacy font encodings.
// Clipboard strings represent those bytes as Latin-1 code points.
pub fn file(data: &[u8], from: usize, to: usize) -> Option<Vec<u8>> {
    let legacy = |id| matches!(id, TCVN | VNI);
    let raw;
    let s = if legacy(from) {
        raw = data.iter().copied().map(char::from).collect::<String>();
        &raw
    } else {
        std::str::from_utf8(data)
            .ok()?
            .trim_start_matches('\u{feff}')
    };
    let output = convert(s, from, to)?;
    if legacy(to) {
        output
            .chars()
            .map(|c| u8::try_from(c as u32).ok())
            .collect()
    } else {
        Some(output.into_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        for line in include_str!("vietnamese.tsv").lines() {
            let ch = line.split('\t').next().unwrap();
            for id in 1..COUNT {
                let decoded = convert(&encode(ch, id), id, 0).unwrap();
                if id == TCVN {
                    assert_eq!(decoded.to_lowercase(), ch.to_lowercase())
                } else {
                    assert_eq!(decoded, ch, "{id}")
                }
            }
        }
        for (id, expected) in [
            (1, "Tiê\u{301}ng Viê\u{323}t"),
            (2, "TiÕng ViÖt"),
            (3, "Tieáng Vieät"),
            (4, "Tie^'ng Vie^.t"),
        ] {
            let s = "Tiếng Việt";
            assert_eq!(encode(s, id), expected);
            let bytes = file(s.as_bytes(), 0, id).unwrap();
            assert_eq!(file(&bytes, id, 0).unwrap(), s.as_bytes());
        }
        assert!(file("🧡".as_bytes(), 0, TCVN).is_none());
    }
}
