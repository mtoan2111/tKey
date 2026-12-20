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

#[cfg(test)]
mod tests {
    use super::*;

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
