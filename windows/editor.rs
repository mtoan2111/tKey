// SPDX-License-Identifier: GPL-2.0-or-later
//! Decides whether the keyboard is still in the editor a word was typed in.
//!
//! An editor with a suggestion list keeps the keyboard while accessibility
//! reports the highlighted suggestion as the focused element, and reports the
//! editor again when the list closes. Each of those is a focus event. None of
//! them means that the user went to another field.

#[derive(Clone, Copy, PartialEq)]
pub enum Role {
    /// An edit or combo box.
    Editor,
    /// A row, menu item, the list around them or anything else that cannot
    /// take the keyboard itself. It cannot hold typed text.
    Suggestion,
    /// A page or another element that may or may not accept text.
    Other,
}

struct Known<E> {
    element: E,
    window: usize,
    moves: usize,
    kind: usize,
    role: Role,
    // Suggestions appeared before the editor behind them was ever seen.
    unseen: bool,
}

pub struct Editors<E> {
    known: Option<Known<E>>,
    id: usize,
}

impl<E> Default for Editors<E> {
    fn default() -> Self {
        Self { known: None, id: 0 }
    }
}

/// What accessibility says about the focused element.
pub struct Focused<E> {
    pub element: E,
    pub window: usize,
    /// Number of clicks, Tabs and other explicit moves by the user so far.
    pub moves: usize,
    pub kind: usize,
    pub role: Role,
}

impl<E> Editors<E> {
    /// Returns the identity of the editor receiving the keys and its kind.
    /// The identity changes whenever a word must not continue.
    pub fn see(&mut self, now: Focused<E>, same: impl Fn(&E, &E) -> bool) -> (usize, usize) {
        if let Some(known) = self
            .known
            .as_mut()
            .filter(|known| known.window == now.window && known.moves == now.moves)
        {
            if same(&known.element, &now.element) {
                known.kind = now.kind;
                return (self.id, now.kind);
            }
            if now.role == Role::Suggestion {
                known.unseen |= known.role != Role::Editor;
                // Keep the protection of a password field or address bar.
                return (self.id, if now.kind == 0 { known.kind } else { now.kind });
            }
            // The editor behind the first letters was not known yet:
            // - A page that has just opened answers for its field until its
            //   accessibility tree is ready. Suggestions that nobody clicked
            //   need an editor, and this is the first one to show up.
            // - Typing on a spreadsheet cell or another item opens an editor
            //   that already holds those letters, whatever its type is.
            let item = known.role == Role::Suggestion;
            if (item || now.role == Role::Editor) && std::mem::take(&mut known.unseen) {
                known.element = now.element;
                known.role = now.role;
                known.kind = now.kind;
                return (self.id, now.kind);
            }
        }
        self.id = self.id.wrapping_add(1);
        let kind = now.kind;
        self.known = Some(Known {
            element: now.element,
            window: now.window,
            moves: now.moves,
            kind,
            role: now.role,
            unseen: now.role == Role::Suggestion,
        });
        (self.id, kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASSWORD: usize = 1;
    const ADDRESS: usize = 2;

    fn see(e: &mut Editors<u32>, element: u32, kind: usize, suggestion: bool) -> (usize, usize) {
        at(e, element, kind, suggestion, 7, 0)
    }
    fn page(e: &mut Editors<u32>, element: u32) -> (usize, usize) {
        let now = Focused { element, window: 7, moves: 0, kind: 0, role: Role::Other };
        e.see(now, |a, b| a == b)
    }
    fn at(
        e: &mut Editors<u32>,
        element: u32,
        kind: usize,
        suggestion: bool,
        window: usize,
        moves: usize,
    ) -> (usize, usize) {
        let role = if suggestion { Role::Suggestion } else { Role::Editor };
        let now = Focused { element, window, moves, kind, role };
        e.see(now, |a, b| a == b)
    }

    #[test]
    fn opening_changing_and_closing_suggestions_stays_in_the_editor() {
        let mut e = Editors::default();
        let first = see(&mut e, 1, 0, false);
        assert_eq!(see(&mut e, 20, 0, true), first);
        assert_eq!(see(&mut e, 21, 0, true), first);
        assert_eq!(see(&mut e, 1, 0, false), first);
    }

    #[test]
    fn suggestions_keep_the_kind_of_their_editor() {
        for kind in [ADDRESS, PASSWORD] {
            let mut e = Editors::default();
            let first = see(&mut e, 1, kind, false);
            assert_eq!(see(&mut e, 20, 0, true), first);
        }
        let mut e = Editors::default();
        see(&mut e, 1, ADDRESS, false);
        assert_eq!(see(&mut e, 20, PASSWORD, true).1, PASSWORD);
    }

    #[test]
    fn another_editor_never_continues_a_word() {
        let mut e = Editors::default();
        let first = see(&mut e, 1, 0, false).0;
        let second = see(&mut e, 2, 0, false).0;
        assert_ne!(first, second);
        // Coming back is a new visit, even to the very same element.
        let third = see(&mut e, 1, 0, false).0;
        assert!(third != first && third != second);
        // Nor does a visit through a suggestion of the first editor.
        see(&mut e, 20, 0, true);
        assert_ne!(see(&mut e, 2, 0, false).0, third);
    }

    #[test]
    fn an_editor_first_seen_after_its_suggestions_is_the_same_one() {
        let mut e = Editors::default();
        let first = page(&mut e, 100);
        assert_eq!(see(&mut e, 20, 0, true), first);
        assert_eq!(see(&mut e, 1, 0, false), first);
        // Only once: the editor is known from here on.
        assert_eq!(see(&mut e, 21, 0, true), first);
        assert_ne!(see(&mut e, 2, 0, false).0, first.0);
        // The list can also be the very first thing that is reported.
        let mut e = Editors::default();
        let first = see(&mut e, 20, 0, true);
        assert_eq!(see(&mut e, 1, ADDRESS, false), (first.0, ADDRESS));
    }

    #[test]
    fn an_editor_opened_by_typing_on_an_item_continues_the_word() {
        // A spreadsheet cell, clicked, and the pane it opens for the text.
        let mut e = Editors::default();
        let cell = see(&mut e, 20, 0, true);
        assert_eq!(page(&mut e, 100), cell);
        assert_eq!(page(&mut e, 100), cell);
        // The next element is another place.
        assert_ne!(page(&mut e, 101).0, cell.0);
        // So is one reached by a click or Tab.
        let mut e = Editors::default();
        let cell = at(&mut e, 20, 0, true, 7, 0);
        assert_ne!(at(&mut e, 1, 0, false, 7, 1).0, cell.0);
    }

    #[test]
    fn a_page_without_suggestions_is_not_its_field() {
        let mut e = Editors::default();
        let first = page(&mut e, 100).0;
        assert_ne!(see(&mut e, 1, 0, false).0, first);
    }

    #[test]
    fn a_window_change_or_user_move_ends_the_visit() {
        let mut e = Editors::default();
        let first = at(&mut e, 1, ADDRESS, false, 7, 0);
        let moved = at(&mut e, 20, 0, true, 7, 1);
        assert_ne!(moved.0, first.0);
        assert_eq!(moved.1, 0, "a list in the page is not an address bar");
        let away = at(&mut e, 20, 0, true, 8, 1);
        assert_ne!(away.0, moved.0);
    }
}
