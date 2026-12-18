use tkey::Engine;

#[test]
fn preview_respects_settings_and_preserves_live_composition() {
    let mut e = Engine::default();
    e.options(true, true);
    assert!(e.add("tp", "Thành phố"));
    assert!(e.key('o' as u32, false, false).is_none());
    let out = e.preview("Tieengs Vieetj tp 🧡");
    assert_eq!(String::from_utf16(&out).unwrap(), "Tiếng Việt Thành phố 🧡");
    assert_eq!(
        e.key('o' as u32, false, false).unwrap().units[0],
        'ô' as u16
    );
    let vni = Engine::new(true, false, false);
    assert_eq!(
        String::from_utf16(&vni.preview("Tie6ng1 Vie6t5")).unwrap(),
        "Tiếng Việt"
    );
}

#[test]
fn ctrl_shift_toggles_once_on_release_in_either_order() {
    use tkey::tk_ctrl_shift as key;
    for ctrl_first in [false, true] {
        for ctrl_last in [false, true] {
            assert!(!key(ctrl_first, !ctrl_first, false));
            assert!(!key(true, true, false));
            assert!(!key(true, true, false));
            assert!(!key(ctrl_last, !ctrl_last, false));
            assert!(key(false, false, false));
            assert!(!key(false, false, false));
        }
    }
}

#[test]
fn ctrl_shift_cancels_on_another_key_or_focus_change() {
    use tkey::tk_ctrl_shift as key;
    for extra in [(true, true), (false, false), (true, false)] {
        assert!(!key(true, false, false));
        assert!(!key(true, true, false));
        assert!(!key(extra.0, extra.1, true));
        assert!(!key(true, false, false));
        assert!(!key(false, false, false));
    }
    assert!(!key(false, true, false));
    assert!(!key(false, true, true));
    assert!(!key(true, true, false));
    assert!(!key(false, false, false));
    assert!(!key(true, false, false));
    assert!(!key(false, false, false));
}

fn type_word(input: &str, vni: bool, modern: bool) -> String {
    let mut e = Engine::new(vni, modern, false);
    let mut visible = Vec::new();
    for c in input.chars() {
        if let Some(edit) = e.key(c as u32, false, false) {
            assert!(edit.erase <= visible.len());
            visible.truncate(visible.len() - edit.erase);
            visible.extend_from_slice(&edit.units[..edit.count]);
        } else if c == '\x08' {
            visible.pop();
        } else {
            visible.push(c as u16);
        }
    }
    String::from_utf16(&visible).unwrap()
}
#[test]
fn telex() {
    for (raw, expected) in [
        ("w ww W uw ow dd oo ô ooo", "ư w Ư ư ơ đ ô ô oo"),
        ("Dduwowngf dduowngf DDUOWNGF", "Đường đường ĐƯỜNG"),
        ("Tieengs Vieetj vaafn", "Tiếng Việt vần"),
        ("Nguyeexn Vieetj Nam", "Nguyễn Việt Nam"),
        ("gias gif guwir quyeets quocso", "giá gì gửi quyết quốc"),
        ("chaof buooir sangs", "chào buổi sáng"),
        ("thuowng nguwowif vieets", "thương người viết"),
        ("nuwowcs nguoiwf taays nghieeng", "nước người tấy nghiêng"),
        ("hoaf thuy s", "hòa thuy s"),
        ("oos\x08a tieeng\x08s", "a tiến"),
        ("asf arx az asz ass", "à ã az a as"),
        ("ao anhs aasy duowis", "ao ánh ấy dưới"),
        ("oos.oo\x08 oos\x08", "ố. "),
        ("thuowr thuwas mua", "thuở thứa mua"),
    ] {
        assert_eq!(type_word(raw, false, false), expected, "{raw}");
    }
}
#[test]
fn chat_tone_after_circumflex() {
    for modern in [false, true] {
        for (input, expected) in [
            (
                "nawng nangw nawngj nawngs NAwNG",
                "năng năng nặng nắng NĂNG",
            ),
            ("nawng suaats khaR nawng", "năng suất khả năng"),
            ("ee ee xin chafo", "ê ê xin chào"),
            (
                "nhaamf nhaafm nhamaf nhamfa NhAamf",
                "nhầm nhầm nhầm nhầm NhẦm",
            ),
            ("Tooi vuwaf gox nhaamf", "Tôi vừa gõ nhầm"),
            ("nooij nooji noioj Nooij NOOIJ", "nội nội nội Nội NỘI"),
            ("nooij dung HaF Nooij", "nội dung Hà Nội"),
            ("laj nhinf ddepj ruwa", "lạ nhìn đẹp rưa"),
            ("nooi\x08ij", "nội"),
            ("nhaanj nhaajn nhaanj laji", "nhận nhận nhận lại"),
            ("nôij NÔIJ nhânj đepj", "nội NỘI nhận đẹp"),
        ] {
            assert_eq!(type_word(input, false, modern), expected, "{input}");
        }
    }
    assert_eq!(type_word("no6i5", true, false), "nội");
}

