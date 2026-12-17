// SPDX-License-Identifier: GPL-2.0-or-later
use crate::engine::Edit;
use std::{collections::HashMap, sync::LazyLock};

const LIMIT: usize = 32;
pub const DATA: &str = include_str!("corrections.tsv");
static COMMON: LazyLock<HashMap<&str, &str>> =
    LazyLock::new(|| DATA.lines().filter_map(|s| s.split_once('\t')).collect());

pub fn valid(key: &str, value: &str) -> bool {
    key.split(' ').count() <= 2
        && key.split(' ').all(|word| {
            !word.is_empty()
                && word.chars().count() <= LIMIT
                && word
                    .chars()
                    .all(|c| c.is_alphabetic() && c.len_utf16() == 1)
        })
        && !value.trim().is_empty()
        && value.trim() == value
        && value.encode_utf16().count() <= 64
        && value
            .chars()
            .all(|c| c.is_alphabetic() && c.len_utf16() == 1 || matches!(c, ' ' | '\'' | '-'))
        && key != value
}

#[derive(Default)]
pub struct Writing {
    pub enabled: bool,
    pub rules: HashMap<String, String>,
    // Track rendered letters, not the sequence of Telex / VNI keys.
    current: Vec<u16>,
    previous: String,
    blocked: bool,
    period: Option<(String, String)>,
    pub undo: Option<Edit>,
}

impl Writing {
    pub fn disable(&mut self, key: &str) -> bool {
        let lower = key.to_lowercase();
        if !COMMON.contains_key(lower.as_str()) {
            return false;
        }
        // An empty local override masks the built-in entry, never the typed text.
        self.rules.insert(lower, String::new());
        true
    }
    pub fn configure(&mut self, enabled: bool) {
        self.enabled = enabled;
        if enabled {
            LazyLock::force(&COMMON);
        }
    }
    pub fn reset(&mut self) {
        self.current.clear();
        self.previous.clear();
        self.blocked = false;
        self.undo = None;
        self.period = None;
    }
    pub fn block(&mut self) {
        self.reset();
        self.blocked = true;
    }
    pub fn track(&mut self, code: u32, edit: Option<&Edit>) {
        self.period = None;
        if !self.enabled || self.blocked {
            return;
        }
        if let Some(edit) = edit {
            let Some(len) = self.current.len().checked_sub(edit.erase) else {
                return self.block();
            };
            self.current.truncate(len);
            self.current.extend_from_slice(&edit.units[..edit.count]);
        } else if code <= u16::MAX as u32 {
            self.current.push(code as u16);
        } else {
            return self.block();
        }
        if self.current.len() > LIMIT
            || self
                .current
                .last()
                .is_some_and(|&u| !char::from_u32(u.into()).is_some_and(char::is_alphabetic))
        {
            self.block();
        }
    }
    pub fn finish(&mut self, code: u32) {
        if !self.enabled {
            return;
        }
        // Delay a sentence-final replacement until Space confirms it is not a domain.
        self.period = if code == 46 && !self.blocked {
            self.lookup()
                .map(|(a, b)| (format!("{a}."), format!("{b}.")))
        } else {
            None
        };
        self.previous.clear();
        if code == 32 {
            if !self.blocked {
                self.previous = String::from_utf16_lossy(&self.current);
            }
            self.blocked = false;
        } else if !matches!(code, 34 | 39 | 40 | 41 | 44 | 33 | 63 | 59) {
            // No matches on the tails of email addresses, paths or identifiers.
            self.blocked = true;
        }
        self.current.clear();
    }
    pub fn correction(&self, code: u32) -> Option<(String, String)> {
        if code == 32 && self.period.is_some() {
            return self.period.clone();
        }
        self.lookup()
    }
    fn lookup(&self) -> Option<(String, String)> {
        if !self.enabled || self.blocked || self.current.is_empty() {
            return None;
        }
        let word = String::from_utf16(&self.current).ok()?;
        let phrase = (!self.previous.is_empty()).then(|| format!("{} {word}", self.previous));
        let keys = [phrase.as_deref(), Some(&word)];
        // A personal rule always wins, even over a built-in phrase.
        for personal in [true, false] {
            if personal && self.rules.is_empty() {
                continue;
            }
            for original in keys.into_iter().flatten() {
                let lower = original.to_lowercase();
                let Some(value) = (if personal {
                    self.rules.get(&lower).map(String::as_str)
                } else {
                    COMMON.get(lower.as_str()).copied()
                }) else {
                    continue;
                };
                if value.is_empty() {
                    return None;
                }
                let fixed = if original == lower {
                    value.to_owned()
                } else if original == original.to_uppercase() {
                    if !personal {
                        continue;
                    } // leave acronyms alone
                    value.to_uppercase()
                } else if original == initial_upper(&lower) {
                    initial_upper(value)
                } else {
                    continue;
                };
                if original == fixed {
                    return None;
                }
                // Leave the first word in place when only the second changed.
                if let Some((first, _)) = original.split_once(' ') {
                    if let Some(suffix) =
                        fixed.strip_prefix(first).and_then(|s| s.strip_prefix(' '))
                    {
                        return Some((word.clone(), suffix.to_owned()));
                    }
                }
                return Some((original.to_owned(), fixed));
            }
        }
        None
    }
}
fn initial_upper(word: &str) -> String {
    let mut chars = word.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    first.to_uppercase().chain(chars).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_unique_dictionary() {
        assert_eq!(COMMON.len(), DATA.lines().count());
        for (&k, &v) in COMMON.iter() {
            assert!(valid(k, v) && k == k.to_lowercase(), "{k} -> {v}");
            assert!(!COMMON.contains_key(v), "{k} -> {v}");
        }
    }
}
