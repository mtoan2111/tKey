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

// Longest code the decoder reads at the start of s, in bytes. Plain a, d, e...
// are in the table too but are not codes.
fn longest(s: &str, decode: &Table) -> Option<usize> {
    (1..=6).rev().find(|&n| {
        s.get(..n)
            .is_some_and(|key| decode.get(key).is_some_and(|&ch| ch != key))
    })
}

enum Piece<'a> {
    // What the table writes for one letter.
    Code(&'static str),
    // A character the table does not know, written as it is.
    Literal(&'a str),
    // A literal that VIQR writes after a backslash.
    Escaped(&'a str),
}
impl Piece<'_> {
    fn text(&self) -> &str {
        match self {
            Piece::Code(s) | Piece::Literal(s) => s,
            Piece::Escaped(_) => "\\",
        }
    }
}

// Convert Unicode text so that reading it back gives the same text, or None
// if the target encoding cannot hold it. Unlike encode this looks at
// neighbours: "add" must not turn into "ađ" and "ai?" must not turn into "aỉ".
// VIQR escapes the character that would join a neighbour with a backslash.
// TCVN3 and VNI Windows have no escape, so they refuse the text instead.
pub fn text(s: &str, encoding: usize) -> Option<String> {
    if encoding == 0 || encoding == COMBINING {
        return Some(encode(s, encoding));
    }
    let (encode, decode) = &TABLES[encoding];
    let mut pieces: Vec<Piece> = s
        .char_indices()
        .map(|(i, c)| {
            let key = &s[i..i + c.len_utf8()];
            match encode.get(key) {
                // Plain a, d, e... are in the table but stay as they are.
                Some(&code) if code != key => Piece::Code(code),
                _ => Piece::Literal(key),
            }
        })
        .collect();
    let legacy = encoding != VIQR;
    let mut i = 0;
    while i < pieces.len() {
        if matches!(pieces[i], Piece::Escaped(_)) {
            i += 1;
            continue;
        }
        if let Piece::Literal(l) = pieces[i] {
            // The VIQR decoder reads a backslash as an escape, so a real one is escaped too.
            if legacy && !l.is_ascii() {
                return None;
            }
            if !legacy && l == "\\" {
                pieces[i] = Piece::Escaped(l);
                i += 1;
                continue;
            }
        }
        let mut tail = String::new();
        for piece in &pieces[i..] {
            if tail.len() >= 6 {
                break;
            }
            tail.push_str(piece.text());
        }
        let read = longest(&tail, decode);
        let expected = match pieces[i] {
            Piece::Code(code) => Some(code.len()),
            _ => None,
        };
        if read == expected {
            i += 1;
        } else if legacy {
            return None;
        } else if let Some(&Piece::Literal(l)) = pieces.get(i + 1) {
            pieces[i + 1] = Piece::Escaped(l);
        } else if let Piece::Literal(l) = pieces[i] {
            pieces[i] = Piece::Escaped(l);
        } else {
            return None;
        }
    }
    let mut result = String::with_capacity(s.len());
    for piece in &pieces {
        match piece {
            Piece::Escaped(l) => {
                result.push('\\');
                result.push_str(l);
            }
            piece => result.push_str(piece.text()),
        }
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