#[test]
fn vni() {
    assert_eq!(
        type_word("To6i ye6u tie6ng1 Vie6t5 d9u7o7ng2 12", true, false),
        "Tôi yêu tiếng Việt đường 12"
    );
}
#[test]
fn tones() {
    assert_eq!(
        type_word("hoaf khoer thuys hoangf", false, true),
        "hoà khoẻ thuý hoàng"
    );
    assert_eq!(
        type_word("hoaf khoer thuys hoangf", false, false),
        "hòa khỏe thúy hoàng"
    );
}
#[test]
fn secure_boundary() {
    let mut input = Engine::default();
    for (c, secure) in [('o', false), ('o', true), ('o', false)] {
        assert!(input.key(c as u32, false, secure).is_none());
    }
}

#[test]
fn brackets() {
    assert_eq!(
        type_word("] [ } { ]s [f nh[ s]j t][ng ]\x08", false, false),
        "ư ơ Ư Ơ ứ ờ nhơ sự tương "
    );
    assert_eq!(type_word("] [ } {", true, false), "] [ } {");
    for (literal, secure) in [(true, false), (false, true), (false, false)] {
        let mut input = Engine::new(false, false, literal);
        for (key, want) in [(']', 'ư'), ('[', 'ơ')] {
            let edit = input.key(key as u32, true, secure);
            if secure || literal {
                assert!(edit.is_none());
            } else {
                let edit = edit.unwrap();
                assert_eq!((edit.erase, edit.count, edit.units[0]), (0, 1, want as u16));
            }
        }
    }
}

#[test]
fn repeat_brackets_for_literal_punctuation() {
    for (input, expected) in [
        ("[[ ]] {{ }} [[]] {{}}", "[ ] { } [] {}"),
        ("t][ng ][ ]s [[oo]]", "tương ươ ứ [ô]"),
        ("]s[[", "ứ["),
        ("u w uw] ơ[ ư] ]\x08]", "u ư ưư ơơ ưư ư"),
        ("[[a]] [[b]]", "[a] [b]"),
    ] {
        assert_eq!(type_word(input, false, false), expected, "{input}");
    }
    assert_eq!(type_word("[[ ]] {{ }}", true, false), "[[ ]] {{ }}");
}

#[test]
fn telex_w_outside_the_address_bar() {
    for (input, expected) in [
        ("w W ww WW ws Wf", "ư Ư w W ứ Ừ"),
        ("thw ddwngf tw[ng", "thư đừng tương"),
        ("aw ow uw uowng nawng", "ă ơ ư ương năng"),
        ("w\x08w w \x08s", "ư ứ"),
    ] {
        assert_eq!(type_word(input, false, false), expected, "{input}");
    }
    assert_eq!(type_word("w W www", true, false), "w W www");
    for (address, secure) in [(true, false), (false, true)] {
        let mut e = Engine::default();
        for c in "w W www.tkey.com thw".chars() {
            assert!(e.key(c as u32, address, secure).is_none(), "{c}");
        }
    }
}

