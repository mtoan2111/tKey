// SPDX-License-Identifier: GPL-2.0-or-later
//! Shared state for the foreground game's keyboard stream. No text is stored.
use std::cell::RefCell;

pub const AUTO: u8 = 1;
pub const ENTER: u8 = 2;
pub const T: u8 = 3;
/// The game reports by itself when its chat is open. No key is taken as a sign.
pub const FOLLOW: u8 = 4;
pub const RETURN_KEY: u8 = 1;
pub const T_KEY: u8 = 2;
pub const ESCAPE: u8 = 3;
pub const COMPOSE: u8 = 1;
pub const CHANGED: u8 = 2;
pub const IN_CHAT: u8 = 4;
/// A repeat from chat or from a manual transition. Always deliver key-up.
pub const SUPPRESS_REPEAT: u8 = 8;

#[derive(Default)]
struct Game {
    chat: bool,
    // A movement key still held when chat opens must not enter the composer.
    held: [u64; 4],
    // Remember the origin of a press until the physical release. This
    // includes letters that went through the system input source.
    typed: [u64; 4],
    // Windows async state is authoritative only for presses the hook passed.
    #[cfg(windows)]
    consumed: [u64; 4],
}
thread_local! {
    static GAME: RefCell<Game> = RefCell::new(Game::default());
}

#[no_mangle]
pub extern "C" fn tk_game_reset() {
    GAME.replace(Game::default());
}

#[cfg(windows)]
pub(crate) fn tracked(key: u8) -> bool {
    GAME.with_borrow(|g| {
        let i = usize::from(key / 64);
        (g.held[i] | g.typed[i]) & (1u64 << (key % 64)) != 0
    })
}

// A key passed to the host before the game logic saw it, such as
// Alt+Enter. Later repeats are treated as held, not as a new command.
#[cfg(windows)]
pub(crate) fn hold(key: u8) {
    GAME.with_borrow_mut(|g| g.held[usize::from(key / 64)] |= 1u64 << (key % 64));
}

#[cfg(windows)]
pub(crate) fn mark_consumed(key: u8) {
    GAME.with_borrow_mut(|g| g.consumed[usize::from(key / 64)] |= 1u64 << (key % 64));
}

#[cfg(windows)]
pub(crate) fn can_reconcile(key: u8) -> bool {
    GAME.with_borrow(|g| {
        let i = usize::from(key / 64);
        (g.held[i] | g.typed[i]) & !g.consumed[i] & (1u64 << (key % 64)) != 0
    })
}

#[cfg(windows)]
pub(crate) fn reconcile(mut down: impl FnMut(u8) -> bool) {
    GAME.with_borrow_mut(|game| {
        for index in 0..4 {
            let mut keys = (game.held[index] | game.typed[index]) & !game.consumed[index];
            while keys != 0 {
                let bit = keys.trailing_zeros();
                if !down((index as u8) * 64 + bit as u8) {
                    let keep = !(1u64 << bit);
                    game.held[index] &= keep;
                    game.typed[index] &= keep;
                }
                keys &= keys - 1;
            }
        }
    });
}

/// Set the chat state from outside the key stream, for a game whose chat box
/// can be seen by other means. Held keys are kept: a key held while chat
/// changes still belongs to whoever received its press.
#[no_mangle]
pub extern "C" fn tk_game_sync(chat: bool) {
    GAME.with_borrow_mut(|g| g.chat = chat);
}

// Called once for each physical down/up in a configured game. "action" is
// zero for modified shortcuts except Shift+Enter. Only the first down of a manual delimiter changes chat.
#[no_mangle]
pub extern "C" fn tk_game_event(
    mode: u8,
    key: u8,
    action: u8,
    up: bool,
    repeat: bool,
    editable: bool,
) -> u8 {
    GAME.with_borrow_mut(|g| {
        let mask = 1u64 << (key % 64);
        let held = &mut g.held[usize::from(key / 64)];
        let typed = &mut g.typed[usize::from(key / 64)];
        let was_held = *held & mask != 0;
        if up {
            *held &= !mask;
            *typed &= !mask;
            #[cfg(windows)]
            {
                g.consumed[usize::from(key / 64)] &= !mask;
            }
            return 0;
        }
        let was_typed = *typed & mask != 0;
        let prior = g.chat;
        let delimiter = action == ESCAPE || action == RETURN_KEY;
        let opener = (mode == ENTER && action == RETURN_KEY) || (mode == T && action == T_KEY);
        if mode == AUTO {
            g.chat = editable && action != ESCAPE;
        } else if mode != FOLLOW && !repeat && !was_held && !was_typed {
            if delimiter && g.chat {
                g.chat = false;
            } else if opener {
                g.chat = true;
            }
        }
        let mut result = if g.chat { IN_CHAT } else { 0 };
        if g.chat != prior || (delimiter && !was_held && !repeat) {
            result |= CHANGED;
        }
        if !matches!(mode, AUTO | FOLLOW) && was_held && (delimiter || opener) {
            return result | SUPPRESS_REPEAT;
        }
        if !g.chat && was_typed && !delimiter {
            return result | SUPPRESS_REPEAT;
        }
        if !g.chat || delimiter || (opener && !prior) || was_held || (repeat && !prior) {
            *held |= mask;
        } else {
            *typed |= mask;
            result |= COMPOSE;
        }
        result
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_synced_open_chat_is_closed_by_the_next_enter() {
        tk_game_reset();
        // The game kept its chat open across an Alt-Tab; tKey started closed.
        tk_game_sync(true);
        let result = tk_game_event(ENTER, 0x0d, RETURN_KEY, false, false, false);
        assert_eq!(result & IN_CHAT, 0, "Enter closes the chat the game had open");
        assert_ne!(result & CHANGED, 0);
    }

    #[test]
    fn a_followed_game_changes_chat_only_when_it_says_so() {
        tk_game_reset();
        // Closed: Enter, T and letters all go to the game and open nothing.
        for (key, action) in [(0x0d, RETURN_KEY), (0x54, 0), (0x51, 0)] {
            let result = tk_game_event(FOLLOW, key, action, false, false, false);
            assert_eq!(result & (IN_CHAT | COMPOSE), 0);
            tk_game_event(FOLLOW, key, 0, true, false, false);
        }
        // The game reports its chat open: letters are composed.
        tk_game_sync(true);
        let result = tk_game_event(FOLLOW, 0x41, 0, false, false, false);
        assert_eq!(result & (IN_CHAT | COMPOSE), IN_CHAT | COMPOSE);
        tk_game_event(FOLLOW, 0x41, 0, true, false, false);
        // Enter ends the word but the chat stays open until the game says so.
        let result = tk_game_event(FOLLOW, 0x0d, RETURN_KEY, false, false, false);
        assert_eq!(result & (IN_CHAT | COMPOSE | CHANGED), IN_CHAT | CHANGED);
        // A held Enter keeps repeating: it may be an ordinary editor.
        let result = tk_game_event(FOLLOW, 0x0d, RETURN_KEY, false, true, false);
        assert_eq!(result & SUPPRESS_REPEAT, 0);
    }

    #[test]
    fn a_synced_closed_chat_is_opened_by_the_next_enter() {
        tk_game_reset();
        tk_game_event(ENTER, 0x0d, RETURN_KEY, true, false, false);
        tk_game_sync(false);
        let result = tk_game_event(ENTER, 0x0d, RETURN_KEY, false, false, false);
        assert_ne!(result & IN_CHAT, 0);
    }
}
