// SPDX-License-Identifier: GPL-2.0-or-later
//! Shared state for the foreground game's keyboard stream. No text is stored.
use std::cell::RefCell;

pub const AUTO: u8 = 1;
pub const ENTER: u8 = 2;
pub const T: u8 = 3;
pub const RETURN_KEY: u8 = 1;
pub const T_KEY: u8 = 2;
pub const ESCAPE: u8 = 3;
pub const COMPOSE: u8 = 1;
pub const CHANGED: u8 = 2;
pub const IN_CHAT: u8 = 4;

#[derive(Default)]
struct Game {
    chat: bool,
    // A movement key still held when chat opens must not enter the composer.
    held: [u64; 4],
}
thread_local! {
    static GAME: RefCell<Game> = RefCell::new(Game::default());
}

#[no_mangle]
pub extern "C" fn tk_game_reset() {
    GAME.replace(Game::default());
}

// Called once for each physical down/up in a configured game. "action" is
// zero for modified shortcuts except Shift+Enter. Never swallow delimiters.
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
        let was_held = *held & mask != 0;
        if up {
            *held &= !mask;
            return 0;
        }
        let prior = g.chat;
        let delimiter = action == ESCAPE || action == RETURN_KEY;
        let opener = (mode == ENTER && action == RETURN_KEY) || (mode == T && action == T_KEY);
        if mode == AUTO {
            g.chat = editable;
        } else if !repeat && !was_held {
            if delimiter && g.chat {
                g.chat = false;
            } else if opener {
                g.chat = true;
            }
        }
        let mut result = if g.chat { IN_CHAT } else { 0 };
        if g.chat != prior || delimiter {
            result |= CHANGED;
        }
        if !g.chat || delimiter || (opener && !prior) || was_held || (repeat && !prior) {
            *held |= mask;
        } else {
            result |= COMPOSE;
        }
        result
    })
}
