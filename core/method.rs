// SPDX-License-Identifier: GPL-2.0-or-later
// User maps follow the key = action syntax in X-UniKey doc/keymap-syntax.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Action {
    #[default]
    Plain,
    Tone(u8),
    Shape(u8),
    Cross,
    Direct(u8, bool),
    TelexW,
    Escape,
}
use Action::*;
#[derive(Clone)]
pub struct Method {
    actions: [Action; 128],
}
impl Default for Method {
    fn default() -> Self {
        Self::builtin(0)
    }
}
impl Method {
    pub fn get(&self, c: u8) -> Action {
        self.actions[c.to_ascii_lowercase() as usize]
    }
    pub fn builtin(id: usize) -> Self {
        let mut m = Self {
            actions: [Plain; 128],
        };
        let tones = match id {
            1 => b"012345",
            3 | 4 => b"0'`?~.",
            _ => b"zsfrxj",
        };
        for (i, &key) in tones.iter().enumerate() {
            m.actions[key as usize] = Tone(i as u8)
        }
        let mut set = |c: u8, a| m.actions[c as usize] = a;
        set(if id == 1 { b'9' } else { b'd' }, Cross);
        match id {
            1 => {
                set(b'6', Shape(b'^'));
                set(b'7', Shape(b'+'));
                set(b'8', Shape(b'('));
            }
            3 | 4 => {
                set(b'^', Shape(b'^'));
                set(if id == 3 { b'+' } else { b'*' }, Shape(b'+'));
                set(b'(', Shape(b'('));
                set(b'\\', Escape);
            }
            _ => {
                for c in *b"aeo" {
                    set(c, Shape(c))
                }
                if id == 2 {
                    set(b'w', Shape(b'w'))
                } else {
                    set(b'w', TelexW);
                    for (c, shape, upper) in [
                        (b'[', b'Q', false),
                        (b']', b'U', false),
                        (b'{', b'Q', true),
                        (b'}', b'U', true),
                    ] {
                        set(c, Direct(shape, upper))
                    }
                }
            }
        }
        m
    }
    pub fn parse(text: &str) -> Option<Self> {
        let mut m = Self {
            actions: [Plain; 128],
        };
        let mut any = false;
        for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
            if line.is_empty() || line.starts_with(';') {
                continue;
            }
            let (key, action) = line.split_once('=')?;
            let [key] = *key.trim().as_bytes() else {
                return None;
            };
            if !key.is_ascii_graphic() {
                return None;
            }
            let slot = &mut m.actions[key.to_ascii_lowercase() as usize];
            if *slot != Plain {
                return None;
            }
            let name = action.trim();
            *slot = match name {
                "D-Mark" | "D-mark" => Cross,
                "Roof-All" => Shape(b'^'),
                "Roof-A" => Shape(b'a'),
                "Roof-O" => Shape(b'o'),
                "Roof-E" => Shape(b'e'),
                "Hook-UO" => Shape(b'+'),
                "Hook-U" => Shape(b'u'),
                "Hook-O" => Shape(b'q'),
                "Hook-Bowl" => Shape(b'w'),
                "Bowl" => Shape(b'('),
                "Telex-W" => TelexW,
                "Tone0" | "Tone1" | "Tone2" | "Tone3" | "Tone4" | "Tone5" => {
                    Tone(name.as_bytes()[4] - b'0')
                }
                _ => {
                    let code = match name.to_ascii_lowercase().as_str() {
                        "a^" => b'A',
                        "a(" => b'B',
                        "e^" => b'E',
                        "o^" => b'O',
                        "o+" => b'Q',
                        "u+" => b'U',
                        "dd" => b'D',
                        _ => return None,
                    };
                    Direct(code, name.as_bytes()[0].is_ascii_uppercase())
                }
            };
            any = true;
        }
        any.then_some(m)
    }
}
