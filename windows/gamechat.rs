// SPDX-License-Identifier: GPL-2.0-or-later
//! Keeps Game Mode's belief that the game's chat box is open in step with the
//! game. tKey infers it from Enter, Esc and T, which drifts when the game
//! closes the chat by itself or the window loses the focus with chat open.
//!
//! Some games switch the input method on while their chat box has the focus.
//! League of Legends does: the conversion mode read from the window's input
//! method reads 1 while chat is open and 0 otherwise, within 40 ms. A game that
//! does not do this must not be trusted, so a game is followed only after
//! tKey has seen this input-method mode agree with its own belief both ways
//! (nonzero when it believed chat was open, zero when closed) for that game.
//!
//! The read happens on a worker thread and never in the keyboard hook. The
//! answer comes back as a posted message, which carries the number of the game
//! event it belongs to so that a late answer cannot undo a newer key.
use super::*;
use std::{
    sync::{
        atomic::{AtomicU32, Ordering},
        mpsc, OnceLock,
    },
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::Input::Ime::ImmGetDefaultIMEWnd;

pub const OPEN: u32 = WM_APP + 6;
pub const CLOSED: u32 = WM_APP + 7;

static GENERATION: AtomicU32 = AtomicU32::new(0);

pub fn advance() {
    GENERATION.fetch_add(1, Ordering::AcqRel);
}

pub fn generation() -> u32 {
    GENERATION.load(Ordering::Acquire)
}

pub unsafe fn current(seq: u32, game: HWND) -> bool {
    !game.is_null() && GetForegroundWindow() == game && seq == generation()
}

const IMC_GETCONVERSIONMODE: usize = 1;
const WM_IME_CONTROL: u32 = 0x283;

pub struct Request {
    pub seq: u32,
    pub game: usize,
    pub panel: usize,
    pub believed: bool,
    pub exe: String,
    pub due: Instant,
}

static TX: OnceLock<Option<mpsc::SyncSender<Request>>> = OnceLock::new();

/// Ask for a comparison `after` from now. `believed` is what tKey thinks.
pub fn check(seq: u32, game: HWND, panel: HWND, believed: bool, exe: &str, after: Duration) {
    let tx = TX.get_or_init(|| {
        let (tx, rx) = mpsc::sync_channel::<Request>(64);
        std::thread::Builder::new()
            .name("tkey-gamechat".into())
            .spawn(move || work(rx))
            .ok()
            .map(|_| tx)
    });
    if let Some(tx) = tx {
        let _ = tx.try_send(Request {
            seq,
            game: game as usize,
            panel: panel as usize,
            believed,
            exe: exe.to_owned(),
            due: Instant::now() + after,
        });
    }
}

/// The input-method conversion mode of the window's thread, if it answers.
unsafe fn mode(window: HWND) -> Option<usize> {
    let ime = ImmGetDefaultIMEWnd(window);
    if ime.is_null() {
        return None;
    }
    let mut answer = 0usize;
    let sent = SendMessageTimeoutW(
        ime,
        WM_IME_CONTROL,
        IMC_GETCONVERSIONMODE,
        0,
        SMTO_ABORTIFHUNG,
        20,
        &mut answer,
    );
    (sent != 0).then_some(answer)
}

/// What has been seen for one game: the mode was nonzero while chat was
/// believed open, and zero while it was believed closed.
#[derive(Default)]
pub struct Trust {
    open: bool,
    closed: bool,
}

impl Trust {
    pub fn learn(&mut self, believed: bool, mode_on: bool) {
        self.open |= believed && mode_on;
        self.closed |= !believed && !mode_on;
    }
    pub fn trusted(&self) -> bool {
        self.open && self.closed
    }
}

fn work(rx: mpsc::Receiver<Request>) {
    let mut pending: Vec<Request> = Vec::new();
    let mut seen: Vec<(String, Trust)> = Vec::new();
    loop {
        let next = pending.iter().map(|r| r.due).min();
        let got = match next {
            None => rx.recv().ok(),
            Some(due) => match rx.recv_timeout(due.saturating_duration_since(Instant::now())) {
                Ok(request) => Some(request),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            },
        };
        if let Some(request) = got {
            pending.push(request);
            continue;
        }
        let now = Instant::now();
        let Some(at) = pending.iter().position(|r| r.due <= now) else {
            if next.is_none() {
                return;
            }
            continue;
        };
        let request = pending.swap_remove(at);
        let window = request.game as HWND;
        if !unsafe { current(request.seq, window) } {
            continue;
        }
        let Some(on) = (unsafe { mode(window) }).map(|m| m != 0) else {
            continue;
        };
        // The IME call may have waited while focus or chat changed.
        if !unsafe { current(request.seq, window) } {
            continue;
        }
        let index = match seen.iter().position(|(name, _)| *name == request.exe) {
            Some(index) => index,
            None => {
                seen.push((request.exe.clone(), Trust::default()));
                seen.len() - 1
            }
        };
        seen[index].1.learn(request.believed, on);
        if seen[index].1.trusted() && on != request.believed {
            // A game that is slow to switch would otherwise look like a
            // disagreement. Correct only when a second look says the same.
            std::thread::sleep(Duration::from_millis(60));
            if !unsafe { current(request.seq, window) } {
                continue;
            }
            let again = unsafe { mode(window) }.map(|m| m != 0);
            if again == Some(on) && unsafe { current(request.seq, window) } {
                unsafe {
                    let message = if on { OPEN } else { CLOSED };
                    PostMessageW(
                        request.panel as HWND,
                        message,
                        request.seq as usize,
                        window as isize,
                    );
                }
            }
        }
        super::gamelog::note(format!(
            "ime check seq={} believed={} ime_on={on} trusted={}",
            request.seq,
            request.believed,
            seen[index].1.trusted()
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_is_followed_only_after_both_directions_agree() {
        let mut trust = Trust::default();
        assert!(!trust.trusted());
        trust.learn(true, true);
        assert!(!trust.trusted());
        trust.learn(false, false);
        assert!(trust.trusted());
    }

    #[test]
    fn a_game_whose_mode_never_changes_is_never_trusted() {
        let mut always_off = Trust::default();
        let mut always_on = Trust::default();
        for believed in [true, false, true, false] {
            always_off.learn(believed, false);
            always_on.learn(believed, true);
        }
        assert!(!always_off.trusted());
        assert!(!always_on.trusted());
    }
}
