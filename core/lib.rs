// SPDX-License-Identifier: GPL-2.0-or-later
pub mod game;
#[cfg(any(windows, target_os = "macos"))]
#[allow(dead_code)] // Source is compiled separately in the two native targets.
mod route;
#[cfg(any(windows, test))]
#[path = "../windows/admin_policy.rs"]
mod admin_policy;
#[cfg(any(windows, test))]
#[path = "../windows/files.rs"]
mod files;
#[cfg(any(windows, test))]
#[path = "../windows/soft.rs"]
mod soft;
#[cfg(any(windows, test))]
#[path = "../windows/trayicon.rs"]
mod trayicon;
#[cfg(any(windows, test))]
#[path = "../windows/hookwatch.rs"]
mod hookwatch;
#[cfg(any(windows, test))]
#[path = "../windows/editor.rs"]
mod editor;
#[cfg(windows)]
#[path = "../windows/text.rs"]
mod dwrite;
#[cfg(any(windows, test))]
#[path = "../windows/names.rs"]
mod names;
// Run the Win32 panel's real control layout tests on every build host.
pub mod codec;
mod method;
#[cfg(all(test, not(windows)))]
#[allow(dead_code)]
#[path = "../windows/layout.rs"]
mod windows_layout;
use engine::CAPACITY;
mod engine;
#[cfg(any(windows, target_os = "macos", test))]
mod update;
#[cfg(any(windows, test))]
mod win_package;
mod writing;
pub use engine::{set_code_point_erase, Engine, MACRO_ENTER, MACRO_SHIFT};
use std::{
    cell::{Cell, RefCell},
    ffi::{c_char, CStr},
    ptr,
};

#[derive(Clone, Copy, PartialEq)]
enum Chord {
    Idle,
    Started,
    Armed,
    Cancelled,
}

thread_local! {
    static INPUT:RefCell<Engine>=RefCell::new(Engine::default());
    static CTRL_SHIFT: Cell<Chord> = const { Cell::new(Chord::Idle) };
}

// Toggle only on the last release. Once used in another shortcut, the
// modifiers must both be released before another gesture can begin.
#[no_mangle]
pub extern "C" fn tk_ctrl_shift(ctrl: bool, shift: bool, other: bool) -> bool {
    use Chord::*;
    let state = CTRL_SHIFT.get();
    if !ctrl && !shift {
        CTRL_SHIFT.set(Idle);
        return !other && state == Armed;
    }
    CTRL_SHIFT.set(match state {
        _ if other => Cancelled,
        Cancelled => Cancelled,
        Idle if ctrl && shift => Cancelled,
        Idle => Started,
        Started if ctrl && shift => Armed,
        _ => state,
    });
    false
}
#[no_mangle]
pub extern "C" fn tk_configure(vni: bool, modern: bool, literal: bool) {
    CTRL_SHIFT.set(Chord::Idle);
    INPUT.with_borrow_mut(|e| *e = Engine::new(vni, modern, literal));
}
#[no_mangle]
pub extern "C" fn tk_reset() {
    INPUT.with_borrow_mut(Engine::reset);
}
#[no_mangle]
pub extern "C" fn tk_plain_space() -> bool {
    INPUT.with_borrow_mut(Engine::plain_space)
}

/// # Safety
/// The sample is NUL-terminated UTF-8, out has room for capacity UTF-16 units.
/// Returns the required size without writing when the buffer is too small.
#[no_mangle]
pub unsafe extern "C" fn tk_preview(
    sample: *const c_char,
    out: *mut u16,
    capacity: usize,
) -> usize {
    if sample.is_null() {
        return 0;
    }
    let text = CStr::from_ptr(sample).to_string_lossy();
    let units = INPUT.with_borrow(|engine| engine.preview(&text));
    if !out.is_null() && units.len() <= capacity {
        ptr::copy_nonoverlapping(units.as_ptr(), out, units.len());
    }
    units.len()
}

