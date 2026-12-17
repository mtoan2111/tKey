//! Speed and coverage measurements for the typing engine. See benchmarks/README.md.
//!
//! cargo test --release --locked --test bench -- --ignored --nocapture --test-threads=1
//!
//! The method follows https://github.com/Funput/Funput/tree/main/benchmarks (MIT),
//! whose typing paragraphs are reused so the numbers can be compared.

use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::BTreeSet;
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tkey::Engine;

struct Counting;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        System.dealloc(pointer, layout)
    }
}
#[global_allocator]
static ALLOCATOR: Counting = Counting;

const TELEX: usize = 0;
const VNI: usize = 1;
const RESTORE: u32 = 1;

fn engine(method: usize, modern: bool, flags: u32) -> Engine {
    let mut e = Engine::new(method == VNI, modern, false);
    assert!(e.configure(method, 0, flags, ""));
    e
}

/// Types `keys`, applying every edit the way the platform does.
fn type_into(e: &mut Engine, keys: &str, out: &mut Vec<u16>) {
    for c in keys.chars() {
        match e.key(c as u32, false, false) {
            Some(edit) => {
                out.truncate(out.len().saturating_sub(edit.erase));
                out.extend_from_slice(&edit.units[..edit.count]);
            }
            None => out.extend_from_slice(c.encode_utf16(&mut [0; 2])),
        }
    }
}

fn typed(method: usize, modern: bool, flags: u32, keys: &str) -> String {
    let mut out = Vec::new();
    type_into(&mut engine(method, modern, flags), keys, &mut out);
    String::from_utf16_lossy(&out)
}

// ── Speed ──────────────────────────────────────────────────────────────────

/// Median time of one pass over `keys`, from 31 samples of about 20 ms.
fn median(mut pass: impl FnMut()) -> Duration {
    let mut count = 1u32;
    loop {
        let start = Instant::now();
        (0..count).for_each(|_| pass());
        if start.elapsed() > Duration::from_millis(20) {
            break;
        }
        count *= 2;
    }
    let mut samples: Vec<Duration> = (0..31)
        .map(|_| {
            let start = Instant::now();
            (0..count).for_each(|_| pass());
            start.elapsed() / count
        })
        .collect();
    samples.sort();
    samples[samples.len() / 2]
}

#[test]
#[ignore = "measurement"]
fn speed() {
    let paragraphs = [
        (
            "Telex",
            TELEX,
            "Tooi yeeu tieesng Vieejt. Hoom nay troiwf nuwowcs ddepj. Ban cos khoeer khoong?",
        ),
        (
            "VNI",
            VNI,
            "To6i ye6u tie6ng1 Vie6t5. Ho6m nay tro7i2 nu7o7c1 dde9p5. Ban co1 khoe3 kho6ng?",
        ),
    ];
    println!("\nsize_of::<Engine> = {} bytes", std::mem::size_of::<Engine>());
    println!("method | ns/key | new engine each pass | million keys/s | allocations/key | bytes/key");
    for (name, method, text) in paragraphs {
        let keys = text.chars().count();
        let mut out = Vec::with_capacity(256);
        let mut e = engine(method, false, RESTORE);
        // Warm the engine once, then count what typing alone allocates.
        type_into(&mut e, text, &mut out);
        let (allocations, bytes) = (
            ALLOCATIONS.load(Ordering::Relaxed),
            BYTES.load(Ordering::Relaxed),
        );
        out.clear();
        type_into(&mut e, text, &mut out);
        let allocations = ALLOCATIONS.load(Ordering::Relaxed) - allocations;
        let bytes = BYTES.load(Ordering::Relaxed) - bytes;
        let time = median(|| {
            out.clear();
            type_into(&mut e, black_box(text), &mut out);
            black_box(&out);
        });
        let per_key = time.as_secs_f64() * 1e9 / keys as f64;
        // Funput's bench builds its engine inside the measured pass.
        let fresh = median(|| {
            out.clear();
            type_into(&mut engine(method, false, RESTORE), black_box(text), &mut out);
            black_box(&out);
        });
        println!("{}", String::from_utf16_lossy(&out));
        println!(
            "{name} | {per_key:.0} | {:.0} | {:.2} | {:.2} | {:.1}",
            fresh.as_secs_f64() * 1e9 / keys as f64,
            1e3 / per_key,
            allocations as f64 / keys as f64,
            bytes as f64 / keys as f64,
        );
    }
}

