// SPDX-License-Identifier: GPL-2.0-or-later
use crate::dwrite;
use crate::soft::{cut_out, gradient, hero, mix, unroll, Canvas, Shape};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::GetModuleHandleW, Registry::*},
        UI::{
            Controls::{
                Dialogs::*, DRAWITEMSTRUCT, EM_GETMARGINS, EM_SETCUEBANNER, ODS_FOCUS,
                ODS_NOFOCUSRECT, ODS_SELECTED,
            },
            Input::KeyboardAndMouse::*,
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
};
#[path = "admin.rs"]
mod admin;
#[path = "tools.rs"]
mod tools;
const EXTRA: u32 = WM_APP + 4;
const METHODS: [&str; 6] = [
    "Telex",
    "VNI",
    "Simple Telex",
    "VIQR",
    "VIQR*",
    "Tự định nghĩa",
];
const UI: &str = "Segoe UI";
// The design's type scale: logical size, weight, face and tracking in em.
const TYPE: [(i32, i32, &str, f32); 20] = [
    (14, 400, UI, 0.0),
    (16, 600, UI, 0.0),
    (32, 700, UI, -0.02),
    (20, 400, "Consolas", 0.0),
    (16, 400, "Segoe MDL2 Assets", 0.0),
    (14, 600, UI, 0.0),
    (44, 700, UI, 0.0),
    (16, 700, UI, 0.0),
    (14, 400, UI, 0.0),
    (12, 400, UI, 0.0),
    (40, 700, UI, -0.02),
    (30, 700, UI, -0.01),
    (22, 700, UI, 0.0),
    (13, 400, UI, 0.0),
    (12, 600, UI, 0.0),
    (13, 600, UI, 0.0),
    // Caption and small glyphs.
    (10, 400, "Segoe MDL2 Assets", 0.0),
    (16, 400, "Segoe UI Symbol", 0.0),
    (11, 700, UI, 0.0),
    (24, 600, UI, 0.0),
];
const ENCODINGS: [&str; 5] = ["Unicode", "Unicode tổ hợp", "TCVN3", "VNI Windows", "VIQR"];
thread_local! {
    static KEYMAP:RefCell<String>=const{RefCell::new(String::new())};
    static STATES:RefCell<std::collections::BTreeMap<String,bool>>=RefCell::new(Default::default());
    static TARGET:RefCell<String>=const{RefCell::new(String::new())};
    static DEFAULT_MODE:Cell<bool>=const{Cell::new(true)};
    static FROM:Cell<usize>=const{Cell::new(0)};
    static TO:Cell<usize>=const{Cell::new(1)};
    // Chosen fill and outline of the tray letters: E fill, E outline, V fill, V outline.
    static TRAY_COLORS:Cell<[Option<u32>;4]>=const{Cell::new([None;4])};
    // The icon the tray shows now, kept until the next one replaces it.
    static TRAY_ICON:Cell<HICON>=const{Cell::new(null_mut())};
    static TRAY_CUSTOM:Cell<[u32;16]>=const{Cell::new([0;16])};
    // The second click of a double click must not count as a single click.
    static TRAY_SECOND:Cell<bool>=const{Cell::new(false)};
    // When the last single click switched the mode, to undo it on a double click.
    static TRAY_SWITCHED:Cell<Option<u32>>=const{Cell::new(None)};
    // Set while a switch is undone, so it makes no sound.
    static SILENT:Cell<bool>=const{Cell::new(false)};
}
#[path = "gamechat.rs"]
mod gamechat;
#[path = "gamelog.rs"]
mod gamelog;
#[path = "input.rs"]
mod input;
#[path = "updater.rs"]
mod updater;
const TOGGLE: u32 = WM_APP + 2;
const UPDATE_TRAY: u32 = WM_APP + 3;
const TRAY: u32 = WM_APP + 1;

const CLASS: *const u16 = w!("tKeyPanel");
const KEY: *const u16 = w!("Software\\tKey");
#[derive(Clone, Copy, Default)]
struct Prefs {
    enabled: bool,
    compatibility: bool,
    method: usize,
    encoding: usize,
    spell: bool,
    restore: bool,
    capitalize: bool,
    autocorrect: bool,
    sound: bool,
    remember: bool,
    extended: bool,
    exact: bool,
    english_macros: bool,
    punctuation: bool,
    macro_key: usize,
    macro_copy: bool,
    modern: bool,
    literal: bool,
    completion: bool,
    hot: usize,
    free: bool,
    expand: bool,
    automatic: bool,
    preload: bool,
}

