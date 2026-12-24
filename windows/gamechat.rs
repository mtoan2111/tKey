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
//! The same read finds games that nobody declared. An ordinary application
//! keeps its input method on the whole time. An application seen with it off
//! and later on, in the same focused window, switches it with its text box:
//! tKey remembers that name and from then on follows what it reports. A window
//! that only ever reads off, such as a remote-desktop viewer, is never taken
//! for a game. A few well-known games are listed so that they are right from
//! their first key, before tKey has seen them switch.
//!
//! An ordinary application that draws its own interface in one window switches
//! its input method too, on in a text field and off elsewhere (Qt does). What
//! tells it from a game is the text caret: such an application shows the
//! system caret in its text field, and a game draws its chat box itself and
//! has none. A window seen with its input method on and a caret is never
//! taken for a game, and a name learned before the caret was seen is dropped.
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
/// An application without a mode has its input method off: keep watching it.
pub const QUIET: u32 = WM_APP + 8;
/// It has now been seen both off and on. The message says which it is now.
pub const SWITCHES_ON: u32 = WM_APP + 9;
pub const SWITCHES_OFF: u32 = WM_APP + 10;
/// A followed application has its input method on and shows a text caret.
pub const TEXT_FIELD: u32 = WM_APP + 11;
/// The caret of a text field may be created a moment after the input method
/// is switched on: look once more this long after, before calling it a game.
const CARET_WAIT: Duration = Duration::from_millis(100);

/// Games right from their first key. A name tKey could not try in the real
/// game only follows what that game reports, so a wrong guess about its chat
/// key can never type into the game.
const KNOWN: [(&str, u8); 6] = [
    ("league of legends.exe", crate::game::ENTER),
    ("cs2.exe", crate::game::FOLLOW),
    ("csgo.exe", crate::game::FOLLOW),
    ("dota2.exe", crate::game::FOLLOW),
    ("tslgame.exe", crate::game::FOLLOW),
    ("valorant-win64-shipping.exe", crate::game::FOLLOW),
];

/// The game mode of an executable the user has set no mode for, or zero.
pub fn known(name: &str) -> u8 {
    KNOWN
        .iter()
        .find(|(known, _)| *known == name)
        .map_or(0, |&(_, mode)| mode)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Purpose {
    /// Compare with tKey's belief, and correct it once the game is trusted.
    Compare,
    /// The game is known to report its chat: correct the belief at once.
    Follow,
    /// An application without a mode: find out whether it switches.
    Learn,
}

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
    pub purpose: Purpose,
}

static TX: OnceLock<Option<mpsc::SyncSender<Request>>> = OnceLock::new();