#[test]
fn shortcuts_and_free_marking() {
    let mut e = Engine::default();
    e.options(true, true);
    assert!(e.add("tp", "Thành phố"));
    assert!(e.add("as", "Ánh sáng"));
    assert!(!e.add("a  b", "invalid"));
    assert!(!e.add("abc", &"a".repeat(256)));
    let mut visible = Vec::new();
    for c in "TP as banf ".chars() {
        if let Some(edit) = e.key(c as u32, false, false) {
            visible.truncate(visible.len() - edit.erase);
            visible.extend_from_slice(&edit.units[..edit.count]);
        } else {
            visible.push(c as u16);
        }
    }
    assert_eq!(
        String::from_utf16(&visible).unwrap(),
        "Thành phố Ánh sáng bàn "
    );
    e.options(false, false);
    assert!(e.add("tp", "Thành phố"));
    for b in b"banf tp " {
        assert!(e.key(*b as u32, false, false).is_none());
    }
    e.options(true, true);
    assert!(e.add("tp", "Thành phố"));
    for b in b"tp " {
        assert!(e.key(*b as u32, false, true).is_none());
    }
}

#[test]
fn do_not_expand_in_address_or_carry_raw_keys_between_fields() {
    let mut e = Engine::default();
    e.options(true, true);
    assert!(e.add("tp", "Thành phố"));
    for key in b"tp " {
        assert!(e.key(*key as u32, true, false).is_none());
    }
    assert!(e.key('o' as u32, true, false).is_none());
    assert_eq!(e.key('o' as u32, true, false).unwrap().units[0], 'ô' as u16);
    e.reset();
    assert!(e.key('t' as u32, false, false).is_none());
    e.reset();
    for key in b"p " {
        assert!(e.key(*key as u32, false, false).is_none());
    }
    assert!(e.key('o' as u32, false, false).is_none());
    assert!(e.key('o' as u32, false, true).is_none());
    assert!(e.key('o' as u32, false, false).is_none());
}

#[test]
fn informal_z_onset_and_tone_removal() {
    assert_eq!(
        type_word("zoo Zoo ZOO zooo zoos zoosz asz zoo\x08", false, false),
        "zô Zô ZÔ zoo zố zô a z"
    );
    assert_eq!(type_word("zoo zo6", true, false), "zoo zô");
    for (literal, secure) in [(false, false), (false, true), (true, false)] {
        let mut engine = Engine::new(false, false, literal);
        for c in b"zo" {
            assert!(engine.key(*c as u32, true, secure).is_none());
        }
        let change = engine.key('o' as u32, true, secure);
        if literal || secure {
            assert!(change.is_none());
        } else {
            let change = change.unwrap();
            assert_eq!(
                (change.erase, change.count, change.units[0]),
                (1, 1, 'ô' as u16)
            );
        }
    }
}

#[test]
fn accent_after_deleting_space() {
    for (input, expected) in [
        ("ddang \x08s", "đáng"),
        ("đang \x08s", "đáng"),
        ("DDANG \x08S", "ĐÁNG"),
        ("khuyeens \x08f", "khuyền"),
        ("ddangs \x08z", "đang"),
        ("ddang \x08\x08s", "đán"),
        ("ddang  \x08s", "đang s"),
        ("ddang a\x08s", "đang s"),
        ("ddang. \x08s", "đang.s"),
    ] {
        assert_eq!(type_word(input, false, false), expected, "{input}");
    }
    assert_eq!(type_word("d9ang \x081", true, false), "đáng");
}

#[test]
fn same_accent_after_deleting_space() {
    for input in ["khuyeens \x08s", "khuyeesn \x08s", "khuyến \x08s"] {
        assert_eq!(type_word(input, false, false), "khuyến", "{input}");
    }
    assert_eq!(type_word("khuye6n1 \x081", true, false), "khuyến");
    assert_eq!(type_word("as \x08ss ass", false, false), "as as");
}

