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