const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const COMPAT_INPUT: usize = 807;
const COPY_FEEDBACK: usize = 806;
const MACRO_KEYS: [&str; 3] = ["Space", "Enter", "Shift"];
const MODIFIERS_ONLY: u16 = 0;
const HOTKEYS: [(&str, u16, bool, bool, bool); 7] = [
    ("Ctrl + Shift + Space", VK_SPACE, true, true, false),
    ("Ctrl + Space", VK_SPACE, true, false, false),
    ("Alt + Z", VK_Z, false, false, true),
    ("Ctrl + Alt + Space", VK_SPACE, true, false, true),
    ("Ctrl + Shift + K", VK_K, true, true, false),
    ("Alt + Shift + Z", VK_Z, false, true, true),
    ("Ctrl + Shift", MODIFIERS_ONLY, true, true, false),
];
thread_local! {
    static AUTOSTART:Cell<bool>=const{Cell::new(false)};
    static ROWS:RefCell<Vec<(String,String)>>=const{RefCell::new(Vec::new())};
    // The macro row whose value was just copied.
    static COPIED:Cell<isize>=const{Cell::new(-1)};
    static RULES:RefCell<Vec<(String,String)>>=const{RefCell::new(Vec::new())};
    static PAIR_BACKUP_SAVED:Cell<bool>=const{Cell::new(false)};
    static PAIR_READ_ERROR:Cell<bool>=const{Cell::new(false)};
    static PAUSED_PAIRS:Cell<usize>=const{Cell::new(0)};
    static PAIRS:RefCell<Vec<(String,String)>>=const{RefCell::new(Vec::new())};
    // Listed applications and the mode each was given; None follows tKey.
    static PRESETS:RefCell<BTreeMap<String,AppMode>>=const{RefCell::new(BTreeMap::new())};
    static PRESETS_READ_FAILED:Cell<bool>=const{Cell::new(false)};
    // Applications without a mode that tKey has seen switch their input
    // method off and on, as a game does around its chat box.
    static DETECTED:RefCell<std::collections::BTreeSet<String>>=const{RefCell::new(std::collections::BTreeSet::new())};
    // tKey's own window is in front.
    static IN_PANEL:Cell<bool>=const{Cell::new(false)};
    static WINDOW:Cell<HWND>=const{Cell::new(null_mut())};
    static PREFS:Cell<Prefs>=Cell::new(Prefs::default());
    static DPI:Cell<i32>=const{Cell::new(96)};
    static FONTS:Cell<[HFONT;20]>=const{Cell::new([null_mut();20])};
    static TASKBAR:Cell<u32>=const{Cell::new(0)};
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn px(n: i32) -> i32 {
    scale(n, DPI.get())
}
fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: px(x),
        top: px(y),
        right: px(x + w),
        bottom: px(y + h),
    }
}
unsafe fn load_number(name: &str, fallback: u32) -> u32 {
    let mut v = 0u32;
    let rc = RegGetValueW(
        HKEY_CURRENT_USER,
        KEY,
        wide(name).as_ptr(),
        RRF_RT_REG_DWORD,
        null_mut(),
        (&mut v as *mut u32).cast(),
        &mut 4,
    );
    if rc == 0 {
        v
    } else {
        fallback
    }
}
unsafe fn load_macro_key() -> usize {
    let key = load_number("MacroKey", 0) as usize;
    if key < MACRO_KEYS.len() {
        key
    } else {
        0
    }
}
unsafe fn load(name: &str, fallback: bool) -> bool {
    load_number(name, fallback as u32) != 0
}
unsafe fn tray(cmd: u32) {
    let mut data: NOTIFYICONDATAW = zeroed();
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = WINDOW.get();
    data.uID = 1;
    data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    data.uCallbackMessage = TRAY;
    let vietnamese = PREFS.get().enabled;
    let size = GetSystemMetrics(SM_CXSMICON).clamp(16, 64) as usize;
    let (fill, edge) = tray_look(vietnamese);
    let pixels = crate::trayicon::bitmap(if vietnamese { "V" } else { "E" }, size, fill, edge);
    let drawn = crate::trayicon::icon(&pixels, size);
    // If drawing fails, fall back to the icons built into the program.
    data.hIcon = if drawn.is_null() {
        LoadImageW(
            GetModuleHandleW(null()),
            std::ptr::without_provenance(if vietnamese { 2 } else { 3 }),
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_SHARED,
        )
    } else {
        drawn
    };
    let tip = wide(if PREFS.get().enabled {
        "tKey • Tiếng Việt"
    } else {
        "tKey • Gõ nguyên văn"
    });
    let mut tooltip = [0; 128];
    tooltip[..tip.len()].copy_from_slice(&tip);
    data.szTip = tooltip;
    Shell_NotifyIconW(cmd, &data);
    // The tray keeps its own copy, so the one before this can go.
    let before = TRAY_ICON.replace(drawn);
    if !before.is_null() {
        DestroyIcon(before);
    }
}
// Whether the taskbar is light, which decides the color of its text.
unsafe fn taskbar_light() -> bool {
    let mut light = 0u32;
    RegGetValueW(
        HKEY_CURRENT_USER,
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
        w!("SystemUsesLightTheme"),
        RRF_RT_REG_DWORD,
        null_mut(),
        (&mut light as *mut u32).cast(),
        &mut 4,
    );
    light != 0
}
// Fill and outline of the letter shown for a mode, chosen or the default.
unsafe fn tray_look(vietnamese: bool) -> (u32, Option<u32>) {
    let at = if vietnamese { 2 } else { 0 };
    let [fill, edge] = [at, at + 1].map(|i| TRAY_COLORS.get()[i]);
    (
        fill.unwrap_or_else(|| crate::trayicon::default_fill(taskbar_light(), vietnamese)),
        edge,
    )
}
fn tray_colors_text(colors: [Option<u32>; 4]) -> String {
    colors
        .map(|c| c.map_or("-".to_owned(), |c| format!("{c:06x}")))
        .join(",")
}
fn tray_colors_from(text: &str) -> [Option<u32>; 4] {
    let mut colors = [None; 4];
    for (slot, part) in colors.iter_mut().zip(text.split(',')) {
        *slot = u32::from_str_radix(part, 16)
            .ok()
            .filter(|&c| c <= 0xffffff);
    }
    colors
}
// Ask for one color of the tray letters. True if the choice changed.
unsafe fn pick_tray_color(slot: usize) -> bool {
    let vietnamese = slot >= 2;
    let (fill, edge) = tray_look(vietnamese);
    let current = if slot % 2 == 0 { Some(fill) } else { edge }.unwrap_or(0xffffff);
    let mut custom = TRAY_CUSTOM.get();
    let mut dialog: CHOOSECOLORW = zeroed();
    dialog.lStructSize = size_of::<CHOOSECOLORW>() as u32;
    dialog.hwndOwner = WINDOW.get();
    dialog.rgbResult = rgb(current);
    dialog.lpCustColors = custom.as_mut_ptr();
    dialog.Flags = CC_RGBINIT | CC_FULLOPEN | CC_ANYCOLOR;
    let chosen = ChooseColorW(&mut dialog) != 0;
    TRAY_CUSTOM.set(custom);
    if !chosen {
        return false;
    }
    let mut colors = TRAY_COLORS.get();
    colors[slot] = Some(rgb(dialog.rgbResult));
    set_tray_colors(colors)
}
unsafe fn set_tray_colors(colors: [Option<u32>; 4]) -> bool {
    if !write_string(KEY, w!("TrayColors"), &tray_colors_text(colors)) {
        message("Không lưu được màu biểu tượng.");
        return false;
    }
    TRAY_COLORS.set(colors);
    tray(NIM_MODIFY);
    redraw();
    true
}
// UniKey signals a switch with the system's "Asterisk" sound (MessageBeep with
// MB_ICONASTERISK, the SystemAsterisk event), for either direction, so it follows the user's sound scheme.
unsafe fn play(_vi: bool) {
    use windows_sys::Win32::Media::Audio::*;
    PlaySoundW(
        w!("SystemAsterisk"),
        null_mut(),
        SND_ALIAS | SND_ASYNC | SND_NODEFAULT,
    );
}
fn method_count() -> usize {
    if KEYMAP.with_borrow(String::is_empty) {
        5
    } else {
        6
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum AppMode {
    Language(bool),
    Follow,
    Game(u8),
}
impl AppMode {
    fn language(self) -> Option<bool> {
        match self {
            Self::Follow => None,
            Self::Language(vi) => Some(vi),
            Self::Game(_) => Some(true),
        }
    }
    fn value(self) -> serde_json::Value {
        use serde_json::Value;
        match self {
            Self::Follow => Value::Null,
            Self::Language(vi) => Value::Bool(vi),
            Self::Game(crate::game::AUTO) => "game-auto".into(),
            Self::Game(crate::game::ENTER) => "game-enter".into(),
            Self::Game(_) => "game-t".into(),
        }
    }
    fn read(value: serde_json::Value) -> Self {
        match value {
            serde_json::Value::Bool(vi) => Self::Language(vi),
            serde_json::Value::String(tag) => match tag.as_str() {
                "game-auto" => Self::Game(crate::game::AUTO),
                "game-enter" => Self::Game(crate::game::ENTER),
                "game-t" => Self::Game(crate::game::T),
                _ => Self::Follow,
            },
            _ => Self::Follow,
        }
    }
}
/// Whether tKey has seen this application switch its input method like a game.
fn detected(name: &str) -> bool {
    DETECTED.with_borrow(|names| names.contains(name))
}
/// Keep the name for later runs. It is not shown in the list of applications:
/// a mode chosen there for the same name takes its place.
unsafe fn remember_game(name: &str) {
    const LIMIT: usize = 128;
    let added = DETECTED.with_borrow_mut(|names| {
        names.len() < LIMIT && !name.contains('\n') && names.insert(name.to_owned())
    });
    if added {
        let all = DETECTED.with_borrow(|names| names.iter().cloned().collect::<Vec<_>>().join("\n"));
        write_string(KEY, w!("DetectedGames"), &all);
    }
}
/// Drop a name that turned out to be an ordinary application. False when it
/// was not there.
unsafe fn forget_game(name: &str) -> bool {
    let removed = DETECTED.with_borrow_mut(|names| names.remove(name));
    if removed {
        let all = DETECTED.with_borrow(|names| names.iter().cloned().collect::<Vec<_>>().join("\n"));
        write_string(KEY, w!("DetectedGames"), &all);
    }
    removed
}
unsafe fn load_detected() {
    DETECTED.replace(
        read_string(KEY, w!("DetectedGames"))
            .lines()
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect(),
    );
}
fn preset(name: &str) -> Option<bool> {
    PRESETS.with_borrow(|apps| apps.get(name).copied().and_then(AppMode::language))
}
unsafe fn activate(name: String) {
    let mut p = PREFS.get();
    // Another window of the same application keeps a mode switched by hand.
    if !name.is_empty() && TARGET.with_borrow(|target| *target == name) {
        return;
    }
    let next = preset(&name).unwrap_or_else(|| {
        if p.remember && !name.is_empty() {
            STATES
                .with_borrow(|m| m.get(&name).copied())
                .unwrap_or(DEFAULT_MODE.get())
        } else {
            DEFAULT_MODE.get()
        }
    });
    TARGET.replace(name);
    if next != p.enabled {
        p.enabled = next;
        PREFS.set(p);
        input::configure_route(p);
        crate::INPUT.with_borrow_mut(|e| {
            e.english(!next);
            e.set_expansion(p.expand && (next || p.english_macros))
        });
        PostMessageW(WINDOW.get(), UPDATE_TRAY, 1, 0);
    }
}
unsafe fn select_mode(vi: bool) {
    let mut p = PREFS.get();
    let name = TARGET.with_borrow(Clone::clone);
    if preset(&name).is_some() {
        // In an application with its own mode, a switch lasts for this visit.
    } else if p.remember && !name.is_empty() {
        STATES.with_borrow_mut(|states| {
            states.insert(name, vi);
        });
        let json = STATES.with_borrow(|states| serde_json::to_string(states).unwrap());
        if !write_string(KEY, w!("AppModes"), &json) {
            message("Không lưu được chế độ theo ứng dụng.")
        }
        // A choice made in tKey's own window is also the new default.
        if IN_PANEL.get() {
            DEFAULT_MODE.set(vi)
        }
    } else {
        DEFAULT_MODE.set(vi)
    }
    p.enabled = vi;
    apply(p);
}
unsafe fn select_option(id: usize, labels: &[&str], current: usize) -> Option<usize> {
    let entries: Vec<Entry> = labels
        .iter()
        .map(|name| Entry::Item(name.to_string()))
        .collect();
    dropdown(id, &entries, Some(current))
}
unsafe fn apply(p: Prefs) {
    let old = PREFS.replace(p);
    input::configure_route(p);
    if old.enabled != p.enabled && p.sound && old.sound && !SILENT.get() {
        play(p.enabled)
    }
    if old.method != p.method && SAMPLE.get() {
        show_sample();
    }
    crate::tk_configure(false, p.modern, p.literal);
    crate::tk_options(p.free, p.expand && (p.enabled || p.english_macros));
    let flags = p.restore as u32
        | (!p.spell as u32) << 1
        | (!p.enabled as u32) << 2
        | (p.exact as u32) << 3
        | (p.punctuation as u32) << 4
        | (p.capitalize as u32) << 5
        | (p.autocorrect as u32) << 6
        | (p.macro_key as u32) << 7;
    KEYMAP.with_borrow(|map| {
        crate::INPUT.with_borrow_mut(|e| e.configure(p.method, p.encoding, flags, map))
    });
    if old.remember != p.remember {
        input::refresh_target()
    }
    write_string(KEY, w!("Method"), &p.method.to_string());
    write_string(KEY, w!("Encoding"), &p.encoding.to_string());
    RULES.with_borrow(|rules| {
        crate::INPUT.with_borrow_mut(|e| {
            for (k, v) in rules {
                if v.is_empty() {
                    e.disable_rule(k);
                } else {
                    e.add_rule(k, v);
                }
            }
        })
    });
    PAIRS.with_borrow(|pairs| {
        crate::INPUT.with_borrow_mut(|e| {
            let mut paused = 0;
            for (k, v) in pairs {
                if !e.add(k, v) {
                    paused += 1;
                }
            }
            PAUSED_PAIRS.set(paused);
        })
    });
    for (name, value) in [
        ("CompatibilityInput", p.compatibility as u32),
        ("Enabled", DEFAULT_MODE.get() as u32),
        ("UpdateCheck", p.automatic as u32),
        ("UpdateDownload", p.preload as u32),
        ("Sound", p.sound as u32),
        ("Remember", p.remember as u32),
        ("Spell", p.spell as u32),
        ("Capitalize", p.capitalize as u32),
        ("Autocorrect", p.autocorrect as u32),
        ("Restore", p.restore as u32),
        ("Extended", p.extended as u32),
        ("Exact", p.exact as u32),
        ("MacrosInEnglish", p.english_macros as u32),
        ("Punctuation", p.punctuation as u32),
        ("MacroKey", p.macro_key as u32),
        ("MacroCopy", p.macro_copy as u32),
        ("Modern", p.modern as u32),
        ("Literal", p.literal as u32),
        ("Completion", p.completion as u32),
        ("Hot", p.hot as u32),
        ("Free", p.free as u32),
        ("Expand", p.expand as u32),
    ] {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            KEY,
            wide(name).as_ptr(),
            REG_DWORD,
            (&value as *const u32).cast(),
            4,
        );
    }
    let label = format!("Phím gõ tắt {}", MACRO_KEYS[p.macro_key]);
    SetWindowTextW(child(MACRO_KEY), wide(&label).as_ptr());
    if old.macro_copy != p.macro_copy {
        show_pairs();
    }
    if old.encoding != p.encoding {
        refresh_pairs();
    }
    tray(NIM_MODIFY);
    show_methods();
    redraw();
}
unsafe fn show(hwnd: HWND) {
    ShowWindow(hwnd, SW_RESTORE);
    SetForegroundWindow(hwnd);
    if hwnd == WINDOW.get() {
        focus_page();
    }
}
unsafe fn action(id: usize) {
    let hwnd = WINDOW.get();
    let mut p = PREFS.get();
    match id {
        ADMIN => return admin::change(true, false),
        QUIT if admin::pending() => return message("Hãy chờ Windows hoàn tất yêu cầu đổi quyền."),
        CHECK_UPDATE => return updater::check(true),
        AUTO_CHECK | PRELOAD => {
            let (name, value) = if id == AUTO_CHECK {
                ("UpdateCheck", !p.automatic)
            } else {
                ("UpdateDownload", !p.preload)
            };
            let dword = value as u32;
            if RegSetKeyValueW(
                HKEY_CURRENT_USER,
                KEY,
                wide(name).as_ptr(),
                REG_DWORD,
                (&dword as *const u32).cast(),
                4,
            ) != 0
            {
                return message("Không lưu được tuỳ chọn cập nhật.");
            }
            if id == AUTO_CHECK {
                p.automatic = value;
            } else {
                p.preload = value;
            }
            PREFS.set(p);
            redraw();
            return;
        }
        MODE => return select_mode(!p.enabled),
        COMPAT_INPUT => p.compatibility = !p.compatibility,
        METHOD_ROW..=LAST_METHOD_ROW => p.method = id - METHOD_ROW,
        ENCODING_ROW..=LAST_ENCODING_ROW => p.encoding = id - ENCODING_ROW,
        SOURCE | DEST => {
            let (labels, current) = match id {
                SOURCE => (&ENCODINGS[..], FROM.get()),
                _ => (&ENCODINGS[..], TO.get()),
            };
            let Some(i) = select_option(id, labels, current) else {
                return;
            };
            p = PREFS.get();
            match id {
                SOURCE => FROM.set(i),
                _ => TO.set(i),
            }
        }
        MAP => return tools::load_text(true),
        SPELL => p.spell = !p.spell,
        CAPITALIZE => p.capitalize = !p.capitalize,
        AUTOCORRECT => p.autocorrect = !p.autocorrect,
        DELETE_RULE | SAVE_RULE | RESET_RULE | ENABLE_RULE => {
            let mut rules = RULES.with_borrow(Clone::clone);
            let selected = selected_rule().map(|(key, _)| key);
            if id == SAVE_RULE {
                let key = text(TYPO).trim().to_lowercase();
                let value = text(FIX).trim().to_owned();
                if key.is_empty() {
                    SetFocus(child(TYPO));
                    return message("Hãy nhập từ cần sửa vào ô Khi gõ.");
                }
                if value.is_empty() {
                    SetFocus(child(FIX));
                    return message("Hãy nhập nội dung vào ô Thay bằng.");
                }
                if !crate::writing::valid(&key, &value) {
                    return message("Nhập một hoặc hai từ, mỗi từ tối đa 32 chữ cái. Nội dung thay thế phải khác và dài tối đa 64 ký tự.");
                }
                if let Some(old) = selected.filter(|k| *k != key) {
                    if builtin(&old).is_some() {
                        return message("Để đổi từ gốc, hãy tắt mục có sẵn và tạo quy tắc mới.");
                    }
                    if builtin(&key).is_some() || rules.iter().any(|(k, _)| k == &key) {
                        return message("Đã có quy tắc cho từ này.");
                    }
                    rules.retain(|(k, _)| k != &old);
                }
                rules.retain(|(k, _)| k != &key);
                if builtin(&key) != Some(value.as_str()) {
                    rules.push((key, value))
                }
                p.autocorrect = true;
            } else if id == RESET_RULE {
                if !rules.iter().any(|(k, _)| builtin(k).is_some()) {
                    return message("Từ điển có sẵn đang ở mặc định.");
                }
                if MessageBoxW(
                    hwnd,
                    w!("Khôi phục toàn bộ từ điển có sẵn về mặc định? Quy tắc riêng của bạn được giữ nguyên."),
                    w!("tKey"),
                    MB_YESNO | MB_ICONQUESTION,
                ) != IDYES
                {
                    return;
                }
                rules.retain(|(k, _)| builtin(k).is_none());
            } else {
                let Some(key) = selected else {
                    return message("Chọn một mục trong danh sách trước.");
                };
                let built = builtin(&key).is_some();
                if id == ENABLE_RULE && !built {
                    return message("Chỉ có thể khôi phục mục có sẵn.");
                }
                rules.retain(|(k, _)| k != &key);
                if built && id == DELETE_RULE {
                    rules.push((key, String::new()));
                }
            }
            rules.sort();
            let data = serde_json::to_string(&rules).unwrap();
            if !write_string(KEY, w!("CorrectionRules"), &data) {
                return message("Không lưu được quy tắc chính tả.");
            }
            RULES.replace(rules);
            sync_rules();
            clear_rule(id == SAVE_RULE);
        }
        RESTORE => p.restore = !p.restore,
        SOUND => p.sound = !p.sound,
        REMEMBER => p.remember = !p.remember,
        FORGET => {
            STATES.with_borrow_mut(|m| m.clear());
            write_string(KEY, w!("AppModes"), "{}");
            input::refresh_target();
            return;
        }
        EXTENDED => p.extended = !p.extended,
        CASE => p.exact = !p.exact,
        EN_MACRO => p.english_macros = !p.english_macros,
        PUNCT => p.punctuation = !p.punctuation,
        MACRO_COPY => p.macro_copy = !p.macro_copy,
        MACRO_KEY => {
            let Some(choice) = select_option(MACRO_KEY, &MACRO_KEYS, p.macro_key) else {
                return;
            };
            p = PREFS.get();
            p.macro_key = choice;
        }
        COPY_PAIR => {
            if !p.macro_copy {
                return;
            }
            let index = SendMessageW(child(LIST), LB_GETCURSEL, 0, 0) as usize;
            let Some(value) = PAIRS.with_borrow(|items| items.get(index).map(|v| v.1.clone()))
            else {
                return message("Chọn một mục gõ tắt để sao chép.");
            };
            if tools::copy_pair(&value).is_none() {
                return message("Không thể sao chép. Hãy thử lại.");
            }
            if SetTimer(hwnd, COPY_FEEDBACK, 1500, None) != 0 {
                COPIED.set(index as isize);
                InvalidateRect(child(LIST), null(), 0);
            }
            return;
        }
        IMPORT => return tools::load_text(false),
        EXPORT => return tools::export(),
        CLIP | CONVERT if FROM.get() == TO.get() => return message("Chọn hai bảng mã khác nhau."),
        CONVERT => return tools::file(),
        CLIP => {
            if tools::clipboard().is_none() {
                return message(
                    "Không chuyển được văn bản. Kiểm tra bảng mã nguồn và các ký tự ngoài bảng mã đích. Clipboard được giữ nguyên.",
                );
            }
            MessageBoxW(
                hwnd,
                w!("Đã chuyển văn bản trong clipboard."),
                w!("tKey"),
                MB_ICONINFORMATION,
            );
            return;
        }
        LOCATION => p.literal = !p.literal,
        COMPLETION => p.completion = !p.completion,
        MODERN => p.modern = !p.modern,
        NAV..=LAST_NAV => return go(id - NAV),
        METHOD_LINK => return go(1),
        MACRO_LINK => return go(2),
        APPS_LINK => return go(3),
        ALL_KEYS => return go(4),
        CONVERT_OPEN => return change_view(TAB.get(), true),
        DIALOG_CLOSE => return change_view(TAB.get(), false),
        TAB_MACRO => return change_view(0, false),
        TAB_FIX => return change_view(1, false),
        VI | EN => return select_mode(id == VI),
        TRAY_FILL..=TRAY_EDGE_LAST => {
            // E fill, E outline, V fill, V outline.
            let slot = if id < TRAY_EDGE {
                (id - TRAY_FILL) * 2
            } else {
                (id - TRAY_EDGE) * 2 + 1
            };
            pick_tray_color(slot);
            return;
        }
        TRAY_RESET..=TRAY_RESET_LAST => {
            let mut colors = TRAY_COLORS.get();
            let at = (id - TRAY_RESET) * 2;
            colors[at] = None;
            colors[at + 1] = None;
            set_tray_colors(colors);
            return;
        }
        TRAY_VIEW..=TRAY_VIEW_LAST => return,
        AUTO..=DARK => {
            let theme = id - AUTO;
            if !write_string(KEY, w!("Theme"), &theme.to_string()) {
                return message("Không lưu được giao diện.");
            }
            THEME.set(theme);
            return update_theme();
        }
        SAMPLE_BUTTON => {
            if SAMPLE.get() {
                SetWindowTextW(child(EDIT), w!(""));
            } else {
                show_sample();
            }
            SetFocus(child(EDIT));
            return;
        }
        LICENSES | FOLDER => {
            if let Ok(path) = std::env::current_exe() {
                if let Some(folder) = path.parent() {
                    let path = if id == LICENSES {
                        folder.join("Licenses")
                    } else {
                        folder.to_owned()
                    };
                    if !path.is_dir()
                        || ShellExecuteW(
                            hwnd,
                            w!("open"),
                            wide(&path.to_string_lossy()).as_ptr(),
                            null(),
                            null(),
                            SW_SHOW,
                        ) as isize
                            <= 32
                    {
                        message("Không mở được thư mục. Hãy giải nén đầy đủ gói tKey.");
                    }
                }
            }
            return;
        }
        EXCLUSIONS => return edit_exclusions(),
        HOTKEY => {
            let names = HOTKEYS.map(|hot| hot.0);
            let Some(choice) = select_option(HOTKEY, &names, p.hot) else {
                return;
            };
            // The list runs a nested message loop. Preserve any mode changes.
            p = PREFS.get();
            p.hot = choice;
            SetWindowTextW(child(HOTKEY), wide(HOTKEYS[p.hot].0).as_ptr());
        }
        LOGIN => toggle_login(),
        FREE => p.free = !p.free,
        EXPAND => p.expand = !p.expand,
        ADD => {
            let mut key = text(ABBR).trim().to_string();
            if !p.exact {
                key.make_ascii_lowercase()
            }
            let val = text(VALUE);
            if !crate::engine::valid_macro(&key, &val) {
                return message(
                    "Mã tối đa 64 chữ cái A–Z, số và dấu cách. Nội dung tối đa 255 đơn vị UTF-16.",
                );
            }
            let units = crate::engine::macro_units(&val, p.encoding);
            if !crate::engine::valid_macro_for(&key, &val, p.encoding) {
                return message(&format!(
                    "Nội dung dài {units} đơn vị UTF-16 khi viết bằng bảng mã {}, tối đa 255. Hãy rút ngắn hoặc đổi bảng mã.",
                    ENCODINGS[p.encoding]
                ));
            }
            let mut items = PAIRS.with_borrow(Clone::clone);
            items.retain(|(k, _)| k != &key);
            items.push((key, val));
            items.sort();
            if !commit_pairs(items) {
                return;
            }
            p.expand = true;
        }
        REMOVE => {
            let selected = SendMessageW(child(LIST), LB_GETCURSEL, 0, 0) as usize;
            let mut items = PAIRS.with_borrow(Clone::clone);
            if selected >= items.len() {
                return;
            }
            items.remove(selected);
            if !commit_pairs(items) {
                return;
            }
            SetFocus(child(ABBR));
        }
        OPEN => return show(hwnd),
        HIDE => {
            ShowWindow(hwnd, SW_HIDE);
            return;
        }
        MINIMIZE => {
            ShowWindow(hwnd, SW_MINIMIZE);
            return;
        }
        QUIT if updater::INSTALLING.get() => return message("Vui lòng chờ tKey cập nhật xong."),
        QUIT => {
            DestroyWindow(hwnd);
            return;
        }
        _ => return,
    }
    apply(p);
}

unsafe fn child(id: usize) -> HWND {
    GetDlgItem(WINDOW.get(), id as i32)
}
unsafe fn message(body: &str) {
    MessageBoxW(
        WINDOW.get(),
        wide(body).as_ptr(),
        w!("tKey"),
        MB_ICONWARNING,
    );
}
unsafe fn text(id: usize) -> String {
    let handle = child(id);
    let mut buf = vec![0; GetWindowTextLengthW(handle) as usize + 1];
    let len = GetWindowTextW(handle, buf.as_mut_ptr(), buf.len() as i32);
    String::from_utf16_lossy(&buf[..len as usize])
}
unsafe fn read_string(subkey: *const u16, name: *const u16) -> String {
    read_checked(subkey, name, 1024 * 1024)
        .ok()
        .flatten()
        .unwrap_or_default()
}

// A missing value is normal on first launch. Never mistake a failed read
// for an empty list that can safely be overwritten.
unsafe fn read_checked(
    subkey: *const u16,
    name: *const u16,
    limit: u32,
) -> Result<Option<String>, ()> {
    let mut size = 0;
    let status = RegGetValueW(
        HKEY_CURRENT_USER,
        subkey,
        name,
        RRF_RT_REG_SZ,
        null_mut(),
        null_mut(),
        &mut size,
    );
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(());
    }
    crate::files::read_reg_sz(size, limit, |buf| {
        let mut bytes = std::mem::size_of_val(buf) as u32;
        let status = RegGetValueW(
            HKEY_CURRENT_USER,
            subkey,
            name,
            RRF_RT_REG_SZ,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut bytes,
        );
        if status == ERROR_SUCCESS {
            Ok(bytes)
        } else {
            Err(())
        }
    })
    .map(Some)
}
unsafe fn write_string(subkey: *const u16, name: *const u16, value: &str) -> bool {
    let data = wide(value);
    RegSetKeyValueW(
        HKEY_CURRENT_USER,
        subkey,
        name,
        REG_SZ,
        data.as_ptr().cast(),
        (data.len() * 2) as u32,
    ) == 0
}
unsafe fn toggle_login() {
    let on = !AUTOSTART.get();
    let ok = if on {
        let Ok(path) = std::env::current_exe() else {
            return message("Không tìm thấy tKey.exe.");
        };
        write_string(RUN, w!("tKey"), &format!("\"{}\" --login", path.display()))
    } else {
        RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("tKey")) == 0
    };
    if ok {
        AUTOSTART.set(on);
    } else {
        message("Windows không cho phép cập nhật mục khởi động.");
    }
}