#[test]
fn plain_space_restores_only_letters_on_immediate_backspace() {
    let mut e = Engine::default();
    e.options(true, true);
    assert!(e.add("s", "shortcut"));
    assert!(e.add("ban", "expansion"));
    for c in "ddang".chars() {
        e.key(c as u32, false, false);
    }
    assert!(e.plain_space());
    assert!(e.key(8, false, false).is_none());
    let edit = e.key('s' as u32, false, false).unwrap();
    assert_eq!(edit.erase, 3);
    assert_eq!(String::from_utf16_lossy(&edit.units[..edit.count]), "áng");
    assert!(e.plain_space()); // 's' must not trigger a shortcut.
    assert!(e.key(8, false, false).is_none());
    let same = e.key('s' as u32, false, false).unwrap();
    assert_eq!((same.erase, same.count), (0, 0));
    assert!(e.plain_space());
    e.reset();
    assert!(e.key(8, false, false).is_none());
    assert!(e.key('f' as u32, false, false).is_none());

    e.reset();
    for c in "ban".chars() {
        e.key(c as u32, false, false);
    }
    assert!(!e.plain_space());
    assert!(e.key(32, false, false).is_some());
    assert!(e.key(8, false, false).is_none());
    assert!(e.key('s' as u32, false, false).is_none());
}

#[test]
fn keep_space_between_tone_and_next_onset() {
    for modern in [true, false] {
        let raw = "tooi thif sao mooxi nhaamf nawng nooij ";
        let want = "tôi thì sao mỗi nhầm năng nội ";
        assert_eq!(
            type_word(&raw.repeat(1000), false, modern),
            want.repeat(1000)
        );
        assert_eq!(
            type_word(
                "thif sao thif  sao thif s thif xong mooxi ngaf y",
                false,
                modern
            ),
            "thì sao thì  sao thì s thì xong mỗi ngà y"
        );
    }
}

#[test]
fn space_fast_path_preserves_only_exact_expansions() {
    let mut e = Engine::default();
    e.options(true, true);
    assert!(e.add("tp", "Thành phố"));
    assert!(e.plain_space());
    for _ in 0..1000 {
        for c in b"thi" {
            assert!(e.key(*c as u32, false, false).is_none());
        }
        let accent = e.key('f' as u32, false, false).unwrap();
        assert_eq!((accent.erase, accent.units[0]), (1, 'ì' as u16));
        assert!(e.plain_space());
        for c in b"sao" {
            assert!(e.key(*c as u32, false, false).is_none());
        }
        assert!(e.plain_space());
    }
    for c in b"tp" {
        assert!(e.key(*c as u32, false, false).is_none());
    }
    assert!(!e.plain_space());
    let edit = e.key(32, false, false).unwrap();
    assert_eq!(edit.erase, 2);
    assert_eq!(
        String::from_utf16_lossy(&edit.units[..edit.count]),
        "Thành phố "
    );
    assert!(e.plain_space());
    for (bar, secure) in [(true, false), (false, true)] {
        for c in b"tp" {
            assert!(e.key(*c as u32, false, false).is_none());
        }
        assert!(!e.plain_space());
        assert!(e.key(32, bar, secure).is_none());
        assert!(e.plain_space());
    }
}

