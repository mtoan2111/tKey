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
// A text box that erases `erase` times, a code point each on Windows and a
// whole letter with its marks elsewhere.
fn typed(e: &mut Engine, keys: &str) -> String {
    typed_with(e, keys, cfg!(windows))
}
// A text box whose Backspace removes one code point (Windows, Chromium) or a
// whole letter with its combining marks (Cocoa).
fn typed_with(e: &mut Engine, keys: &str, code_point: bool) -> String {
    let mut text: Vec<char> = Vec::new();
    for c in keys.chars() {
        match e.key(c as u32, false, false) {
            Some(edit) => {
                for _ in 0..edit.erase {
                    let mark = |c: &char| ('\u{300}'..='\u{36f}').contains(c);
                    if !code_point && text.last().is_some_and(mark) {
                        text.pop();
                    }
                    text.pop();
                }
                text.extend(String::from_utf16_lossy(&edit.units[..edit.count]).chars());
            }
            None => text.push(c),
        }
    }
    text.into_iter().collect()
}
#[test]
fn changing_a_tone_in_combining_unicode_leaves_no_extra_letter() {
    let nfc = |text: &str| codec::convert(text, 1, 0).unwrap();
    for (keys, want) in [
        ("asf", "à"),
        ("asa", "ấ"),
        ("asw", "ắ"),
        ("hoafn", "hoàn"),
        ("tieengs", "tiếng"),
        ("Aasf", "Ầ"),
        ("uwowf", "ườ"),
        ("thuowrn", "thưởn"),
    ] {
        let mut e = engine(0, 1, 0);
        assert_eq!(nfc(&typed(&mut e, keys)), want, "{keys}");
    }
}
#[test]
fn combining_unicode_types_what_precomposed_does() {
    let alphabet: Vec<char> = "aaeeoouuwwdsfrxjz ".chars().collect();
    let mut seed = 12345u32;
    for _ in 0..3000 {
        let mut keys = String::new();
        for _ in 0..12 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            keys.push(alphabet[(seed >> 16) as usize % alphabet.len()]);
        }
        let plain = typed(&mut engine(0, 0, 0), &keys);
        let combining = typed(&mut engine(0, 1, 0), &keys);
        assert_eq!(codec::convert(&combining, 1, 0).unwrap(), plain, "{keys}");
    }
}
#[test]
fn a_restore_that_does_nothing_keeps_the_word() {
    // Nothing was converted, so there is nothing to restore: the word goes on.
    let mut e = engine(0, 0, 0);
    for c in "viet".chars() {
        assert!(e.key(c as u32, false, false).is_none());
    }
    assert!(e.key(0x110000, false, false).is_none());
    let edit = e.key('s' as u32, false, false).unwrap();
    assert_eq!(String::from_utf16_lossy(&edit.units[..edit.count]), "ét");
    // A restore that does work still ends the word.
    let mut e = engine(0, 0, 0);
    for c in "tieengs".chars() {
        e.key(c as u32, false, false);
    }
    assert!(e.key(0x110000, false, false).is_some());
    assert!(e.key('s' as u32, false, false).is_none());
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

#[test]
fn sentence_initials() {
    let vi = engine(0, 0, 32);
    assert_eq!(
        run(&vi, "xin chaof.  dduowngf ddi. aasm. oong. ư. w. "),
        "xin chào.  Đường đi. Ấm. Ông. Ư. Ư. "
    );
    assert_eq!(run(&engine(1, 0, 32), "ok. d9a1ng"), "ok. Đáng");
    assert_eq!(
        run(
            &engine(0, 0, 36),
            r#"ok.  "hello". dr. james. 3.14 x.y. hi"#
        ),
        r#"ok.  "Hello". Dr. james. 3.14 x.y. Hi"#
    );
    assert_eq!(run(&engine(0, 0, 0), "xin. chaof"), "xin. chào");
    assert_eq!(run(&engine(0, 0, 33), "ok. windows "), "ok. Windows ");
}
#[test]
fn bilingual_spelling() {
    let vi = engine(0, 0, 64);
    assert_eq!(
        run(&vi, "chinhr suwax uoongs suwax chia sex boor xung "),
        "chỉnh sửa uống sữa chia sẻ bổ sung "
    );
    assert_eq!(run(&engine(1, 0, 64), "chi3nh su74a "), "chỉnh sửa ");
    assert_eq!(run(&vi, "teh khachsf khafch "), "the khàch khàch ");
    assert_eq!(
        run(&engine(0, 0, 100), "teh. teh.com teh. next"),
        "the. Teh.com the. Next"
    );
    assert_eq!(run(&engine(0, 0, 68), "teh. \x08 "), "teh. ");
    let en = engine(0, 0, 68);
    assert_eq!(
        run(&en, "teh Teh, thier? recieve! TEH tEh "),
        "the The, their? receive! TEH tEh "
    );
    assert_eq!(
        run(&en, "a_teh foo@teh x.teh teh.net 123teh teh"),
        "a_teh foo@teh x.teh teh.net 123teh teh"
    );
    assert_eq!(run(&engine(0, 0, 4), "teh "), "teh ");
    assert_eq!(run(&engine(0, 0, 100), "hi. teh wierd "), "hi. The weird ");
}
#[test]
fn personal_rules_and_undo() {
    let mut e = engine(0, 0, 100);
    for (k, v) in [
        ("", "a"),
        ("one two three", "a"),
        ("ok", "ok"),
        ("teh", "a\nb"),
        ("a  b", "abc"),
        ("hi", ""),
    ] {
        assert!(!e.add_rule(k, v));
    }
    assert!(e.add_rule("ko", "không"));
    assert!(e.add_rule("teh", "technology"));
    assert!(e.add_rule("xin chao", "xin chào"));
    assert_eq!(
        run(&e, "hi. ko teh xin chao "),
        "hi. Không technology xin chào "
    );
    assert_eq!(run(&e, "teh \x08 "), "teh ");
    assert_eq!(run(&e, "xin chao,\x08 "), "xin chao ");
    assert_eq!(run(&e, "hi. ko \x08 "), "hi. Ko ");
    for c in "ko".chars() {
        assert!(e.key(c as u32, false, false).is_none());
    }
    assert!(!e.plain_space());
    assert_eq!(e.key(32, false, false).unwrap().erase, 2);
    assert!(e.plain_space());
    assert!(e.key(8, false, false).is_none());
    assert_eq!(run(&engine(0, 0, 64), "chinhr suwax \x08 "), "chỉnh sữa ");
    for encoding in 0..codec::COUNT {
        let e = engine(0, encoding, 64);
        assert_eq!(
            run(&e, "chinhr suwax "),
            codec::encode("chỉnh sửa ", encoding)
        );
        assert_eq!(
            run(&e, "chinhr suwax \x08"),
            codec::encode("chỉnh sữa", encoding)
        );
    }
}
#[test]
fn spelling_boundaries() {
    let mut e = engine(0, 0, 100);
    for (address, secure) in [(true, false), (false, true)] {
        for c in "teh. teh ".chars() {
            assert!(e.key(c as u32, address, secure).is_none());
        }
    }
    e.reset();
    for c in "teh ".chars() {
        e.suppress_expansion();
        assert!(e.key(c as u32, false, false).is_none());
    }
    for c in "teh ".chars() {
        e.key(c as u32, false, false);
    }
    e.reset();
    assert!(e.key(8, false, false).is_none());
    e.options(true, true);
    assert!(e.add("teh", "macro"));
    assert_eq!(run(&e, "teh "), "macro ");
}

#[test]
fn builtin_overrides_and_disabling() {
    let mut e = engine(0, 0, 68);
    assert!(!e.disable_rule("unknown"));
    assert!(!e.add_rule("teh", ""));
    assert!(e.disable_rule("Teh"));
    assert!(e.disable_rule("chỉnh sữa"));
    assert_eq!(
        run(&e, "teh Teh. chỉnh sữa thier "),
        "teh Teh. chỉnh sữa their "
    );
    assert!(e.add_rule("teh", "tech"));
    assert_eq!(run(&e, "teh Teh! teh \x08 "), "tech Tech! teh ");
    assert_eq!(run(&engine(0, 0, 68), "teh "), "the ");
}

// Chromium on macOS removes one code point per Backspace, so the engine must
// count the marks of a letter like it does on Windows. The mode is a runtime
// switch because Cocoa text boxes on the same machine remove a whole letter.
#[test]
fn code_point_erase_mode_matches_a_chromium_text_box() {
    let nfc = |text: &str| codec::convert(text, 1, 0).unwrap();
    let alphabet: Vec<char> = "aaeeoouuwwdsfrxjz ".chars().collect();
    for code_point in [false, true] {
        tkey::set_code_point_erase(code_point);
        for (keys, want) in [
            ("vieetj", "việt"),
            ("vieetjj", "viêtj"),
            ("tieengs", "tiếng"),
            ("hoafn", "hoàn"),
            ("uwowf", "ườ"),
            ("asa", "ấ"),
        ] {
            let got = typed_with(&mut engine(0, 1, 0), keys, code_point);
            assert_eq!(nfc(&got), want, "{keys} code_point={code_point}");
        }
        let mut seed = 777u32;
        for _ in 0..3000 {
            let mut keys = String::new();
            for _ in 0..12 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                keys.push(alphabet[(seed >> 16) as usize % alphabet.len()]);
            }
            let plain = typed_with(&mut engine(0, 0, 0), &keys, code_point);
            let combining = typed_with(&mut engine(0, 1, 0), &keys, code_point);
            assert_eq!(
                codec::convert(&combining, 1, 0).unwrap(),
                plain,
                "{keys} code_point={code_point}"
            );
        }
    }
    tkey::set_code_point_erase(cfg!(windows));
}