unsafe fn choose_executable() -> Option<String> {
    let mut path = vec![0u16; 32768];
    let mut picker: OPENFILENAMEW = zeroed();
    picker.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    picker.hwndOwner = WINDOW.get();
    picker.lpstrTitle = w!("Chọn ứng dụng");
    picker.lpstrFilter = w!("Ứng dụng (*.exe)\0*.exe\0");
    picker.lpstrFile = path.as_mut_ptr();
    picker.nMaxFile = path.len() as u32;
    picker.Flags = OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER;
    if GetOpenFileNameW(&mut picker) == 0 {
        return None;
    }
    let end = path.iter().position(|&c| c == 0)?;
    let name = String::from_utf16_lossy(&path[picker.nFileOffset as usize..end]).to_lowercase();
    if !name.ends_with(".exe") || name == "tkey.exe" {
        message("Hãy chọn tệp .exe của ứng dụng khác.");
        return None;
    }
    Some(name)
}

unsafe extern "system" fn collect_apps(hwnd: HWND, data: LPARAM) -> BOOL {
    if IsWindowVisible(hwnd) != 0 && hwnd != WINDOW.get() && GetWindow(hwnd, GW_OWNER).is_null() {
        if let Some(name) = input::executable(hwnd) {
            if name.ends_with(".exe") && name != "tkey.exe" {
                (*(data as *mut Vec<String>)).push(name);
            }
        }
    }
    1
}