#[test]
fn only_replace_the_changed_suffix() {
    for (word, key, vni, deleted, inserted) in [
        ("thi", 'f', false, 1, "ì"),
        ("thi", '2', true, 1, "ì"),
        ("Thi", 's', false, 1, "í"),
        ("khong", 'o', false, 3, "ông"),
        ("nhaam", 'f', false, 2, "ầm"),
        ("moo", 'x', false, 1, "ỗ"),
        ("to", 'o', false, 1, "ô"),
        ("nooi", 'j', false, 2, "ội"),
        ("nha", 'f', false, 1, "à"),
        ("nha", 's', false, 1, "á"),
        ("nha", 'r', false, 1, "ả"),
        ("nha", 'x', false, 1, "ã"),
        ("nha", 'j', false, 1, "ạ"),
        ("nhaf", 'z', false, 1, "a"),
        ("nhaf", 's', false, 1, "á"),
        ("hoaf", 'n', false, 2, "oàn"),
    ] {
        let mut e = Engine::default();
        if vni {
            e = Engine::new(true, false, false);
        }
        for c in word.chars() {
            e.key(c as u32, false, false);
        }
        let edit = e.key(key as u32, false, false).unwrap();
        assert_eq!(edit.erase, deleted, "{word} + {key}");
        assert_eq!(
            String::from_utf16_lossy(&edit.units[..edit.count]),
            inserted,
            "{word} + {key}"
        );
    }
}

#[test]
fn acute_tone_and_retyping_after_delete() {
    for (modern, xo) in [(true, "xoá"), (false, "xóa")] {
        for input in [
            "cacs",
            "casc",
            "cc\x08\x08cacs",
            "cacs\x08\x08\x08cacs",
            "cacs\x08c",
        ] {
            assert_eq!(type_word(input, false, modern), "các", "{input}");
        }
        for input in ["xoas", "xosa", "xoas\x08\x08\x08xoas"] {
            assert_eq!(type_word(input, false, modern), xo, "{input}");
        }
        assert_eq!(type_word("teex", false, modern), "tễ");
    }
    assert_eq!(type_word("xoas\x08as", false, true), "xoá");
    assert_eq!(type_word("cacs xoas cacs", false, true), "các xoá các");
}

#[test]
fn replace_tone_after_final_ch() {
    for raw in ["kháchf", "khachsf", "khaschf", "khafch", "khachf"] {
        assert_eq!(type_word(raw, false, false), "khàch", "{raw}");
    }
    assert_eq!(type_word("khach12", true, false), "khàch");
}
#[test]
fn edit_previous_word_after_erasing_a_typo_and_space() {
    for (raw, expected) in [
        ("khách f\x08\x08f", "khàch"),
        ("khachs f\x08\x08f", "khàch"),
        ("khachs nooi\x08\x08\x08\x08f", "khàch"),
        ("banj a\x08\x08a", "bận"),
        ("ddang f\x08\x08s", "đáng"),
        ("khuyeens f\x08\x08s", "khuyến"),
        ("khachs f\x08f", "khách f"),
        ("khachs .\x08\x08f", "khàch"),
        ("khachs abcdefghijklm\x08\x08f", "khách abcdefghijkf"),
    ] {
        assert_eq!(type_word(raw, false, false), expected, "{raw}");
    }
    assert_eq!(type_word("khach1 f\x08\x082", true, false), "khàch");
    let mut e = Engine::default();
    e.options(true, true);
    assert!(e.add("f", "expanded"));
    for c in "khachs".chars() {
        e.key(c as u32, false, false);
    }
    assert!(e.plain_space());
    for c in [102, 8, 8] {
        assert!(e.key(c, false, false).is_none());
    }
    let edit = e.key(102, false, false).unwrap();
    assert_eq!(
        (
            edit.erase,
            String::from_utf16_lossy(&edit.units[..edit.count])
        ),
        (3, "àch".into())
    );
    assert!(e.plain_space());
    e.key(102, false, false);
    e.reset();
    for c in [8, 8, 102] {
        assert!(e.key(c, false, false).is_none());
    }
}