/// # Safety
/// erase points to a writable integer, out to at least CAPACITY UTF-16 units.
#[no_mangle]
pub unsafe extern "C" fn tk_key(
    code: u32,
    address: bool,
    secure: bool,
    erase: *mut i32,
    out: *mut u16,
) -> i32 {
    if erase.is_null() || out.is_null() {
        tk_reset();
        return 0;
    }
    *erase = 0;
    let Some(edit) = INPUT.with_borrow_mut(|e| e.key(code, address, secure)) else {
        return 0;
    };
    if edit.count == 0 && edit.erase == 0 {
        return -1; // TK_CONSUMED
    }
    *erase = edit.erase as i32;
    ptr::copy_nonoverlapping(edit.units.as_ptr(), out, edit.count);
    if edit.count == 0 {
        -2
    } else {
        edit.count as i32
    }
}
/// Check before asking the editor for any text.
#[no_mangle]
pub extern "C" fn tk_caret_tone(code: u32) -> bool {
    INPUT.with_borrow(|e| e.caret_tone(code).is_some())
}

/// # Safety
/// left contains len UTF-16 units before the insertion point, right is
/// the following unit or zero at EOF. out has room for TK_CARET_BUFFER
/// units. Returns the equal erase and replacement length, or zero.
#[no_mangle]
pub unsafe extern "C" fn tk_reaccent(
    code: u32,
    left: *const u16,
    len: usize,
    right: u16,
    out: *mut u16,
) -> i32 {
    if left.is_null() || out.is_null() || len == 0 || len > engine::CARET_BUFFER - 2 {
        return 0;
    }
    let units = std::slice::from_raw_parts(left, len);
    let Some(edit) = INPUT.with_borrow(|e| e.reaccent(code, units, right)) else {
        return 0;
    };
    ptr::copy_nonoverlapping(edit.units.as_ptr(), out, edit.count);
    edit.count as i32
}

// Shared by UI Automation and Accessibility. A form's URL, postal address
// or email prompt alone is not evidence of browser navigation.
pub fn address_label(name: &str) -> bool {
    let name = name.trim().to_lowercase();
    let label = name.as_str();
    matches!(
        label,
        "omnibox" | "omniboxviewviews" | "urlbar" | "urlbar-input"
            | "url bar" | "address bar" | "location bar" | "smart search field"
            | "thanh địa chỉ" | "web_browser_address_and_search_field"
    ) || [
        "address and search", "address or search", "search or enter website",
        "search or type url", "search or enter address", "thanh địa chỉ và tìm",
        "địa chỉ và tìm", "nhập địa chỉ hoặc tìm kiếm",
    ]
    .iter()
    .any(|prefix| label.starts_with(prefix))
        || (label.starts_with("search ") && label.ends_with("or type a url"))
        || (label.starts_with("tìm kiếm ") && label.ends_with("hoặc nhập một url"))
}
/// # Safety
/// label must be a null-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn tk_address_label(label: *const c_char) -> bool {
    !label.is_null() && CStr::from_ptr(label).to_str().is_ok_and(address_label)
}
// A temporary character replaces any selected inline completion. No address or
// list entry should contain it, or a new completion could follow. On Windows it
// is also a letter: PowerPoint takes "·" for the end of a word, capitalizes the
// sentence, and spends the next Backspace on undoing that.
const TEMPORARY: u16 = if cfg!(windows) { 'ŋ' as u16 } else { '·' as u16 };
// Removes the temporary character and the old suffix in one ordered batch.
pub fn sequence(address: bool, erase: usize, text: &[u16], events: &mut [u16]) -> usize {
    if erase > CAPACITY || (text.is_empty() && erase == 0) || text.len() > CAPACITY {
        return 0;
    }
    let prefix = if address && erase != 0 { 2 } else { 0 };
    let total = prefix + erase + text.len();
    if total > events.len() {
        return 0;
    }
    if prefix != 0 {
        events[0] = TEMPORARY;
        events[1] = 8;
    }
    events[prefix..prefix + erase].fill(8);
    events[prefix + erase..total].copy_from_slice(text);
    total
}
/// # Safety
/// text has count readable units and events has 2 * CAPACITY + 2 writable units, without overlap.
#[no_mangle]
pub unsafe extern "C" fn tk_sequence(
    address: bool,
    erase: i32,
    text: *const u16,
    count: i32,
    events: *mut u16,
) -> i32 {
    if text.is_null() || events.is_null() || !(0..=CAPACITY as i32).contains(&count) {
        return 0;
    }
    let mut batch = [0; 2 * CAPACITY + 2];
    let n = sequence(
        address,
        erase as usize,
        std::slice::from_raw_parts(text, count as usize),
        &mut batch,
    );
    ptr::copy_nonoverlapping(batch.as_ptr(), events, n);
    n as i32
}

