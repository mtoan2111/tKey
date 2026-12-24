// SPDX-License-Identifier: GPL-2.0-or-later
//! Notices a keyboard or mouse hook that Windows removed without telling us.
//!
//! Windows drops a low-level hook silently when a callback runs past its
//! timeout, and some resume paths lose it too. The user then sees Vietnamese
//! stop working until the hook is installed again. Last-input time moves
//! whenever the user types or moves the mouse, so input that the hooks never
//! saw means they are gone.

/// Intervals in a row with input and no hook callback before the hooks are
/// renewed. One interval alone can be a callback that has not run yet, or
/// input to the secure desktop (UAC, lock screen), which hooks never see.
const STRIKES: u8 = 2;

#[derive(Default)]
pub struct Heartbeat {
    input: u32,
    events: u32,
    strikes: u8,
}

impl Heartbeat {
    /// Called on each watchdog tick with the system's last-input time and the
    /// number of hook callbacks so far. True when the hooks should be renewed.
    pub fn check(&mut self, input: u32, events: u32) -> bool {
        let typed = input != std::mem::replace(&mut self.input, input);
        let seen = events != std::mem::replace(&mut self.events, events);
        if typed && !seen {
            self.strikes += 1;
            if self.strikes >= STRIKES {
                self.strikes = 0;
                return true;
            }
        } else {
            self.strikes = 0;
        }
        false
    }
}

/// Raw keyboard messages in one sample needed before it says anything: a key
/// press and its release.
const MIN_RAW: u32 = 2;
/// Keep the old 30-second expiry even when checking keyboard health
/// more often than the combined mouse and keyboard heartbeat.
pub const KEYBOARD_MS: u32 = 1_000;
pub const SYSTEM_TICKS: u8 = (5_000 / KEYBOARD_MS) as u8;
const QUIET: u8 = (30_000 / KEYBOARD_MS) as u8;

/// Notices that the keyboard hook is gone while the mouse hook still works.
///
/// A callback seen during a sample cancels the suspicion.
#[derive(Default)]
pub struct Sampled {
    strikes: u8,
    quiet: u8,
}

impl Sampled {
    /// True when the keyboard hook should be renewed.
    pub fn check(&mut self, raw: u32, events: u32) -> bool {
        if raw < MIN_RAW {
            // Nobody typed during the sample, so it proves nothing. A strike
            // is kept for the next sample that does, but not for ever.
            self.quiet += 1;
            if self.quiet >= QUIET {
                self.quiet = 0;
                self.strikes = 0;
            }
            return false;
        }
        self.quiet = 0;
        if events == 0 {
            self.strikes += 1;
            if self.strikes >= STRIKES {
                self.strikes = 0;
                return true;
            }
        } else {
            self.strikes = 0;
        }
        false
    }
}

/// Count a press and release split across adjacent watchdog ticks once.
/// A single message on its own is never sufficient evidence.
#[derive(Default)]
pub struct KeyboardWatch {
    sample: Sampled,
    partial: bool,
}

impl KeyboardWatch {
    pub fn check(&mut self, raw: u32, events: u32) -> bool {
        if events != 0 {
            *self = Self::default();
            return false;
        }
        let count = raw.saturating_add(u32::from(self.partial));
        self.partial = raw == 1 && count < MIN_RAW;
        self.sample.check(count, 0)
    }
}

/// Notices keys that another program's hook took before ours saw them.
///
/// A remote-desktop viewer in full screen installs its own keyboard hook each
/// time it gets the keyboard. That hook is newer than ours, so Windows calls it
/// first, and it hands nothing on: the other computer gets the letters as
/// typed. Last-input time still moves for those keys. One interval is enough
/// here, because the caller looks again a moment later, after any callback
/// that was still on its way has run.
#[derive(Default)]
pub struct Unseen(Option<(u32, u32, usize, u32)>);

impl Unseen {
    /// Called on each watchdog tick with last-input time, the hook callbacks
    /// so far, the window in front and the number of times the focus has gone
    /// to another program. True when there was input in the interval, neither
    /// hook was called, and that window had the keyboard all along: a key
    /// taken in one window says nothing about the next one. The window alone
    /// does not show that, because the focus can leave it and come back
    /// between two ticks.
    pub fn check(&mut self, input: u32, events: u32, front: usize, moves: u32) -> bool {
        let now = (input, events, front, moves);
        self.0.replace(now).is_some_and(|before| {
            before.0 != input && before.1 == events && before.2 == front && before.3 == moves
        })
    }
}

/// Waits, in milliseconds, before the keyboard hook is put in front again
/// after a program that takes the keyboard gets the focus: one after the
/// other. More than one, because such a program may install its hook late.
pub const AHEAD_MS: [u32; 3] = [120, 280, 600];
const TAKERS: usize = 32;

/// Programs whose own hook was found in front of ours, by executable name,
/// oldest first. Nobody lists them: tKey learns each one the first time.
#[derive(Default)]
pub struct Takers(Vec<String>);

impl Takers {
    /// One name on each line, as `text` writes them.
    pub fn read(text: &str) -> Self {
        let mut takers = Self::default();
        for name in text.lines().map(str::trim).filter(|name| !name.is_empty()) {
            takers.learn(name);
        }
        takers
    }

    pub fn contains(&self, name: &str) -> bool {
        self.0.iter().any(|known| known == name)
    }