#[test]
fn backspace_across_many_composed_words() {
    for (word, chunk, vni, tone) in [
        ("khachs", " tieengs Vieetj,", false, "f"),
        ("khach1", " tie6ng1 Vie6t5,", true, "2"),
    ] {
        let tail = chunk.repeat(35);
        let count = type_word(&tail, vni, false).chars().count();
        let input = format!("{word}{tail}{}{tone}", "\x08".repeat(count));
        assert_eq!(type_word(&input, vni, false), "khàch");
    }
    let tail = "b".repeat(450);
    assert_eq!(
        type_word(&format!("ddang{tail}{}s", "\x08".repeat(450)), false, false),
        "đáng"
    );
    assert_eq!(
        type_word("banj,  nooi\x08\x08\x08\x08\x08\x08a", false, false),
        "bận"
    );
    assert_eq!(
        type_word("ddang abc\x08\x08\x08\x08s a\x08\x08f", false, false),
        "đàng"
    );
}

#[test]
fn history_is_bounded_and_never_crosses_protected_fields() {
    let tail = " a".repeat(300);
    assert_eq!(
        type_word(
            &format!("ddang{tail}{}s", "\x08".repeat(tail.len())),
            false,
            false
        ),
        "đangs"
    );
    for (address, secure) in [(true, false), (false, true), (false, false)] {
        let mut e = Engine::default();
        for c in "ddang a b".chars() {
            e.key(c as u32, false, false);
        }
        if !address && !secure {
            e.reset()
        } else {
            e.key(8, address, secure);
        }
        for c in [8, 8, 8, 8, 115] {
            assert!(e.key(c, false, false).is_none());
        }
    }
    let mut e = Engine::default();
    for c in "ddang abc".chars() {
        if c == ' ' {
            assert!(e.plain_space());
        } else {
            e.key(c as u32, false, false);
        }
    }
    assert!(e.plain_space());
    for c in [8; 5] {
        e.key(c, false, false);
    }
    let edit = e.key('s' as u32, false, false).unwrap();
    assert_eq!(String::from_utf16_lossy(&edit.units[..edit.count]), "áng");
}

#[test]
fn hundreds_of_symbols_and_punctuation() {
    for (count, expected) in [(80, "đáng"), (90, "đangs")] {
        let tail = "...  a".repeat(count);
        let text = format!("ddang{tail}{}s", "\x08".repeat(tail.len()));
        assert_eq!(type_word(&text, false, false), expected);
    }
    // Recent words are retained even after thousands of buffer rotations.
    let prefix = "xin chafo ".repeat(1000);
    let tail = " a".repeat(80);
    let input = format!("{prefix}khachs{tail}{}f", "\x08".repeat(tail.len()));
    assert!(type_word(&input, false, false).ends_with("khàch"));
}
#[test]
fn tone_moves_after_deleting_final_consonant() {
    assert_eq!(type_word("hoanf\x08", false, false), "hòa");
    assert_eq!(type_word("hoanf\x08", false, true), "hoà");
    assert_eq!(
        type_word("hoanf abc\x08\x08\x08\x08\x08", false, false),
        "hòa"
    );
    assert_eq!(type_word("hoan2\x08n", true, false), "hoàn");
    assert_eq!(type_word("hoaf\x08", false, true), "ho");
}

#[test]
fn long_words_survive_key_buffer_compaction() {
    let text = "nghieeng ".repeat(60);
    assert_eq!(type_word(&text, false, false), "nghiêng ".repeat(60));
    assert_eq!(
        type_word(&(text + &"\x08".repeat(59 * 8 + 1) + "s"), false, false),
        "nghiếng"
    );
    let mut e = Engine::default();
    e.options(true, true);
    assert!(e.add("tp1", "Thành phố"));
    for _ in 0..2000 {
        for c in "tp1".chars() {
            e.key(c as u32, false, false);
        }
        assert!(!e.plain_space());
        e.key(8, false, false);
        assert!(e.plain_space());
    }
}