// ── Vietnamese syllables ───────────────────────────────────────────────────

/// Each vowel without a tone, then huyền, hỏi, ngã, sắc and nặng.
const VOWELS: [(&str, &str, &str); 12] = [
    ("aàảãáạ", "a", "a"),
    ("ăằẳẵắặ", "aw", "a8"),
    ("âầẩẫấậ", "aa", "a6"),
    ("eèẻẽéẹ", "e", "e"),
    ("êềểễếệ", "ee", "e6"),
    ("iìỉĩíị", "i", "i"),
    ("oòỏõóọ", "o", "o"),
    ("ôồổỗốộ", "oo", "o6"),
    ("ơờởỡớợ", "ow", "o7"),
    ("uùủũúụ", "u", "u"),
    ("ưừửữứự", "uw", "u7"),
    ("yỳỷỹýỵ", "y", "y"),
];

/// The keys that produce `syllable`. The tone key follows its vowel, or comes
/// last when `tone_last` is set.
fn encode(syllable: &str, method: usize, tone_last: bool) -> String {
    let tones = if method == VNI {
        ["", "2", "3", "4", "1", "5"]
    } else {
        ["", "f", "r", "x", "s", "j"]
    };
    let mut keys = String::new();
    let mut pending = "";
    let mut previous = ' ';
    for c in syllable.chars() {
        let lower = c.to_lowercase().next().unwrap_or(c);
        let upper = lower != c;
        let found = VOWELS
            .iter()
            .find_map(|v| v.0.chars().position(|x| x == lower).map(|tone| (v, tone)));
        let (letters, tone) = match found {
            Some((v, tone)) => ((if method == VNI { v.2 } else { v.1 }).to_owned(), tone),
            None if lower == 'đ' => ((if method == VNI { "d9" } else { "dd" }).to_owned(), 0),
            None => (lower.to_string(), 0),
        };
        // Telex reads "oo" as ô, so a real double o takes a third key (boong).
        if method == TELEX && letters == "o" && previous == 'o' {
            keys.push('o');
        }
        previous = if letters == "o" { 'o' } else { ' ' };
        for (i, key) in letters.chars().enumerate() {
            keys.push(if upper && i == 0 {
                key.to_ascii_uppercase()
            } else {
                key
            });
        }
        if tone_last && tone != 0 {
            pending = tones[tone];
        } else {
            keys.push_str(tones[tone]);
        }
    }
    keys.push_str(pending);
    keys
}

/// Unique syllables of a word list. Words with f, j, w or z, or without a
/// Vietnamese vowel, are not Vietnamese syllables and are left out.
fn syllables(path: &str) -> BTreeSet<String> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .flat_map(str::split_whitespace)
        .map(|w| w.trim_matches(|c: char| !c.is_alphabetic()))
        .filter(|w| {
            let lower = w.to_lowercase();
            !lower.is_empty()
                && lower.chars().all(|c| c.is_alphabetic())
                && !lower.contains(['f', 'j', 'w', 'z'])
                && lower
                    .chars()
                    .any(|c| VOWELS.iter().any(|v| v.0.contains(c)))
        })
        .map(str::to_owned)
        .collect()
}

const ONSETS: &str = "b c ch d đ g gh gi h k kh l m n ng ngh nh p ph q qu r s t th tr v x";
const RIMES: &str = "a ac ach ai am an ang anh ao ap at au ay ăc ăm ăn ăng ăp ăt \
    âc âm ân âng âp ât âu ây e ec em en eng eo ep et ê êch êm ên ênh êp êt êu \
    i ia ich im in inh ip it iu iêc iêm iên iêng iêp iêt iêu yêm yên yêng yêt yêu \
    o oc oi om on ong ooc oong op ot oa oac oach oai oam oan oang oanh oao oap oat oay \
    oăc oăm oăn oăng oăt oe oen oeo oet ô ôc ôi ôm ôn ông ôp ôt ơ ơi ơm ơn ơp ơt \
    u ua uc ui um un ung up ut uân uâng uât uây uê uêch uênh uơ uôc uôi uôm uôn uông uôt \
    uy uya uych uyn uynh uyt uyu uyên uyêt ư ưa ưc ưi ưn ưng ưt ưu ươc ươi ươm ươn ương ươp ươt ươu \
    y ych yn ynh yt";