#[cfg(windows)]
#[path = "../windows/app.rs"]
mod app;
/// Reset the dictionary before loading all pairs for this configuration.
#[no_mangle]
pub extern "C" fn tk_options(free: bool, expand: bool) {
    INPUT.with_borrow_mut(|e| e.options(free, expand));
}
/// # Safety
/// Both pointers refer to NUL-terminated UTF-8 strings.
#[no_mangle]
pub unsafe extern "C" fn tk_add(key: *const c_char, value: *const c_char) -> bool {
    if key.is_null() || value.is_null() {
        return false;
    }
    let (Ok(k), Ok(v)) = (CStr::from_ptr(key).to_str(), CStr::from_ptr(value).to_str()) else {
        return false;
    };
    INPUT.with_borrow_mut(|e| e.add(k, v))
}

/// Static UTF-8 TSV. The caller must not modify or release the returned data.
#[no_mangle]
pub extern "C" fn tk_dictionary() -> *const c_char {
    static TABLE: std::sync::LazyLock<std::ffi::CString> =
        std::sync::LazyLock::new(|| std::ffi::CString::new(writing::DATA).unwrap());
    TABLE.as_ptr()
}
/// # Safety
/// Key must be a NUL-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn tk_disable_rule(key: *const c_char) -> bool {
    if key.is_null() {
        return false;
    }
    let Ok(k) = CStr::from_ptr(key).to_str() else {
        return false;
    };
    INPUT.with_borrow_mut(|e| e.disable_rule(k))
}
/// # Safety
/// Both strings must be NUL-terminated. Pass false to validate without installing.
#[no_mangle]
pub unsafe extern "C" fn tk_rule(key: *const c_char, value: *const c_char, install: bool) -> bool {
    if key.is_null() || value.is_null() {
        return false;
    }
    let (Ok(k), Ok(v)) = (CStr::from_ptr(key).to_str(), CStr::from_ptr(value).to_str()) else {
        return false;
    };
    if install {
        INPUT.with_borrow_mut(|e| e.add_rule(k, v))
    } else {
        writing::valid(k, v)
    }
}

/// # Safety
/// map must point to a NUL-terminated UTF-8 keymap.
#[no_mangle]
pub unsafe extern "C" fn tk_features(
    method: usize,
    encoding: usize,
    flags: u32,
    map: *const c_char,
) -> bool {
    if map.is_null() {
        return false;
    }
    let Ok(raw) = CStr::from_ptr(map).to_str() else {
        return false;
    };
    INPUT.with_borrow_mut(|e| e.configure(method, encoding, flags, raw))
}
/// Backspace removes one code point (true) or a whole letter with its combining
/// marks (false). Only the combining Unicode encoding is affected. Defaults to
/// true on Windows and false elsewhere. Call it when the target changes.
#[no_mangle]
pub extern "C" fn tk_code_point_erase(on: bool) {
    engine::set_code_point_erase(on);
}
#[no_mangle]
pub extern "C" fn tk_suppress_expansion() {
    INPUT.with_borrow_mut(Engine::suppress_expansion)
}
/// Restore a per-application mode without rebuilding the macro dictionary.
#[no_mangle]
pub extern "C" fn tk_language_mode(english: bool, expand: bool) {
    INPUT.with_borrow_mut(|e| {
        e.english(english);
        e.set_expansion(expand);
    })
}
#[no_mangle]
pub extern "C" fn tk_english(value: bool) {
    INPUT.with_borrow_mut(|e| e.english(value))
}