#[test]
fn names_and_loanwords_outside_the_standard_rimes_take_tones() {
    let e = Engine::default();
    for (keys, word) in [
        ("Bawcs Kajn", "Bắc Kạn"),
        ("Koon Koosc", "Kôn Kốc"),
        ("Ddawks Lawks", "Đắk Lắk"),
        ("Ddawsk Lawsk", "Đắk Lắk"),
        ("booosc mooosc sooosc", "boóc moóc soóc"),
        ("vooojc tooofng xooong", "voọc toòng xoong"),
        ("loaos ngoaos khoaof", "loáo ngoáo khoào"),
        ("quychs quyus", "quých quýu"),
    ] {
        assert_eq!(String::from_utf16(&e.preview(keys)).unwrap(), word);
    }
    // A stop takes sắc or nặng only, and other consonants still cannot carry k.
    assert_eq!(String::from_utf16(&e.preview("Ddawkf awks")).unwrap(), "Đăkf ăks");
}

#[test]
fn shortcuts_expand_in_english_mode() {
    let mut e = Engine::default();
    assert!(e.configure(0, 0, 4, ""));
    e.options(true, true);
    assert!(e.add("bk", "bách khoa hà nội"));
    let out = e.preview("as bk ");
    assert_eq!(String::from_utf16(&out).unwrap(), "as bách khoa hà nội ");
}

// A text field that applies the engine's edits, as an application would.
fn field(e: &mut Engine, text: &mut String, keys: &str) {
    for c in keys.chars() {
        if c == ' ' && e.plain_space() {
            text.push(c);
        } else if let Some(edit) = e.key(c as u32, false, false) {
            for _ in 0..edit.erase {
                text.pop().expect("erased past the start of the field");
            }
            text.push_str(&String::from_utf16(&edit.units[..edit.count]).unwrap());
        } else if c == '\x08' {
            text.pop();
        } else {
            text.push(c);
        }
    }
}

fn restoring(method: usize) -> Engine {
    let mut e = Engine::default();
    e.options(true, false);
    assert!(e.configure(method, 0, 1, ""));
    e
}

#[test]
fn deleting_a_restored_word_with_digits_leaves_the_left_word_alone() {
    // Digits are plain keys in Telex and the other methods that do not use
    // them as tones, so each method uses its own tone key afterwards.
    for (method, tone) in [(0, "s"), (2, "s"), (3, "'"), (4, "'")] {
        for token in ["ddang1", "user1", "test1", "wow3", "aa1", "ddos3", "a1b2c3", "dd11", "w1"] {
            let mut e = restoring(method);
            let mut text = String::new();
            field(&mut e, &mut text, &format!("abc {token} "));
            while text.chars().count() > 3 {
                field(&mut e, &mut text, "\x08");
            }
            assert_eq!(text, "abc", "{method} {token}");
            field(&mut e, &mut text, tone);
            let mut fresh = restoring(method);
            let mut expected = String::new();
            field(&mut fresh, &mut expected, &format!("abc{tone}"));
            assert_eq!(text, expected, "{method} {token}");
        }
    }
}

#[test]
fn reopening_a_word_still_works_after_a_restored_word_with_digits() {
    let mut e = restoring(0);
    let mut text = String::new();
    field(&mut e, &mut text, "ddang user1 ");
    assert_eq!(text, "đang user1 ");
    field(&mut e, &mut text, &"\x08".repeat(7));
    assert_eq!(text, "đang");
    // The word before the deleted token can still take a tone.
    field(&mut e, &mut text, "s");
    assert_eq!(text, "đáng");
    // Same through the direct Space path.
    let mut e = restoring(0);
    let mut text = String::new();
    field(&mut e, &mut text, "ddang \x08s");
    assert_eq!(text, "đáng");
}

#[test]
fn restored_digit_tokens_survive_history_compaction() {
    let mut e = restoring(0);
    let mut text = String::new();
    for _ in 0..90 {
        field(&mut e, &mut text, "xin chao ");
    }
    field(&mut e, &mut text, "abc user1 ");
    let keep = text.chars().count() - "user1 ".chars().count();
    while text.chars().count() > keep {
        field(&mut e, &mut text, "\x08");
    }
    let before = text.clone();
    field(&mut e, &mut text, "s");
    assert_eq!(text, format!("{before}s"));
}
