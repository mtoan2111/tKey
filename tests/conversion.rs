use tkey::codec;

const VIQR: usize = 4;
const TCVN3: usize = 2;
const VNI: usize = 3;

fn back(text: &str, encoding: usize) -> Option<String> {
    let bytes = codec::file(text.as_bytes(), 0, encoding)?;
    Some(String::from_utf8(codec::file(&bytes, encoding, 0)?).unwrap())
}

#[test]
fn viqr_keeps_ordinary_text() {
    for text in [
        "Bạn là ai?",
        "Tôi đi chơi.",
        "Hết rồi.",
        "Anh ấy đã đi.",
        r"add C:\notes a'",
        "ADD Add dd DD Dd",
        "Đà Nẵng",
        "dđ đd",
        "a^ a? a~ a. o+ u+ a( e^' ê' â'",
        r"\ \\ a\ \'",
        "x ' y ^ . ?",
        "a('a(' ắ(",
        "Tiếng Việt, tiếng Anh: add. 😀 ñ",
    ] {
        assert_eq!(back(text, VIQR).as_deref(), Some(text), "{text:?}");
        let clip = codec::convert(text, 0, VIQR).unwrap();
        assert_eq!(codec::convert(&clip, VIQR, 0).as_deref(), Some(text), "{text:?}");
    }
}

#[test]
fn viqr_output_is_unchanged_where_nothing_clashes() {
    assert_eq!(codec::text("Tiếng Việt", VIQR).unwrap(), "Tie^'ng Vie^.t");
    assert_eq!(codec::text("Bạn khỏe không?", VIQR).unwrap(), "Ba.n kho?e kho^ng?");
    // Only the character that would join its neighbour is escaped.
    assert_eq!(codec::text("Bạn là ai?", VIQR).unwrap(), "Ba.n la` ai\\?");
    assert_eq!(codec::text("add", VIQR).unwrap(), "ad\\d");
    assert_eq!(codec::text(r"C:\notes", VIQR).unwrap(), r"C:\\notes");
    assert_eq!(codec::text("dđ", VIQR).unwrap(), "\\ddd");
}

#[test]
fn old_viqr_files_still_decode() {
    assert_eq!(codec::convert("Tie^'ng Vie^.t", VIQR, 0).unwrap(), "Tiếng Việt");
    assert_eq!(codec::convert(r"add a\' d\d", VIQR, 0).unwrap(), "ađ a' dd");
    assert_eq!(codec::convert(r"end\", VIQR, 0).unwrap(), r"end\");
}

#[test]
fn viqr_round_trips_every_pair_and_many_triples() {
    let table: Vec<char> = include_str!("../core/vietnamese.tsv")
        .lines()
        .map(|l| l.chars().next().unwrap())
        .collect();
    let mut alphabet = table.clone();
    alphabet.extend((32u8..127).map(char::from));
    for &a in &alphabet {
        for &b in &alphabet {
            let text: String = [a, b].iter().collect();
            assert_eq!(back(&text, VIQR).as_deref(), Some(text.as_str()), "{text:?}");
        }
    }
    let small: Vec<char> = "adDeiouAEy^(+'`?~.\\ x đĐêôơưăâ áàảãạ"
        .chars()
        .collect();
    for &a in &small {
        for &b in &small {
            for &c in &small {
                let text: String = [a, b, c].iter().collect();
                assert_eq!(back(&text, VIQR).as_deref(), Some(text.as_str()), "{text:?}");
            }
        }
    }
}

#[test]
fn legacy_encodings_refuse_text_they_cannot_hold() {
    for encoding in [TCVN3, VNI] {
        for text in ["ñandú", "naïve façade", "🌏", "über", "Tiếng ñ"] {
            assert!(codec::file(text.as_bytes(), 0, encoding).is_none(), "{encoding} {text}");
            assert!(codec::convert(text, 0, encoding).is_none(), "{encoding} {text}");
        }
        assert_eq!(back("Tiếng Việt, café", encoding).as_deref(), Some("Tiếng Việt, café"));
    }
}

#[test]
fn legacy_encodings_never_return_different_text() {
    let table: Vec<char> = include_str!("../core/vietnamese.tsv")
        .lines()
        .map(|l| l.chars().next().unwrap())
        .collect();
    let mut alphabet = table;
    alphabet.extend((32u8..127).map(char::from));
    alphabet.extend("ñüïçéàÀ©°".chars());
    for encoding in [TCVN3, VNI] {
        for &a in &alphabet {
            for &b in &alphabet {
                let text: String = [a, b].iter().collect();
                // TCVN3 shares a byte between some capitals and small letters.
                if let Some(got) = back(&text, encoding) {
                    assert_eq!(got.to_lowercase(), text.to_lowercase(), "{encoding} {text:?}");
                }
            }
        }
    }
}