/// A word without its tone marks, in lower case, and the tones it carried.
fn split_tones(word: &str) -> (String, Vec<usize>) {
    let mut tones = Vec::new();
    let plain = word
        .to_lowercase()
        .chars()
        .map(|c| {
            for vowel in VOWELS {
                if let Some(tone) = vowel.0.chars().position(|x| x == c) {
                    if tone != 0 {
                        tones.push(tone);
                    }
                    return vowel.0.chars().next().unwrap();
                }
            }
            c
        })
        .collect();
    (plain, tones)
}

/// Misspellings in Viet74K (two tones, or a tone on the wrong letter), as listed
/// by Funput's CORPUS_NOISE. They are not counted as standard syllables.
const NOISE: &str = "chưởì cướì cưỡì dướỉ dịệp lèõ lưỡì lưỡí lưỡỉ lạị ngườì ngườí ngồí phổí \
    gìặt gĩữ qùy qúy qũy qụy gịa gỵa ngươí ngóeo quoắt rià sóoc tơì tươì";

/// Whether a word is built as a standard syllable: a known onset and rime, with
/// only sắc or nặng before a stop. Written without looking at the engine's own
/// tables, so it cannot hide what the engine rejects.
fn standard(word: &str) -> bool {
    let (plain, tones) = split_tones(word);
    if tones.len() > 1 {
        return false;
    }
    let onsets: Vec<&str> = std::iter::once("").chain(ONSETS.split_whitespace()).collect();
    let rime = onsets
        .iter()
        .filter_map(|onset| plain.strip_prefix(onset))
        .chain(plain.strip_prefix('g').filter(|r| r.starts_with('i')))
        .find(|rest| RIMES.split_whitespace().any(|r| r == *rest));
    rime.is_some_and(|r| {
        !r.ends_with(['c', 'p', 't']) && !r.ends_with("ch")
            || matches!(tones.first(), Some(4 | 5))
    })
}

#[test]
#[ignore = "measurement"]
fn coverage() {
    let path = std::env::var("TKEY_CORPUS").unwrap_or_else(|_| "benchmarks/sample.txt".into());
    let all = syllables(&path);
    let kept: BTreeSet<String> = all
        .iter()
        .filter(|w| standard(w) && !NOISE.split_whitespace().any(|n| n == *w))
        .cloned()
        .collect();
    println!("\n{path}: {} syllables, {} of them standard", all.len(), kept.len());
    println!("set | method | tone key | covered | missed | percent");
    for (set, words, name, method) in [
        ("all", &all, "Telex", TELEX),
        ("all", &all, "VNI", VNI),
        ("standard", &kept, "Telex", TELEX),
        ("standard", &kept, "VNI", VNI),
    ] {
        for (order, tone_last) in [("after its vowel", false), ("last", true)] {
            // Either tone style counts: hòa and hoà are both correct.
            let missed: Vec<String> = words
                .iter()
                .filter_map(|word| {
                    let keys = encode(word, method, tone_last);
                    let right = [false, true]
                        .iter()
                        .any(|&modern| typed(method, modern, 0, &keys) == *word);
                    (!right).then(|| {
                        format!("{word}\t{keys}\t{}", typed(method, false, 0, &keys))
                    })
                })
                .collect();
            println!(
                "{set} | {name} | {order} | {} | {} | {:.2}%",
                words.len() - missed.len(),
                missed.len(),
                100.0 * (words.len() - missed.len()) as f64 / words.len() as f64,
            );
            let report = format!(
                "benchmarks/.corpus/missed-{set}-{}-{}.tsv",
                name.to_lowercase(),
                if tone_last { "tone-last" } else { "tone-inline" }
            );
            std::fs::create_dir_all("benchmarks/.corpus").unwrap();
            std::fs::write(report, missed.join("\n")).unwrap();
        }
    }
}

// ── Every spelling the rules allow ─────────────────────────────────────────

/// Whether spelling lets `onset` stand before `rime`.
fn joins(onset: &str, rime: &str) -> bool {
    let front = rime.starts_with(['i', 'e', 'ê', 'y']);
    let soft = rime.starts_with(['i', 'e', 'ê']);
    if rime.starts_with('y') && !matches!(onset, "" | "qu") {
        return rime == "y" && matches!(onset, "h" | "k" | "l" | "m" | "s" | "t" | "v");
    }
    match onset {
        "" => !rime.starts_with("iê") && !matches!(rime, "ych" | "yn" | "ynh" | "yt"),
        "k" => front,
        "c" => !front,
        "gh" | "ngh" => soft,
        "g" | "ng" => !soft,
        "gi" => !rime.starts_with(['i', 'y']),
        "qu" => !rime.starts_with(['o', 'u', 'ư']) || rime == "ôc",
        _ => true,
    }
}

