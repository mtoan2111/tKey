// SPDX-License-Identifier: GPL-2.0-or-later
//! Optional diagnostics for Game Mode. They are off unless the file
//! `%LOCALAPPDATA%\tKey\game.log` already exists when a game window is first
//! focused; tKey then appends to it. Only these are recorded: the game's
//! executable name, Enter, Esc, T and mouse-button events with tKey's belief
//! about the chat, and a short read of what Windows reports about the focused
//! window after each of them. Typed letters are never written.
//!
//! Games draw their own chat box, so tKey infers when it is open from the keys.
//! This log shows whether a signal such as the input-method state or the caret
//! tells the truth, so the inference can be checked against the real game.
use super::*;
use std::{
    io::Write,
    sync::{
        atomic::{AtomicBool, Ordering::*},
        mpsc, OnceLock,
    },
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::Input::Ime::ImmGetDefaultIMEWnd;

static ON: AtomicBool = AtomicBool::new(false);
static TX: OnceLock<Option<mpsc::SyncSender<Item>>> = OnceLock::new();
static START: OnceLock<Instant> = OnceLock::new();

enum Item {
    Line(u128, String),
    Probe(u128, usize, &'static str),
}

pub fn enabled() -> bool {
    ON.load(Relaxed)
}

/// Called when a window that has a Game preset takes the focus.
pub fn start() {
    TX.get_or_init(|| {
        let dir = std::env::var_os("LOCALAPPDATA").map(|p| std::path::PathBuf::from(p).join("tKey"))?;
        let path = dir.join("game.log");
        if !path.is_file() {
            return None;
        }
        let mut file = std::fs::OpenOptions::new().append(true).open(&path).ok()?;
        let _ = START.set(Instant::now());
        let (tx, rx) = mpsc::sync_channel::<Item>(256);
        std::thread::Builder::new()
            .name("tkey-gamelog".into())
            .spawn(move || {
                let _ = writeln!(file, "--- tKey game log started");
                for item in rx {
                    let text = match item {
                        Item::Line(at, text) => format!("{at:>8} ms  {text}"),
                        Item::Probe(at, hwnd, label) => {
                            // Let the game react to the key before looking.
                            std::thread::sleep(Duration::from_millis(40));
                            let first = unsafe { read(hwnd) };
                            std::thread::sleep(Duration::from_millis(360));
                            let later = unsafe { read(hwnd) };
                            format!("{at:>8} ms  probe after {label}: +40ms [{first}] +400ms [{later}]")
                        }
                    };
                    if writeln!(file, "{text}").is_err() {
                        break;
                    }
                    let _ = file.flush();
                }
            })
            .ok()?;
        ON.store(true, Relaxed);
        Some(tx)
    });
}

fn now() -> u128 {
    START.get().map_or(0, |start| start.elapsed().as_millis())
}

pub fn note(text: String) {
    if enabled() {
        if let Some(Some(tx)) = TX.get() {
            let _ = tx.try_send(Item::Line(now(), text));
        }
    }
}

/// Ask for a read of the focused window shortly after a key or click.
pub fn probe(hwnd: HWND, label: &'static str) {
    if enabled() {
        if let Some(Some(tx)) = TX.get() {
            let _ = tx.try_send(Item::Probe(now(), hwnd as usize, label));
        }
    }
}

static LAST_MOUSE: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);

/// A click, at most one record every two seconds so that spamming the mouse
/// in a game neither floods the file nor delays the other records.
pub fn mouse(msg: u32, chat: bool, hwnd: HWND) {
    let mut last = LAST_MOUSE.lock().unwrap_or_else(|e| e.into_inner());
    if last.is_some_and(|at| at.elapsed() < Duration::from_secs(2)) {
        return;
    }
    *last = Some(Instant::now());
    drop(last);
    let button = match msg {
        WM_LBUTTONDOWN => "left",
        WM_RBUTTONDOWN => "right",
        _ => "middle",
    };
    note(format!("mouse {button} down chat={chat}"));
    probe(hwnd, "mouse");
}

const IMC_GETCONVERSIONMODE: usize = 1;
const IMC_GETOPENSTATUS: usize = 5;
const WM_IME_CONTROL: u32 = 0x283;

unsafe fn ask(window: HWND, what: usize) -> String {
    let mut answer = 0usize;
    let sent = SendMessageTimeoutW(window, WM_IME_CONTROL, what, 0, SMTO_ABORTIFHUNG, 20, &mut answer);
    if sent == 0 {
        "-".into()
    } else {
        answer.to_string()
    }
}

/// Runs on the logging thread, never in the keyboard hook.
unsafe fn read(hwnd: usize) -> String {
    let window = hwnd as HWND;
    let thread = GetWindowThreadProcessId(window, null_mut());
    let mut info: GUITHREADINFO = zeroed();
    info.cbSize = size_of::<GUITHREADINFO>() as u32;
    let got = GetGUIThreadInfo(thread, &mut info);
    let ime = ImmGetDefaultIMEWnd(window);
    let (open, mode) = if ime.is_null() {
        ("noime".to_string(), "noime".to_string())
    } else {
        (ask(ime, IMC_GETOPENSTATUS), ask(ime, IMC_GETCONVERSIONMODE))
    };
    let mut cursor: CURSORINFO = zeroed();
    cursor.cbSize = size_of::<CURSORINFO>() as u32;
    let shown = GetCursorInfo(&mut cursor) != 0 && cursor.flags & CURSOR_SHOWING != 0;
    format!(
        "fg={} gui={} flags={:#x} focus={:#x} caret={:#x} caretrect={}x{} ime_open={open} ime_mode={mode} cursor={} foreground_now={}",
        if GetForegroundWindow() == window { "same" } else { "other" },
        got,
        info.flags,
        info.hwndFocus as usize,
        info.hwndCaret as usize,
        info.rcCaret.right - info.rcCaret.left,
        info.rcCaret.bottom - info.rcCaret.top,
        if shown { "shown" } else { "hidden" },
        GetForegroundWindow() == window,
    )
}