/// # Safety
/// Both strings must be NUL-terminated.
#[no_mangle]
pub unsafe extern "C" fn tk_validate(key: *const c_char, value: *const c_char) -> bool {
    if key.is_null() || value.is_null() {
        return false;
    }
    let (Ok(k), Ok(v)) = (CStr::from_ptr(key).to_str(), CStr::from_ptr(value).to_str()) else {
        return false;
    };
    // A value must fit after conversion to the encoding in use, or it would be
    // accepted and then never expand.
    engine::valid_macro(k, v) && INPUT.with_borrow(|e| e.macro_fits(v))
}
/// # Safety
/// data has len readable bytes. out has cap writable bytes. SIZE_MAX indicates failure.
#[no_mangle]
pub unsafe extern "C" fn tk_convert(
    data: *const u8,
    len: usize,
    from: usize,
    to: usize,
    file: bool,
    out: *mut u8,
    cap: usize,
) -> usize {
    if len == 0 {
        return 0;
    }
    if data.is_null() || from >= codec::COUNT || to >= codec::COUNT {
        return usize::MAX;
    }
    let bytes = std::slice::from_raw_parts(data, len);
    let result = if file {
        codec::file(bytes, from, to)
    } else {
        std::str::from_utf8(bytes)
            .ok()
            .and_then(|s| codec::convert(s, from, to))
            .map(String::into_bytes)
    };
    let Some(result) = result else {
        return usize::MAX;
    };
    if !out.is_null() && cap >= result.len() {
        ptr::copy_nonoverlapping(result.as_ptr(), out, result.len());
    }
    result.len()
}

// Two short ascending / descending notes, kept alive for asynchronous playback.
fn chime(vi: bool) -> Vec<u8> {
    use std::f32::consts::PI;
    const FRAMES: u32 = 2880;
    let mut data = b"RIFF".to_vec();
    data.extend((36 + FRAMES * 2).to_le_bytes());
    data.extend(b"WAVEfmt ");
    for v in [16u32, 0x10001, 24000, 48000, 0x100002] {
        data.extend(v.to_le_bytes())
    }
    data.extend(b"data");
    data.extend((FRAMES * 2).to_le_bytes());
    for i in 0..FRAMES {
        let f = if (i >= FRAMES / 2) == vi {
            880.0
        } else {
            587.33
        };
        let t = (i % (FRAMES / 2)) as f32 / 24000.;
        let level = (PI * t / 0.06).sin().powi(2);
        data.extend(((4800. * level * (2. * PI * f * t).sin()) as i16).to_le_bytes());
    }
    data
}
static SOUNDS: std::sync::LazyLock<[Vec<u8>; 2]> =
    std::sync::LazyLock::new(|| [chime(false), chime(true)]);
/// # Safety
/// len must be a writable size_t. The sample is owned by the library.
#[no_mangle]
pub unsafe extern "C" fn tk_sound(vi: bool, len: *mut usize) -> *const u8 {
    let bytes = &SOUNDS[vi as usize];
    *len = bytes.len();
    bytes.as_ptr()
}

#[cfg(target_os = "macos")]
thread_local! {
    static ROUTER: RefCell<Option<route::Router>> = const { RefCell::new(None) };
}
#[cfg(target_os = "macos")]
#[no_mangle]
pub extern "C" fn tk_route_configure(method: usize, compatible: bool, ready: bool) {
    ROUTER.with_borrow_mut(|r| {
        if ready {
            r.get_or_insert_with(route::Router::default)
                .configure(method, compatible);
        } else {
            *r = None;
        }
    });
}
#[cfg(target_os = "macos")]
#[no_mangle]
pub extern "C" fn tk_hook_owns_input() -> bool {
    ROUTER.with_borrow(|r| r.as_ref().is_some_and(|r| r.hook(0)))
}

// The local sample editor also works without Accessibility permission.
#[cfg(target_os = "macos")]
#[no_mangle]
pub extern "C" fn tk_local_owns_input() -> bool {
    ROUTER.with_borrow(|r| {
        r.as_ref()
            .map_or_else(route::no_active_source, |r| r.hook(0))
    })
}
