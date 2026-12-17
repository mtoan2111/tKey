// SPDX-License-Identifier: GPL-2.0-or-later
// Keep the launch preference separate from the current Windows access token.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Stay,
    AskAdmin,
    ReturnToDesktop,
    ClearPreference,
}

pub fn decide(elevated: bool, saved: bool, clicked: bool) -> Action {
    match (elevated, saved, clicked) {
        (true, _, true) => Action::ReturnToDesktop,
        // UAC was declined on startup. Allow disabling future prompts.
        (false, true, true) => Action::ClearPreference,
        (false, true, false) | (false, false, true) => Action::AskAdmin,
        _ => Action::Stay,
    }
}

// A restart argument can only verify an already granted privilege level.
// It never requests elevation or accepts an executable or command.
pub fn restart(arg: &str) -> Option<(bool, &str)> {
    let (mode, id) = arg.split_once('=')?;
    let elevated = match mode {
        "--tkey-admin" => true,
        "--tkey-standard" => false,
        _ => return None,
    };
    (id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())).then_some((elevated, id))
}

#[cfg(test)]
mod tests {
    use super::{decide, restart, Action::*};
    #[test]
    fn startup_and_toggle() {
        assert_eq!(decide(false, false, false), Stay);
        assert_eq!(decide(false, false, true), AskAdmin);
        assert_eq!(decide(false, true, false), AskAdmin);
        assert_eq!(decide(false, true, true), ClearPreference);
        for saved in [false, true] {
            assert_eq!(decide(true, saved, false), Stay);
            assert_eq!(decide(true, saved, true), ReturnToDesktop);
        }
    }
    #[test]
    fn only_accept_internal_restart_ids() {
        let id = "1234567890abcdef1234567890abcdef";
        for (mode, admin) in [("admin", true), ("standard", false)] {
            assert_eq!(restart(&format!("--tkey-{mode}={id}")), Some((admin, id)));
        }
        for arg in [
            "--login",
            "--after-update",
            "--tkey-admin=",
            "--tkey-admin=xyz",
            "--tkey-standard=\\other",
            "--tkey-admin=1234567890abcdef1234567890abcde!",
        ] {
            assert_eq!(restart(arg), None);
        }
    }
}