unsafe fn edit_exclusions() {
    let mut apps = PRESETS.with_borrow(Clone::clone);
    let names: Vec<String> = apps.keys().cloned().collect();
    let mut running = Vec::<String>::new();
    EnumWindows(Some(collect_apps), &mut running as *mut _ as LPARAM);
    running.sort();
    running.dedup();
    running.retain(|app| !apps.contains_key(app));
    let mut entries = vec![Entry::Item("Chọn tệp .exe…".to_owned())];
    for (listed, title) in [
        (&names, "Trong danh sách · Chọn để gỡ"),
        (&running, "Đang chạy · Chọn để thêm"),
    ] {
        if listed.is_empty() {
            continue;
        }
        entries.push(Entry::Separator);
        entries.push(Entry::Header(title));
        entries.extend(listed.iter().map(|name| Entry::Item(name.clone())));
    }
    let Some(choice) = dropdown(EXCLUSIONS, &entries, None) else {
        return;
    };
    let name = match &entries[choice] {
        _ if choice == 0 => match choose_executable() {
            Some(name) if !apps.contains_key(&name) => name,
            _ => return,
        },
        Entry::Item(name) => name.clone(),
        _ => return,
    };
    if apps.remove(&name).is_none() {
        // An application is usually added to differ from the rest.
        let mode = if name.eq_ignore_ascii_case("League of Legends.exe") {
            AppMode::Game(crate::game::ENTER)
        } else {
            AppMode::Language(!DEFAULT_MODE.get())
        };
        apps.insert(name, mode);
    }
    save_presets(apps);
}
unsafe fn write_presets(apps: &BTreeMap<String, AppMode>) -> bool {
    // Older versions read the plain list: give them the applications set to
    // English, which they leave alone.
    let english: Vec<&str> = apps
        .iter()
        .filter(|(_, mode)| matches!(mode, AppMode::Language(false) | AppMode::Game(_)))
        .map(|(name, _)| name.as_str())
        .collect();
    let allow_only = 0u32;
    RegSetKeyValueW(
        HKEY_CURRENT_USER,
        KEY,
        w!("AllowOnly"),
        REG_DWORD,
        (&allow_only as *const u32).cast(),
        4,
    );
    // Keep AppPresets readable by previous versions. They fall back to
    // English in games. Ignore orphaned overrides after an older build edits the list.
    let values: BTreeMap<_, _> = apps
        .iter()
        .map(|(key, mode)| {
            (
                key,
                if matches!(mode, AppMode::Game(_)) {
                    serde_json::Value::Bool(false)
                } else {
                    mode.value()
                },
            )
        })
        .collect();
    let games: BTreeMap<_, _> = apps
        .iter()
        .filter(|(_, m)| matches!(m, AppMode::Game(_)))
        .map(|(name, mode)| (name, mode.value()))
        .collect();
    write_string(KEY, w!("ExcludedApps"), &english.join("\n"))
        && write_string(
            KEY,
            w!("GameModes"),
            &serde_json::to_string(&games).unwrap(),
        )
        && write_string(
            KEY,
            w!("AppPresets"),
            &serde_json::to_string(&values).unwrap(),
        )
}
unsafe fn load_presets() {
    type Data = BTreeMap<String, serde_json::Value>;
    let read_map = |name| -> Result<Option<Data>, ()> {
        read_checked(KEY, name, 1024 * 1024)?
            .map(|data| serde_json::from_str(&data).map_err(|_| ()))
            .transpose()
    };
    let (Ok(apps), Ok(games)) = (read_map(w!("AppPresets")), read_map(w!("GameModes"))) else {
        PRESETS_READ_FAILED.set(true);
        return;
    };
    // A valid JSON object can still contain unsupported or damaged
    // values. Do not rewrite those as Follow or silently prune games.
    if apps
        .as_ref()
        .is_some_and(|map| map.values().any(|v| AppMode::read(v.clone()).value() != *v))
        || games.as_ref().is_some_and(|map| {
            map.values()
                .any(|v| !matches!(AppMode::read(v.clone()), AppMode::Game(_)))
        })
        || (apps.is_none() && games.as_ref().is_some_and(|map| !map.is_empty()))
    {
        PRESETS_READ_FAILED.set(true);
        return;
    }
    PRESETS_READ_FAILED.set(false);
    if let Some(apps) = apps {
        let mut games = games.unwrap_or_default();
        // A previous version can remove or change a game entry. Prune
        // overrides only when the legacy list proves they no longer apply.
        let before = games.len();
        games.retain(|key, value| {
            apps.get(key).and_then(|v| v.as_bool()) == Some(false)
                && matches!(AppMode::read(value.clone()), AppMode::Game(_))
        });
        if before != games.len() {
            write_string(
                KEY,
                w!("GameModes"),
                &serde_json::to_string(&games).unwrap(),
            );
        }
        PRESETS.replace(
            apps.into_iter()
                .map(|(key, value)| {
                    let mode = AppMode::read(games.remove(&key).unwrap_or(value));
                    (key, mode)
                })
                .collect(),
        );
        return;
    }
    // A list from before each application had its own mode: it was either the
    // only place Vietnamese worked, or the places it did not.
    let allow_only = load("AllowOnly", false);
    let Ok(legacy) = read_checked(KEY, w!("ExcludedApps"), 1024 * 1024) else {
        PRESETS_READ_FAILED.set(true);
        return;
    };
    let apps: BTreeMap<String, AppMode> = legacy
        .unwrap_or_default()
        .lines()
        .filter(|line| !line.is_empty())
        .map(|name| (name.to_lowercase(), AppMode::Language(allow_only)))
        .collect();
    if apps.is_empty() {
        return;
    }
    if allow_only {
        DEFAULT_MODE.set(false);
    }
    write_presets(&apps);
    PRESETS.replace(apps);
}
unsafe fn save_presets(apps: BTreeMap<String, AppMode>) {
    if PRESETS_READ_FAILED.get() {
        return message(
            "Không đọc được cấu hình ứng dụng. Hãy kiểm tra dữ liệu và mở lại tKey trước khi lưu.",
        );
    }
    if !write_presets(&apps) {
        return message("Không lưu được danh sách ứng dụng.");
    }
    PRESETS.replace(apps);
    // The application returned to takes its setting afresh.
    TARGET.replace(String::new());
    input::refresh_target();
    sync_apps();
    redraw();
}
unsafe fn remove_app(index: usize) {
    let mut apps = PRESETS.with_borrow(Clone::clone);
    let Some(name) = apps.keys().nth(index).cloned() else {
        return;
    };
    apps.remove(&name);
    let list = child(APP_LIST);
    let top = SendMessageW(list, LB_GETTOPINDEX, 0, 0);
    save_presets(apps);
    SendMessageW(list, LB_SETTOPINDEX, top as usize, 0);
}
unsafe fn set_preset(index: usize, mode: AppMode) {
    let mut apps = PRESETS.with_borrow(Clone::clone);
    match apps.values_mut().nth(index) {
        Some(slot) if *slot != mode => *slot = mode,
        _ => return,
    }
    let list = child(APP_LIST);
    let top = SendMessageW(list, LB_GETTOPINDEX, 0, 0);
    save_presets(apps);
    SendMessageW(list, LB_SETCURSEL, index, 0);
    SendMessageW(list, LB_SETTOPINDEX, top as usize, 0);
}
unsafe fn clear_rule(focus: bool) {
    SendMessageW(child(RULE_LIST), LB_SETCURSEL, usize::MAX, 0);
    SetWindowTextW(child(TYPO), w!(""));
    SetWindowTextW(child(FIX), w!(""));
    if focus {
        SetFocus(child(TYPO));
    }
    SetWindowTextW(child(SAVE_RULE), w!("Thêm quy tắc"));
}
fn builtin(key: &str) -> Option<&'static str> {
    crate::writing::DATA
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .find_map(|(k, v)| (k == key).then_some(v))
}
unsafe fn selected_rule() -> Option<(String, String)> {
    let i = SendMessageW(child(RULE_LIST), LB_GETCURSEL, 0, 0) as usize;
    ROWS.with_borrow(|rows| rows.get(i).cloned())
}
unsafe fn sync_rules() {
    let list = child(RULE_LIST);
    SendMessageW(list, WM_SETREDRAW, 0, 0);
    SendMessageW(list, LB_RESETCONTENT, 0, 0);
    let query = fold(text(RULE_SEARCH).trim());
    let mut rows = Vec::new();
    let mut add = |key: &str, value: &str, original: &str, kind: &str| {
        let line = format!("{key}   →   {value}      ·   {kind}");
        if query.is_empty() || fold(&line).contains(&query) || fold(original).contains(&query) {
            SendMessageW(list, LB_ADDSTRING, 0, wide(&line).as_ptr() as isize);
            rows.push((key.to_owned(), value.to_owned()));
        }
    };
    let rules = RULES.with_borrow(Clone::clone);
    for (k, v) in &rules {
        if builtin(k).is_none() {
            add(k, v, "", "Riêng");
        }
    }
    for (k, original) in crate::writing::DATA
        .lines()
        .filter_map(|s| s.split_once('\t'))
    {
        match rules.iter().find(|(key, _)| key == k) {
            Some((_, v)) if v.is_empty() => add(k, original, original, "Đã tắt"),
            Some((_, v)) => add(k, v, original, "Đã sửa"),
            None => add(k, original, original, "Có sẵn"),
        }
    }
    ROWS.replace(rows);
    SendMessageW(list, WM_SETREDRAW, 1, 0);
    if view() != FIX_VIEW {
        ShowWindow(list, SW_HIDE);
    }
    InvalidateRect(list, null(), 1);
}
unsafe fn show_pairs() {
    let visible = view() == 2 && PAIRS.with_borrow(|items| !items.is_empty());
    ShowWindow(child(LIST), if visible { SW_SHOW } else { SW_HIDE });
    InvalidateRect(child(LIST), null(), 0);
}