/// Ask for a comparison `after` from now. `believed` is what tKey thinks.
pub fn check(
    seq: u32,
    game: HWND,
    panel: HWND,
    believed: bool,
    exe: &str,
    after: Duration,
    purpose: Purpose,
) {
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
            purpose,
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

/// The window of that thread that has the keyboard focus, and whether the
/// thread shows a text caret.
unsafe fn focus(window: HWND) -> (usize, bool) {
    let mut info: GUITHREADINFO = zeroed();
    info.cbSize = size_of::<GUITHREADINFO>() as u32;
    let thread = GetWindowThreadProcessId(window, null_mut());
    if thread == 0 || GetGUIThreadInfo(thread, &mut info) == 0 {
        return (0, false);
    }
    (info.hwndFocus as usize, !info.hwndCaret.is_null())
}

/// What has been read for one application that has no mode. Both states must
/// come from the same focused window: a viewer whose own dialogs take text
/// does not switch the window that shows the other computer. Off must be read
/// twice: one such read can be a window that is still starting. A window that
/// was on with a text caret has a real text field, and is remembered as that.
#[derive(Default)]
pub struct Watch {
    focus: usize,
    on: bool,
    off: u8,
    text: usize,
}

impl Watch {
    pub fn see(&mut self, focus: usize, on: bool, caret: bool) {
        if focus != self.focus {
            *self = Self { focus, on: false, off: 0, text: self.text };
        }
        if on && caret {
            self.text = focus;
        }
        self.on |= on;
        self.off = self.off.saturating_add(u8::from(!on));
    }
    pub fn switches(&self) -> bool {
        self.focus != 0 && self.on && self.off >= 2 && self.focus != self.text
    }
}

/// The watch kept for one application, by executable name.
fn watch<'a>(watched: &'a mut Vec<(String, Watch)>, exe: &str) -> &'a mut Watch {
    let index = match watched.iter().position(|(name, _)| name == exe) {
        Some(index) => index,
        None => {
            // Bounded: a name seen long ago is simply learned again.
            if watched.len() >= 64 {
                watched.remove(0);
            }
            watched.push((exe.to_owned(), Watch::default()));
            watched.len() - 1
        }
    };
    &mut watched[index].1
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
    let mut watched: Vec<(String, Watch)> = Vec::new();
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
        if request.purpose == Purpose::Learn {
            let (at, caret) = unsafe { focus(window) };
            if !unsafe { current(request.seq, window) } {
                continue;
            }
            let watch = watch(&mut watched, &request.exe);
            watch.see(at, on, caret);
            if on && watch.switches() {
                std::thread::sleep(CARET_WAIT);
                let (again, caret) = unsafe { focus(window) };
                if again != at || !unsafe { current(request.seq, window) } {
                    continue;
                }
                watch.see(at, on, caret);
            }
            let message = match (watch.switches(), on) {
                (true, true) => SWITCHES_ON,
                (true, false) => SWITCHES_OFF,
                (false, false) => QUIET,
                // On and never off: an ordinary application.
                (false, true) => continue,
            };
            unsafe {
                PostMessageW(request.panel as HWND, message, request.seq as usize, window as isize);
            }
            continue;
        }
        let index = match seen.iter().position(|(name, _)| *name == request.exe) {
            Some(index) => index,
            None => {
                seen.push((request.exe.clone(), Trust::default()));
                seen.len() - 1
            }
        };
        if on && request.purpose == Purpose::Follow {
            // What tKey follows may be an application it took for a game
            // before its caret was there to see. The window thread knows.
            let (at, caret) = unsafe { focus(window) };
            if caret && unsafe { current(request.seq, window) } {
                watch(&mut watched, &request.exe).see(at, on, caret);
                unsafe {
                    PostMessageW(
                        request.panel as HWND,
                        TEXT_FIELD,
                        request.seq as usize,
                        window as isize,
                    );
                }
            }
        }
        seen[index].1.learn(request.believed, on);
        let trusted = request.purpose == Purpose::Follow || seen[index].1.trusted();
        if trusted && on != request.believed {
            if request.purpose == Purpose::Compare {
                // A game that is slow to switch would otherwise look like a
                // disagreement with the key just pressed. Correct only when a
                // second look says the same. A followed game has no key to
                // disagree with: a late read only leaves the belief as it was.
                std::thread::sleep(Duration::from_millis(60));
                if !unsafe { current(request.seq, window) } {
                    continue;
                }
                if unsafe { mode(window) }.map(|m| m != 0) != Some(on) {
                    continue;
                }
            }
            if unsafe { current(request.seq, window) } {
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
            "ime check seq={} believed={} ime_on={on} trusted={trusted}",
            request.seq, request.believed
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
    fn an_application_that_switches_its_input_method_is_a_game() {
        let mut game = Watch::default();
        game.see(7, false, false);
        game.see(7, false, false);
        assert!(!game.switches());
        game.see(7, true, false);
        assert!(game.switches());
    }

    #[test]
    fn a_text_field_with_a_caret_is_not_a_chat_box() {
        let mut app = Watch::default();
        app.see(7, false, false);
        app.see(7, false, false);
        app.see(7, true, true);
        assert!(!app.switches());
        // Not later either, when the caret is read a moment too early.
        app.see(7, false, false);
        app.see(7, true, false);
        assert!(!app.switches());
        // Nor after another of its windows had the focus in between.
        app.see(9, true, false);
        app.see(7, false, false);
        app.see(7, false, false);
        app.see(7, true, false);
        assert!(!app.switches());
    }

    #[test]
    fn a_caret_seen_after_the_switch_takes_it_back() {
        let mut app = Watch::default();
        app.see(7, false, false);
        app.see(7, false, false);
        app.see(7, true, false);
        assert!(app.switches());
        app.see(7, true, true);
        assert!(!app.switches());
    }

    #[test]
    fn a_caret_while_the_input_method_is_off_says_nothing() {
        let mut game = Watch::default();
        game.see(7, false, true);
        game.see(7, false, true);
        game.see(7, true, false);
        assert!(game.switches());
    }

    #[test]
    fn a_launcher_with_a_text_field_does_not_hide_the_game_window() {
        let mut game = Watch::default();
        game.see(5, true, true);
        game.see(7, false, false);
        game.see(7, false, false);
        game.see(7, true, false);
        assert!(game.switches());
    }

    #[test]
    fn one_off_read_while_a_window_starts_is_not_a_switch() {
        let mut starting = Watch::default();
        starting.see(7, false, false);
        for _ in 0..4 {
            starting.see(7, true, false);
        }
        assert!(!starting.switches());
    }

    #[test]
    fn a_viewer_that_is_always_off_is_never_a_game() {
        let mut viewer = Watch::default();
        for _ in 0..4 {
            viewer.see(7, false, false);
        }
        assert!(!viewer.switches());
        // Its own dialog takes text, in another window: still not a switch.
        viewer.see(9, true, true);
        assert!(!viewer.switches());
        viewer.see(7, false, false);
        assert!(!viewer.switches());
    }

    #[test]
    fn an_ordinary_application_is_never_a_game() {
        let mut editor = Watch::default();
        for _ in 0..4 {
            editor.see(7, true, true);
        }
        assert!(!editor.switches());
    }

    #[test]
    fn known_games_have_a_mode_and_other_names_have_none() {
        assert_eq!(known("league of legends.exe"), crate::game::ENTER);
        assert_eq!(known("dota2.exe"), crate::game::FOLLOW);
        assert_eq!(known("notepad.exe"), 0);
        assert_eq!(known(""), 0);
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