    /// False when the name was already known. The oldest name gives way when
    /// the list is full.
    pub fn learn(&mut self, name: &str) -> bool {
        if name.is_empty() || name.contains(['\n', '\r']) || self.contains(name) {
            return false;
        }
        if self.0.len() >= TAKERS {
            self.0.remove(0);
        }
        self.0.push(name.to_owned());
        true
    }

    pub fn text(&self) -> String {
        self.0.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sample_without_typing_is_never_suspect() {
        let mut sample = Sampled::default();
        assert!((0..20).all(|_| !sample.check(0, 0)));
        assert!((0..20).all(|_| !sample.check(1, 0)));
    }

    #[test]
    fn typing_the_hook_saw_is_left_alone() {
        let mut sample = Sampled::default();
        assert!((0..20).all(|_| !sample.check(12, 12)));
    }

    #[test]
    fn typing_the_hook_missed_twice_renews_it() {
        let mut sample = Sampled::default();
        assert!(!sample.check(8, 0));
        assert!(sample.check(8, 0));
        assert!(!sample.check(8, 0));
        assert!(sample.check(8, 0));
    }

    #[test]
    fn a_strike_survives_a_quiet_sample_but_not_a_seen_one() {
        let mut sample = Sampled::default();
        assert!(!sample.check(8, 0));
        assert!(!sample.check(0, 0));
        assert!(sample.check(8, 0));
        assert!(!sample.check(8, 0));
        assert!(!sample.check(8, 3));
        assert!(!sample.check(8, 0));
    }

    #[test]
    fn an_old_strike_is_forgotten_after_a_long_quiet_spell() {
        let mut sample = Sampled::default();
        assert!(!sample.check(8, 0));
        for _ in 0..QUIET {
            assert!(!sample.check(0, 0));
        }
        assert!(!sample.check(8, 0));
    }

    #[test]
    fn a_key_nobody_here_saw_is_noticed_in_one_interval() {
        let mut unseen = Unseen::default();
        // The first look has nothing to compare with.
        assert!(!unseen.check(100, 0, 7, 0));
        // Typing that the hooks saw, then a pause, then typing they did not.
        assert!(!unseen.check(1100, 14, 7, 0));
        assert!(!unseen.check(1100, 14, 7, 0));
        assert!(unseen.check(2100, 14, 7, 0));
        // Mouse movement in the same interval may be all the input there was.
        assert!(!unseen.check(3100, 40, 7, 0));
        assert!(unseen.check(4100, 40, 7, 0));
    }

    #[test]
    fn a_key_taken_in_one_window_is_not_held_against_the_next() {
        let mut unseen = Unseen::default();
        unseen.check(100, 0, 7, 0);
        assert!(!unseen.check(1100, 0, 8, 1));
        assert!(unseen.check(2100, 0, 8, 1));
    }

    #[test]
    fn a_key_taken_on_a_short_visit_elsewhere_is_not_held_against_this_window() {
        let mut unseen = Unseen::default();
        unseen.check(100, 0, 7, 3);
        // Window 7 is in front at both ticks. In between the focus went to
        // another program, which took a key, and came back.
        assert!(!unseen.check(1100, 0, 7, 5));
        assert!(unseen.check(2100, 0, 7, 5));
    }

    #[test]
    fn a_program_that_takes_the_keyboard_is_remembered_once() {
        let mut takers = Takers::default();
        assert!(takers.learn("mstsc.exe"));
        assert!(!takers.learn("mstsc.exe"));
        assert!(!takers.learn(""));
        assert!(takers.contains("mstsc.exe") && !takers.contains("notepad.exe"));
        let again = Takers::read(&format!("{}\n\n other.exe \nmstsc.exe", takers.text()));
        assert_eq!(again.text(), "mstsc.exe\nother.exe");
    }

    #[test]
    fn the_oldest_program_gives_way_when_the_list_is_full() {
        let mut takers = Takers::default();
        for index in 0..=TAKERS {
            assert!(takers.learn(&format!("{index}.exe")));
        }
        assert!(!takers.contains("0.exe"));
        assert!(takers.contains("1.exe") && takers.contains(&format!("{TAKERS}.exe")));
        assert_eq!(takers.text().lines().count(), TAKERS);
    }

    #[test]
    fn quiet_machine_is_never_suspect() {
        let mut beat = Heartbeat::default();
        beat.check(100, 0);
        assert!((0..10).all(|_| !beat.check(100, 0)));
    }

    #[test]
    fn working_hooks_are_left_alone() {
        let mut beat = Heartbeat::default();
        for i in 1..20 {
            assert!(!beat.check(i * 1000, i * 7));
        }
    }

    #[test]
    fn input_the_hooks_never_saw_renews_them_on_the_second_interval() {
        let mut beat = Heartbeat::default();
        beat.check(1000, 5);
        assert!(!beat.check(2000, 5));
        assert!(beat.check(3000, 5));
        // After a renewal the count starts again.
        assert!(!beat.check(4000, 5));
        assert!(beat.check(5000, 5));
    }

    #[test]
    fn a_single_unseen_interval_is_forgiven() {
        let mut beat = Heartbeat::default();
        beat.check(1000, 5);
        assert!(!beat.check(2000, 5));
        assert!(!beat.check(3000, 9));
        assert!(!beat.check(4000, 9));
        assert!(beat.check(5000, 9));
    }

    #[test]
    fn idle_after_a_miss_resets_the_count() {
        let mut beat = Heartbeat::default();
        beat.check(1000, 5);
        assert!(!beat.check(2000, 5));
        assert!(!beat.check(2000, 5));
        assert!(!beat.check(3000, 5));
    }
}