unsafe fn commit_pairs(next: Vec<(String, String)>) -> bool {
    if PAIR_READ_ERROR.get() && !PAIR_BACKUP_SAVED.get() {
        message("Không thể ghi đè. Hãy dùng Xuất để sao lưu bản gốc trước.");
        return false;
    }
    if PAIR_READ_ERROR.get() && MessageBoxW(
        WINDOW.get(),
        w!("Thay toàn bộ danh sách gõ tắt cũ bằng danh sách mới? Có thể khôi phục từ tệp đã xuất."),
        w!("tKey"), MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
    ) != IDYES {
        return false;
    }
    if let Err(error) = crate::files::save_pairs(&next, |s| write_string(KEY, w!("Pairs"), s)) {
        message(error);
        return false;
    }
    PAIR_READ_ERROR.set(false);
    PAIR_BACKUP_SAVED.set(false);
    PAIRS.replace(next);
    refresh_pairs();
    SetWindowTextW(child(ABBR), w!(""));
    SetWindowTextW(child(VALUE), w!(""));
    true
}

unsafe fn refresh_pairs() {
    let list = child(LIST);
    SendMessageW(list, LB_RESETCONTENT, 0, 0);
    for (k, v) in PAIRS.with_borrow(Clone::clone) {
        let paused = if crate::engine::valid_macro_for(&k, &v, PREFS.get().encoding) {
            ""
        } else {
            "[Tạm ngừng] "
        };
        SendMessageW(
            list,
            LB_ADDSTRING,
            0,
            wide(&format!("{paused}{k}   →   {v}")).as_ptr() as isize,
        );
    }
    show_pairs();
}

