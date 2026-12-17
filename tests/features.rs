use tkey::{codec, Engine};
fn run(e: &Engine, raw: &str) -> String {
    String::from_utf16(&e.preview(raw)).unwrap()
}
fn engine(method: usize, encoding: usize, flags: u32) -> Engine {
    let mut e = Engine::default();
    assert!(e.configure(method, encoding, flags, ""));
    e
}
#[test]
fn auto_restore() {
    let mut e = engine(0, 0, 1);
    for raw in ["windows", "WiFi", "google", "word", "software", "GOOGLE"] {
        for stop in [" ", ",", "!"] {
            let input = format!("{raw}{stop}");
            assert_eq!(run(&e, &input), input);
        }
    }
    assert_eq!(
        run(&e, "khachsf khafch khachf test tieengs Vieetj "),
        "khàch khàch khàch tét tiếng Việt "
    );
    for c in "Google".chars() {
        e.key(c as u32, false, false);
    }
    assert!(!e.plain_space());
    let edit = e.key(32, false, false).unwrap();
    assert_eq!(edit.erase, 5);
    assert_eq!(
        String::from_utf16_lossy(&edit.units[..edit.count]),
        "Google "
    );
}
#[test]
fn manual_and_one_time_commands() {
    let mut e = engine(0, 0, 0);
    for c in "TeSt".chars() {
        e.key(c as u32, false, false);
    }
    let edit = e.key(0x110000, false, false).unwrap();
    assert_eq!(edit.erase, 3);
    assert_eq!(String::from_utf16_lossy(&edit.units[..edit.count]), "TeSt");
    assert!(e.key(0x110000, false, false).is_none());
    e.key(0x110001, false, false);
    assert!(e.key(119, false, false).is_none());
    assert!(e.key(119, false, false).is_some());
    e.reset();
    e.key(0x110002, false, false);
    for c in "bla".chars() {
        e.key(c as u32, false, false);
    }
    assert_eq!(e.key(115, false, false).unwrap().units[0], 'á' as u16);
    assert!(e.plain_space());
    for c in "blas".chars() {
        assert!(e.key(c as u32, false, false).is_none());
    }
    assert_eq!(run(&engine(0, 0, 2), "blas"), "blá");
}
#[test]
fn no_restore_after_edit_or_target_change() {
    for (code, address, secure) in [
        (8, false, false),
        (32, false, false),
        (97, false, true),
        (97, true, false),
    ] {
        let mut e = engine(0, 0, 0);
        for c in "TeSt".chars() {
            e.key(c as u32, false, false);
        }
        e.key(code, address, secure);
        assert!(e.key(0x110000, false, false).is_none());
    }
}
#[test]
fn methods() {
    assert_eq!(
        run(&engine(2, 0, 0), "w [] aw uw ow dd dduwowngf"),
        "w [] ă ư ơ đ đường"
    );
    assert_eq!(
        run(&engine(3, 0, 0), "Tie^ng' Vie^t. dd u+ o+ a( a\\?"),
        "Tiếng Việt đ ư ơ ă a?"
    );
    assert_eq!(run(&engine(4, 0, 0), "u* o* a^'"), "ư ơ ấ");
    let mut e = Engine::default();
    for sample in [
        "microsoft",
        "telex-pro",
        "telex-std",
        "viqr",
        "vni",
        "vni-new",
    ] {
        let raw =
            std::fs::read_to_string(format!("x-unikey-1.0.4/doc/im-samples/{sample}")).unwrap();
        assert!(e.configure(5, 0, 0, &raw), "{sample}");
    }
    assert!(e.configure(5, 0, 0, "; Test\nq = Tone1\ne = Roof-E\nd = D-Mark"));
    assert_eq!(run(&e, "ddeeq"), "đế");
    assert!(!e.configure(5, 0, 0, "invalid"));
}
#[test]
fn macro_case_phrases_and_limits() {
    let mut e = engine(0, 0, 8 | 16 | 4);
    e.options(true, true);
    assert!(e.add("TP", "Thành phố"));
    assert!(e.add("xin chao", "Xin chào"));
    assert!(e.add("as", &"a".repeat(255)));
    assert!(e.add(&"w".repeat(64), "OK"));
    assert!(!e.add(&"w".repeat(65), "No"));
    assert_eq!(
        run(&e, "TP. tp, xin chao! windows "),
        "Thành phố. tp, Xin chào! windows "
    );
    assert_eq!(run(&e, "as "), format!("{} ", "a".repeat(255)));
    assert_eq!(run(&e, &format!("{} ", "w".repeat(64))), "OK ");
    e.english(false);
    assert_eq!(run(&e, "xin chao!"), "Xin chào!");
    assert_eq!(run(&e, "as."), format!("{}.", "a".repeat(255)));
}
#[test]
fn live_output() {
    for encoding in 0..5 {
        let e = engine(0, encoding, 0);
        for (raw, want) in [
            ("Tieengs Vieetj", "Tiếng Việt"),
            ("khachsf", "khàch"),
            ("ddang ", "đang "),
            ("hoanf", "hoàn"),
            ("thuowng", "thương"),
        ] {
            assert_eq!(
                run(&e, raw),
                codec::encode(want, encoding),
                "{encoding} {raw}"
            );
        }
    }
}
#[test]
fn bounded_edits() {
    let alphabet = b"abcdewnoiuyzstfgxjlrrABUEOW[]{}1234567890^.+*?'~(,  \x08\x08\x08";
    let mut rng = 8732u32;
    for method in 0..5 {
        for encoding in 0..5 {
            let mut e = engine(method, encoding, 1 | 2 | 16);
            let mut len = 0usize;
            for _ in 0..30000 {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                let c = alphabet[rng as usize % alphabet.len()];
                if let Some(edit) = e.key(c as u32, false, false) {
                    assert!(edit.erase <= len);
                    len = len - edit.erase + edit.count;
                } else if c == 8 {
                    len = len.saturating_sub(1)
                } else {
                    len += 1
                }
            }
        }
    }
}