/// Each onset, rime and tone that spelling allows, typed and checked. Many are
/// not words; they show which parts of the syllable table the engine refuses.
/// Any placement of the tone mark counts.
#[test]
#[ignore = "measurement"]
fn generated() {
    println!("\nmethod | tone key | syllables | covered | missed | percent");
    let onsets: Vec<&str> = std::iter::once("").chain(ONSETS.split_whitespace()).collect();
    for (name, method) in [("Telex", TELEX), ("VNI", VNI)] {
        for (order, tone_last) in [("before the final consonant", false), ("last", true)] {
            let tones = if method == VNI {
                ["", "2", "3", "4", "1", "5"]
            } else {
                ["", "f", "r", "x", "s", "j"]
            };
            let mut total = 0;
            let mut missed = Vec::new();
            for onset in onsets.iter().filter(|&&o| o != "q") {
                for rime in RIMES.split_whitespace().filter(|r| joins(onset, r)) {
                    let coda = ["ch", "ng", "nh", "c", "m", "n", "p", "t"]
                        .into_iter()
                        .find(|c| rime.ends_with(c))
                        .unwrap_or("");
                    let plain = format!("{onset}{rime}");
                    let head = encode(&plain[..plain.len() - coda.len()], method, false);
                    let coda_keys = encode(&plain, method, false)[head.len()..].to_owned();
                    for (tone, key) in tones.iter().enumerate() {
                        if matches!(coda, "c" | "ch" | "p" | "t") && tone < 4 {
                            continue;
                        }
                        let keys = if tone_last {
                            format!("{head}{coda_keys}{key}")
                        } else {
                            format!("{head}{key}{coda_keys}")
                        };
                        let want = (plain.clone(), Vec::from_iter((tone != 0).then_some(tone)));
                        let got = typed(method, false, 0, &keys);
                        total += 1;
                        if split_tones(&got) != want {
                            missed.push(format!("{plain}\t{tone}\t{keys}\t{got}"));
                        }
                    }
                }
            }
            println!(
                "{name} | {order} | {total} | {} | {} | {:.2}%",
                total - missed.len(),
                missed.len(),
                100.0 * (total - missed.len()) as f64 / total as f64,
            );
            std::fs::create_dir_all("benchmarks/.corpus").unwrap();
            std::fs::write(
                format!(
                    "benchmarks/.corpus/generated-{}-{}.tsv",
                    name.to_lowercase(),
                    if tone_last { "tone-last" } else { "tone-inline" }
                ),
                missed.join("\n"),
            )
            .unwrap();
        }
    }
}

// ── English words under Telex ──────────────────────────────────────────────

#[test]
#[ignore = "measurement"]
fn english() {
    let path = std::env::var("TKEY_ENGLISH").unwrap_or_else(|_| "benchmarks/english.txt".into());
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let words: Vec<&str> = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .flat_map(str::split_whitespace)
        .filter(|w| w.bytes().all(|b| b.is_ascii_lowercase()))
        .collect();
    println!("\n{path}: {} words, each followed by a space", words.len());
    println!("restore | wrong | left Vietnamese | keys lost or moved | percent wrong");
    for (name, flags) in [("off (default)", 0), ("on", RESTORE)] {
        let mut vietnamese = 0;
        let mut other = 0;
        let mut report = Vec::new();
        for word in &words {
            let out = typed(TELEX, false, flags, &format!("{word} "));
            let out = out.trim_end();
            if out != *word {
                if out.is_ascii() {
                    other += 1;
                } else {
                    vietnamese += 1;
                }
                report.push(format!("{word}\t{out}"));
            }
        }
        println!(
            "{name} | {} | {vietnamese} | {other} | {:.2}%",
            vietnamese + other,
            100.0 * (vietnamese + other) as f64 / words.len() as f64,
        );
        std::fs::create_dir_all("benchmarks/.corpus").unwrap();
        std::fs::write(
            format!(
                "benchmarks/.corpus/english-restore-{}.tsv",
                if flags == 0 { "off" } else { "on" }
            ),
            report.join("\n"),
        )
        .unwrap();
    }
}
