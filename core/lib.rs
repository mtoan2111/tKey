// SPDX-License-Identifier: GPL-2.0-or-later
mod engine;
#[cfg(any(windows, target_os = "macos", test))]
mod update;
#[cfg(any(windows, test))]
mod win_package;
pub use engine::Engine;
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
/// erase points to a writable integer, out to at least 64 UTF-16 units.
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
    if edit.count == 0 {
        return -1; // TK_CONSUMED
    }
    *erase = edit.erase as i32;
    ptr::copy_nonoverlapping(edit.units.as_ptr(), out, edit.count);
    edit.count as i32
}
pub fn address_label(name: &str) -> bool {
    let name = name.to_lowercase();
    matches!(name.as_str(), "url" | "address" | "địa chỉ")
        || [
            "omnibox",
            "urlbar",
            "url bar",
            "address bar",
            "address and search",
            "address or search",
            "location bar",
            "search or enter website",
            "search or type url",
            "or type a url",
            "or enter address",
            "smart search field",
            "addressfield",
            "thanh địa chỉ",
            "địa chỉ và tìm",
            "nhập địa chỉ",
            "nhập url",
            "hoặc nhập một url",
        ]
        .iter()
        .any(|part| name.contains(part))
}
/// # Safety
/// label must be a null-terminated UTF-8 string.
#[no_mangle]
pub unsafe extern "C" fn tk_address_label(label: *const c_char) -> bool {
    !label.is_null() && CStr::from_ptr(label).to_str().is_ok_and(address_label)
}
// A temporary separator replaces any selected inline browser completion.
// Remove it and the superseded suffix in the same ordered batch.
pub fn sequence(address: bool, erase: usize, text: &[u16], events: &mut [u16]) -> usize {
    if erase > 64 || text.is_empty() || text.len() > 64 {
        return 0;
    }
    let prefix = if address && erase != 0 { 2 } else { 0 };
    let total = prefix + erase + text.len();
    if total > events.len() {
        return 0;
    }
    if prefix != 0 {
        events[0] = 0xb7;
        events[1] = 8;
    }
    events[prefix..prefix + erase].fill(8);
    events[prefix + erase..total].copy_from_slice(text);
    total
}
/// # Safety
/// text has count readable units and events has 130 writable units, without overlap.
#[no_mangle]
pub unsafe extern "C" fn tk_sequence(
    address: bool,
    erase: i32,
    text: *const u16,
    count: i32,
    events: *mut u16,
) -> i32 {
    if text.is_null() || events.is_null() || !(1..=64).contains(&count) {
        return 0;
    }
    let mut batch = [0; 130];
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
