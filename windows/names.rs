// SPDX-License-Identifier: GPL-2.0-or-later
// Executable names of recently seen windows. Finding one needs OpenProcess,
// which can stall when security software inspects the call. Keep the answer so
// the keyboard hook asks Windows once per window, not on every focus change.
const LIMIT: usize = 64;

pub struct NameCache(Vec<((usize, u32), String)>);

impl NameCache {
    pub const fn new() -> Self {
        Self(Vec::new())
    }
    // A window handle and a process id are both reused, but rarely together.
    pub fn get(&self, window: usize, pid: u32) -> Option<String> {
        self.0
            .iter()
            .find(|(key, _)| *key == (window, pid))
            .map(|(_, name)| name.clone())
    }
    pub fn put(&mut self, window: usize, pid: u32, name: &str) {
        if self.get(window, pid).is_some() {
            return;
        }
        if self.0.len() == LIMIT {
            self.0.remove(0);
        }
        self.0.push(((window, pid), name.to_owned()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_by_window_and_process() {
        let mut cache = NameCache::new();
        cache.put(10, 4, "code.exe");
        assert_eq!(cache.get(10, 4).as_deref(), Some("code.exe"));
        assert_eq!(cache.get(10, 5), None);
        assert_eq!(cache.get(11, 4), None);
    }

    #[test]
    fn keeps_the_first_answer_for_a_pair() {
        let mut cache = NameCache::new();
        cache.put(1, 1, "a.exe");
        cache.put(1, 1, "b.exe");
        assert_eq!(cache.get(1, 1).as_deref(), Some("a.exe"));
    }

    #[test]
    fn forgets_the_oldest_entry_when_full() {
        let mut cache = NameCache::new();
        for i in 0..LIMIT + 1 {
            cache.put(i, 1, "x.exe");
        }
        assert_eq!(cache.get(0, 1), None);
        assert!(cache.get(1, 1).is_some());
        assert!(cache.get(LIMIT, 1).is_some());
        assert_eq!(cache.0.len(), LIMIT);
    }
}