const fn rgb(hex: u32) -> u32 {
    ((hex & 255) << 16) | (hex & 0xff00) | (hex >> 16)
}
const WHITE: u32 = 0xffffff;
unsafe fn label(dc: HDC, mut r: RECT, text: &str, font: usize, color: u32, align: u32) {
    let (size, weight, face, tracking) = TYPE[font];
    let style = dwrite::Style {
        face,
        size: px(size).max(10) as f32,
        weight,
        tracking,
    };
    let side = match align {
        DT_CENTER => dwrite::Align::Center,
        DT_RIGHT => dwrite::Align::Right,
        _ => dwrite::Align::Left,
    };
    let bounds = [r.left, r.top, r.right, r.bottom];
    if dwrite::draw(dc, bounds, text, &style, color, side) {
        return;
    }
    let old = SelectObject(dc, FONTS.get()[font]);
    SetBkMode(dc, TRANSPARENT as i32);
    SetTextColor(dc, color);
    DrawTextW(
        dc,
        wide(text).as_ptr(),
        -1,
        &mut r,
        align | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS,
    );
    SelectObject(dc, old);
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    if msg != 0 && msg == TASKBAR.get() {
        tray(NIM_ADD);
        return 0;
    }
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(hwnd, &mut ps);
            // A composited window is asked to paint even while it sits hidden in
            // the tray; skipping that keeps the canvases from being built.
            if IsWindowVisible(hwnd) != 0 {
                let mut bounds: RECT = zeroed();
                GetClientRect(hwnd, &mut bounds);
                let buffer = CreateCompatibleDC(dc);
                let bitmap = CreateCompatibleBitmap(dc, bounds.right, bounds.bottom);
                if buffer.is_null() || bitmap.is_null() {
                    paint(dc);
                } else {
                    let old = SelectObject(buffer, bitmap);
                    paint(buffer);
                    BitBlt(dc, 0, 0, bounds.right, bounds.bottom, buffer, 0, 0, SRCCOPY);
                    SelectObject(buffer, old);
                }
                DeleteObject(bitmap);
                DeleteDC(buffer);
            }
            EndPaint(hwnd, &ps);
        }
        // The panel paints every pixel; erasing first would only flash.
        WM_ERASEBKGND => return 1,
        WM_MOVE => arrive(),
        WM_SHOWWINDOW if wp == 0 => {
            arrive();
            release_canvases();
            return DefWindowProcW(hwnd, msg, wp, lp);
        }
        WM_SIZE if wp == SIZE_MINIMIZED as usize => release_canvases(),
        WM_CTLCOLORBTN => return GetStockObject(NULL_BRUSH) as isize,
        // Keep the frame and its shadow but drop the system caption.
        WM_NCCALCSIZE if wp != 0 => {
            let sizes = &mut *(lp as *mut NCCALCSIZE_PARAMS);
            let top = sizes.rgrc[0].top;
            DefWindowProcW(hwnd, msg, wp, lp);
            sizes.rgrc[0].top = top;
        }
        WM_NCHITTEST => {
            let hit = DefWindowProcW(hwnd, msg, wp, lp);
            let mut point = POINT {
                x: lp as i16 as i32,
                y: (lp >> 16) as i16 as i32,
            };
            ScreenToClient(hwnd, &mut point);
            if hit == HTCLIENT as isize && point.y < px(TITLE) {
                return HTCAPTION as isize;
            }
            return hit;
        }
        WM_DRAWITEM if lp != 0 => {
            draw(&*(lp as *const DRAWITEMSTRUCT));
            return 1;
        }
        // The lists draw the card behind themselves.
        WM_CTLCOLORLISTBOX => {
            SetBkMode(wp as HDC, TRANSPARENT as i32);
            return GetStockObject(NULL_BRUSH) as isize;
        }
        WM_CTLCOLOREDIT => {
            let bg = field_color(GetDlgCtrlID(lp as HWND) as usize);
            SetTextColor(wp as HDC, palette().ink);
            SetBkColor(wp as HDC, bg);
            SetDCBrushColor(wp as HDC, bg);
            return GetStockObject(DC_BRUSH) as isize;
        }
        WM_SETTINGCHANGE | WM_THEMECHANGED if !WINDOW.get().is_null() => {
            update_theme();
            // The taskbar's colors may have changed with the theme.
            tray(NIM_MODIFY);
        }
        WM_COMMAND => {
            let id = wp & 65535;
            let event = (wp >> 16) as u32;
            if id == RULE_SEARCH && event == EN_CHANGE {
                sync_rules();
                SetWindowTextW(child(TYPO), w!(""));
                SetWindowTextW(child(FIX), w!(""));
                SetWindowTextW(child(SAVE_RULE), w!("Thêm quy tắc"));
                return 0;
            }
            if id == SEARCH && event == EN_CHANGE {
                filter_nav();
                return 0;
            }
            if id == EDIT && event == EN_CHANGE {
                if SAMPLE.replace(false) {
                    SetWindowTextW(child(SAMPLE_BUTTON), w!("Dùng ví dụ"));
                }
                InvalidateRect(hwnd, &rect(690, 470, 390, 90), 0);
                InvalidateRect(child(SAMPLE_BUTTON), null(), 0);
                return 0;
            }
            if (matches!(id, EDIT | ABBR | VALUE | TYPO | FIX | RULE_SEARCH | SEARCH)
                && matches!(event, EN_SETFOCUS | EN_KILLFOCUS))
                || (id == LIST && matches!(event, LBN_SETFOCUS | LBN_KILLFOCUS))
            {
                crate::tk_reset();
                redraw();
            } else if id == RULE_LIST && event == LBN_SELCHANGE {
                if let Some((k, v)) = selected_rule() {
                    SetWindowTextW(child(SAVE_RULE), w!("Lưu quy tắc"));
                    SetWindowTextW(child(TYPO), wide(&k).as_ptr());
                    SetWindowTextW(child(FIX), wide(&v).as_ptr());
                }
            } else if id == LIST && event == LBN_SELCHANGE {
                let index = SendMessageW(child(LIST), LB_GETCURSEL, 0, 0) as usize;
                if let Some((k, v)) = PAIRS.with_borrow(|p| p.get(index).cloned()) {
                    SetWindowTextW(child(ABBR), wide(&k).as_ptr());
                    SetWindowTextW(child(VALUE), wide(&v).as_ptr());
                }
            } else if event == 0 {
                action(id);
            }
        }
        WM_TIMER if wp == COPY_FEEDBACK => {
            KillTimer(hwnd, COPY_FEEDBACK);
            COPIED.set(-1);
            InvalidateRect(child(LIST), null(), 0);
        }
        WM_INPUT => {
            input::keyboard_activity();
            return DefWindowProcW(hwnd, msg, wp, lp);
        }
        WM_TIMER if wp == input::WATCHDOG => input::watchdog(),
        WM_TIMER if wp == input::UNSEEN => input::unseen(),
        WM_TIMER if wp == input::AHEAD => input::step_ahead(),
        WM_TIMER if wp == input::RECOVER_EDIT => input::recover_edit(),
        WM_TIMER if wp == MOTION => move_frame(),
        WM_TIMER if wp == FADE => fade_frame(),
        WM_TIMER if wp == admin::POLL => admin::poll(),
        WM_TIMER if wp == updater::DAILY => updater::check(false),
        WM_TIMER if wp == updater::POLL => updater::poll(),
        _ if input::resumed(msg, wp) => {
            input::request_rehook();
            return 1;
        }
        TOGGLE => action(MODE),
        gamechat::OPEN | gamechat::CLOSED => input::game_sync(wp as u32, lp as HWND, msg == gamechat::OPEN),
        gamechat::QUIET => input::game_quiet(wp as u32, lp as HWND),
        gamechat::SWITCHES_ON | gamechat::SWITCHES_OFF => {
            input::game_learned(wp as u32, lp as HWND, msg == gamechat::SWITCHES_ON)
        }
        gamechat::TEXT_FIELD => input::game_text_field(wp as u32, lp as HWND),
        UPDATE_TRAY => {
            if wp == 1 && PREFS.get().sound {
                play(PREFS.get().enabled)
            }
            tray(NIM_MODIFY);
            redraw();
        }
        EXTRA => {
            let mut p = PREFS.get();
            match wp {
                0 => p.method = (p.method + 1) % method_count(),
                1 => p.encoding = (p.encoding + 1) % ENCODINGS.len(),
                _ => {
                    go(1);
                    change_view(0, true);
                    show(hwnd);
                    return 0;
                }
            }
            apply(p);
        }
        TRAY => {
            // Click once to switch E and V; click twice to open the settings.
            match lp as u32 {
                WM_LBUTTONUP if TRAY_SECOND.replace(false) => {}
                // Switch at once so there is no wait; a double click undoes it.
                WM_LBUTTONUP => {
                    TRAY_SWITCHED.set(Some(GetMessageTime() as u32));
                    action(MODE);
                }
                WM_LBUTTONDBLCLK => {
                    let quick = TRAY_SWITCHED.take().is_some_and(|at| {
                        (GetMessageTime() as u32).wrapping_sub(at) <= GetDoubleClickTime()
                    });
                    if quick {
                        SILENT.set(true);
                        action(MODE);
                        SILENT.set(false);
                    }
                    TRAY_SECOND.set(true);
                    show(hwnd);
                }
                _ => {}
            }
            if lp as u32 == WM_RBUTTONUP {
                let menu = CreatePopupMenu();
                let mut pos: POINT = zeroed();
                GetCursorPos(&mut pos);
                for (id, label) in [
                    (OPEN, "Mở tKey"),
                    (
                        MODE,
                        if PREFS.get().enabled {
                            "Tắt tiếng Việt"
                        } else {
                            "Bật tiếng Việt"
                        },
                    ),
                    (COMPAT_INPUT, "Luôn dùng bộ gõ tương thích"),
                    (QUIT, "Thoát tKey"),
                ] {
                    let checked = id == COMPAT_INPUT && PREFS.get().compatibility;
                    AppendMenuW(
                        menu,
                        if checked { MF_CHECKED } else { MF_STRING },
                        id,
                        wide(label).as_ptr(),
                    );
                }
                SetForegroundWindow(hwnd);
                let choice = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_RIGHTBUTTON,
                    pos.x,
                    pos.y,
                    0,
                    hwnd,
                    null(),
                );
                DestroyMenu(menu);
                action(choice as usize);
            }
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
        }
        WM_DESTROY => {
            tray(NIM_DELETE);
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}
unsafe fn control(id: usize, class: *const u16, name: &str, kind: u32, r: RECT) {
    let style = WS_TABSTOP | WS_CHILD | kind;
    let handle = CreateWindowExW(
        0,
        class,
        wide(name).as_ptr(),
        style,
        r.left,
        r.top,
        r.right - r.left,
        r.bottom - r.top,
        WINDOW.get(),
        id as HMENU,
        GetModuleHandleW(null()),
        null(),
    );
    SendMessageW(
        handle,
        WM_SETFONT,
        FONTS.get()[match id {
            EDIT => 3,
            SEARCH => 13,
            _ => 0,
        }] as usize,
        1,
    );
}
// Removing the caption changes the frame, so size the window again around the
// client area and keep it centred.
unsafe fn fit_client(hwnd: HWND, width: i32, height: i32) {
    let flags = SWP_NOZORDER | SWP_NOACTIVATE;
    SetWindowPos(
        hwnd,
        null_mut(),
        0,
        0,
        0,
        0,
        flags | SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED,
    );
    let (mut outer, mut inner, mut work): (RECT, RECT, RECT) = (zeroed(), zeroed(), zeroed());
    GetWindowRect(hwnd, &mut outer);
    GetClientRect(hwnd, &mut inner);
    SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut work as *mut RECT).cast(), 0);
    let wide = px(WIDTH) + (outer.right - outer.left) - inner.right;
    let tall = px(HEIGHT) + (outer.bottom - outer.top) - inner.bottom;
    debug_assert!(wide <= width && tall <= height);
    SetWindowPos(
        hwnd,
        null_mut(),
        work.left + (work.right - work.left - wide) / 2,
        work.top + (work.bottom - work.top - tall) / 2,
        wide,
        tall,
        flags,
    );
}
unsafe fn setup(mut p: Prefs) {
    TRAY_COLORS.set(tray_colors_from(&read_string(KEY, w!("TrayColors"))));
    THEME.set(
        read_string(KEY, w!("Theme"))
            .parse::<usize>()
            .unwrap_or(0)
            .min(2),
    );
    setup_panel();
    let mut rules: Vec<(String, String)> =
        serde_json::from_str(&read_string(KEY, w!("CorrectionRules"))).unwrap_or_default();
    rules.retain(|(k, v)| crate::writing::valid(k, v) || v.is_empty() && builtin(k).is_some());
    RULES.replace(rules);
    sync_rules();
    let dict = match read_checked(KEY, w!("Pairs"), crate::files::PAIR_BYTES) {
        Ok(value) => value.unwrap_or_default(),
        Err(()) => {
            PAIR_READ_ERROR.set(true);
            message("Không đọc được danh sách gõ tắt hoặc dữ liệu vượt 1 MiB. Đã chặn ghi đè. Dùng Xuất để sao lưu bản gốc.");
            String::new()
        }
    };
    PAIRS.with_borrow_mut(|items| {
        for line in dict.lines() {
            if let Some((k, v)) = line.split_once('\t') {
                items.push((k.to_owned(), v.to_owned()));
            }
        }
    });
    refresh_pairs();
    let default = DEFAULT_MODE.get();
    load_presets();
    load_detected();
    if default != DEFAULT_MODE.get() {
        p.enabled = DEFAULT_MODE.get();
    }
    AUTOSTART.set(!read_string(RUN, w!("tKey")).is_empty());
    sync_apps();
    tray(NIM_ADD);
    apply(p);
    show_sample();
    go(0);
    update_theme();
}
unsafe fn wait_for_previous() -> bool {
    for _ in 0..150 {
        if FindWindowW(CLASS, null()).is_null() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    false
}

#[no_mangle]
pub unsafe extern "system" fn WinMain(
    instance: HINSTANCE,
    _: HINSTANCE,
    _: *mut u8,
    _: i32,
) -> i32 {
    let login = std::env::args_os().any(|arg| arg == "--login");
    let Ok(switched) = admin::initialize() else {
        return 1;
    };
    if std::env::args_os().any(|arg| arg == "--after-update") {
        wait_for_previous();
    }
    let other = FindWindowW(CLASS, null());
    if !other.is_null() {
        show(other);
        return 0;
    }
    TASKBAR.set(RegisterWindowMessageW(w!("TaskbarCreated")));
    let screen = GetDC(null_mut());
    let mut work = rect(
        0,
        0,
        GetSystemMetrics(SM_CXSCREEN),
        GetSystemMetrics(SM_CYSCREEN),
    );
    SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut work as *mut RECT).cast(), 0);
    let fit = ((work.right - work.left - 32) * 96 / WIDTH)
        .min((work.bottom - work.top - 64) * 96 / HEIGHT);
    DPI.set(
        GetDeviceCaps(screen, LOGPIXELSX as i32)
            .max(96)
            .min(fit.max(60)),
    );
    ReleaseDC(null_mut(), screen);
    FONTS.set(TYPE.map(|(size, weight, face, _)| {
        CreateFontW(
            -px(size).max(10),
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET.into(),
            0,
            0,
            CLEARTYPE_QUALITY.into(),
            0,
            wide(face).as_ptr(),
        )
    }));
    let mut wc: WNDCLASSW = zeroed();
    wc.hInstance = instance;
    wc.lpszClassName = CLASS;
    wc.lpfnWndProc = Some(proc);
    wc.hIcon = LoadIconW(instance, std::ptr::without_provenance(1));
    wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    if RegisterClassW(&wc) == 0 {
        return 1;
    }
    let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let mut r = rect(0, 0, WIDTH, HEIGHT);
    AdjustWindowRect(&mut r, style, 0);
    let (width, height) = (r.right - r.left, r.bottom - r.top);
    let hwnd = CreateWindowExW(
        // Children paint off screen with their parent, so pages change at once.
        WS_EX_COMPOSITED,
        CLASS,
        w!("tKey — Bộ gõ Việt / Anh"),
        style,
        work.left + (work.right - work.left - width) / 2,
        work.top + (work.bottom - work.top - height) / 2,
        width,
        height,
        null_mut(),
        null_mut(),
        instance,
        null(),
    );
    if hwnd.is_null() {
        return 1;
    }
    WINDOW.set(hwnd);
    fit_client(hwnd, width, height);
    let hot = load_number("Hot", 0);
    let macro_key = load_macro_key();
    let map = read_string(KEY, w!("Keymap"));
    if crate::method::Method::parse(&map).is_some() {
        KEYMAP.replace(map);
    }
    STATES.replace(serde_json::from_str(&read_string(KEY, w!("AppModes"))).unwrap_or_default());
    DEFAULT_MODE.set(load("Enabled", true));
    setup(Prefs {
        enabled: load("Enabled", true),
        compatibility: load("CompatibilityInput", false),
        modern: load("Modern", false),
        method: read_string(KEY, w!("Method"))
            .parse::<usize>()
            .ok()
            .filter(|&n| n < method_count())
            .unwrap_or(load("VNI", false) as usize),
        encoding: read_string(KEY, w!("Encoding"))
            .parse::<usize>()
            .unwrap_or(0)
            .min(4),
        sound: load("Sound", true),
        remember: load("Remember", false),
        spell: load("Spell", true),
        capitalize: load("Capitalize", false),
        autocorrect: load("Autocorrect", false),
        restore: load("Restore", false),
        extended: load("Extended", false),
        exact: load("Exact", false),
        english_macros: load("MacrosInEnglish", true),
        punctuation: load("Punctuation", false),
        macro_key,
        macro_copy: load("MacroCopy", false),
        literal: load("Literal", false),
        completion: load("Completion", false),
        hot: (hot as usize).min(HOTKEYS.len() - 1),
        free: load("Free", true),
        expand: load("Expand", false),
        automatic: load("UpdateCheck", true),
        preload: load("UpdateDownload", true),
    });
    let Some(mut hooks) = input::Hooks::install(instance) else {
        message("Không thể đăng ký bộ gõ. Hãy mở lại tKey.");
        DestroyWindow(hwnd);
        return 1;
    };
    if switched && !login {
        go(3);
    }
    if !login {
        show(hwnd);
    }
    if !switched {
        admin::change(false, login);
    }
    SetTimer(hwnd, updater::DAILY, 1800000, None);
    // Wakes the loop so a hook flagged as slow is renewed within seconds.
    if SetTimer(hwnd, input::WATCHDOG, input::WATCHDOG_MS, None) != 0 {
        input::watch_keyboard(hwnd, true);
    }
    updater::check(false);
    let mut msg: MSG = zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        if input::take_rehook() && !hooks.renew(instance) {
            // Windows refused one hook. Try again at the next tick.
            input::request_rehook();
        }
        if input::take_ahead() {
            hooks.ahead(instance);
        }
        if msg.message == WM_KEYDOWN
            && GetForegroundWindow() == hwnd
            && panel_key(msg.wParam as u16)
        {
            continue;
        }
        if IsDialogMessageW(hwnd, &msg) == 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    for f in FONTS.get() {
        DeleteObject(f);
    }
    0
}

include!("layout.rs");
include!("panel.rs");
include!("lists.rs");
include!("menu.rs");
include!("motion.rs");
