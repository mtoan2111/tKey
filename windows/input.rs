// SPDX-License-Identifier: GPL-2.0-or-later
use super::*;
use std::{
    sync::{
        atomic::{AtomicUsize, Ordering::*},
        mpsc, Mutex, OnceLock,
    },
    time::{Duration, Instant},
};
use windows::Win32::{
    System::Com::*,
    UI::Accessibility::{CUIAutomation, IUIAutomation},
};
use windows_sys::Win32::{
    System::Threading::*,
    UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK},
};

const TAG: usize = 0x744b6579;
const PASSWORD: usize = 1;
const UNKNOWN: usize = 3;
const ADDRESS: usize = 2;
// One word stores the focus generation and the classification in its low bits.
// Late responses from UI Automation cannot overwrite a newer focus.
static FIELD: AtomicUsize = AtomicUsize::new(UNKNOWN);
static NOTIFY: OnceLock<mpsc::SyncSender<()>> = OnceLock::new();
// Shared by the hook thread and the UI Automation thread. Never hold the lock
// across a system call.
static NAMES: Mutex<crate::names::NameCache> = Mutex::new(crate::names::NameCache::new());
// Windows drops a low-level hook without notice when its callback runs past
// LowLevelHooksTimeout, and some resume paths lose it as well. A slow callback
// or a resume asks the message loop to install both hooks again.
const SLOW_HOOK: Duration = Duration::from_millis(100);
const POWER_BROADCAST: u32 = 0x218;
const RESUME_SUSPEND: usize = 7;
const RESUME_AUTOMATIC: usize = 18;
pub(super) const WATCHDOG: usize = 803;
pub(super) const WATCHDOG_MS: u32 = 5000;
thread_local! {
    static REHOOK:Cell<bool>=const {Cell::new(false)};
    static PREVIOUS:Cell<HWND>=const {Cell::new(null_mut())};
    static SHORTCUT:Cell<bool>=const {Cell::new(false)};
    static BROWSER:Cell<bool>=const {Cell::new(false)};
    static EXTRA_KEYS:Cell<u16>=const{Cell::new(0)};
    static HOT:Cell<bool>=const {Cell::new(false)};
}

pub(super) unsafe fn executable(hwnd: HWND) -> Option<String> {
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    let window = hwnd as usize;
    let cached = NAMES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(window, pid);
    if cached.is_some() {
        return cached;
    }
    let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if handle.is_null() {
        return None;
    }
    let mut buf = [0; 1024];
    let mut n = buf.len() as u32;
    let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut n);
    CloseHandle(handle);
    if ok == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(&buf[..n as usize]);
    let name = path.rsplit('\\').next()?.to_lowercase();
    if pid != 0 {
        NAMES
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .put(window, pid, &name);
    }
    Some(name)
}

fn browser(name: &str) -> bool {
    matches!(
        name,
        "chrome.exe"
            | "msedge.exe"
            | "firefox.exe"
            | "brave.exe"
            | "browser.exe"
            | "opera.exe"
            | "vivaldi.exe"
            | "arc.exe"
            | "zen.exe"
    )
}

// The taskbar and its overflow flyout, where the tray icon is reached from.
unsafe fn taskbar(hwnd: HWND) -> bool {
    let mut class = [0; 64];
    let size = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
    matches!(
        String::from_utf16_lossy(&class[..size.max(0) as usize]).as_str(),
        "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "NotifyIconOverflowWindow"
            | "TopLevelWindowForOverflowXamlIsland"
    )
}

unsafe fn classify(hwnd: HWND) {
    let panel = hwnd == WINDOW.get();
    // Reaching for the tray menu is not a change of application: a choice made
    // there belongs to the one in use. The menu brings the hidden window forward.
    if (panel && IsWindowVisible(hwnd) == 0) || taskbar(hwnd) {
        return;
    }
    IN_PANEL.set(panel);
    let name = executable(hwnd).unwrap_or_default();
    BROWSER.set(browser(&name));
    if !panel {
        return activate(name);
    }
    // tKey's window shows and changes the mode remembered for the app just
    // left, so choosing it there reaches that app.
    let keep = PREFS.get().remember
        && TARGET.with_borrow(|target| !target.is_empty() && preset(target).is_none());
    if !keep {
        activate(String::new());
    }
}

pub(super) unsafe fn refresh_target() {
    let hwnd = GetForegroundWindow();
    PREVIOUS.set(hwnd);
    classify(hwnd);
    reset(false);
}

fn observe(rx: mpsc::Receiver<()>) {
    // UIA providers can block. Do not run COM queries on the hook thread or read field values.
    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        if let Ok(client) =
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        {
            while rx.recv().is_ok() {
                let stamp = FIELD.load(Acquire);
                let hwnd = GetForegroundWindow();
                let mut kind = UNKNOWN;
                if let Ok(field) = client.GetFocusedElement() {
                    kind = match field.CurrentIsPassword() {
                        Ok(value) if value.as_bool() => PASSWORD,
                        Ok(_) => 0,
                        Err(_) => UNKNOWN,
                    };
                    if kind == 0
                        && executable(hwnd).is_some_and(|name| browser(&name))
                        && [
                            field.CurrentAutomationId(),
                            field.CurrentClassName(),
                            field.CurrentName(),
                        ]
                        .into_iter()
                        .flatten()
                        .any(|s| crate::address_label(&s.to_string()))
                    {
                        kind = ADDRESS;
                    }
                }
                if GetForegroundWindow() == hwnd {
                    let _ = FIELD.compare_exchange(stamp, (stamp & !3) | kind, AcqRel, Acquire);
                }
            }
        }
        CoUninitialize();
    }
}
fn reset(keep: bool) {
    crate::tk_ctrl_shift(false, false, true);
    crate::tk_reset();
    if !keep {
        SHORTCUT.set(false);
    }
    FIELD
        .try_update(AcqRel, Acquire, |v| {
            Some((v.wrapping_add(4) & !3) | UNKNOWN)
        })
        .ok();
    if let Some(tx) = NOTIFY.get() {
        let _ = tx.try_send(());
    }
}
unsafe extern "system" fn focus(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
    let active = GetForegroundWindow();
    let same = PREVIOUS.replace(active) == active;
    if !same {
        classify(active);
    }
    reset(same);
}
unsafe extern "system" fn click(code: i32, msg: usize, data: isize) -> isize {
    if code == 0 && matches!(msg as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) {
        reset(false);
    }
    CallNextHookEx(null_mut(), code, msg, data)
}
unsafe fn down(vk: u16) -> bool {
    GetAsyncKeyState(vk as i32) < 0
}

// WH_KEYBOARD_LL runs before Windows updates GetAsyncKeyState. Account for
// the key in this event and for the opposite side still being held.
unsafe fn ctrl_shift(vk: u16, up: bool) -> bool {
    let side = |left, right, either| match vk {
        k if k == left => !up || down(right),
        k if k == right => !up || down(left),
        k if k == either => !up,
        _ => down(either),
    };
    let modifier = matches!(
        vk,
        VK_LCONTROL | VK_RCONTROL | VK_CONTROL | VK_LSHIFT | VK_RSHIFT | VK_SHIFT
    );
    if up && !modifier {
        return false;
    }
    let other = !modifier || down(VK_MENU) || down(VK_LWIN) || down(VK_RWIN);
    crate::tk_ctrl_shift(
        side(VK_LCONTROL, VK_RCONTROL, VK_CONTROL),
        side(VK_LSHIFT, VK_RSHIFT, VK_SHIFT),
        other,
    )
}

unsafe fn process(event: &KBDLLHOOKSTRUCT, up: bool) -> bool {
    if event.dwExtraInfo == TAG {
        return false;
    }
    if event.flags & LLKHF_INJECTED != 0 {
        crate::tk_ctrl_shift(false, false, true);
        crate::tk_reset();
        return false;
    }
    let vk = event.vkCode as u16;
    let (_, hot, control, shift, option) = HOTKEYS[PREFS.get().hot];
    if (VK_F5..=VK_F10).contains(&vk) {
        let bit = 1 << (vk - VK_F5);
        if EXTRA_KEYS.get() & bit != 0 {
            if up {
                EXTRA_KEYS.set(EXTRA_KEYS.get() & !bit)
            }
            return true;
        }
    }
    if vk == hot && up && HOT.replace(false) {
        return true;
    }
    if up && hot != MODIFIERS_ONLY {
        return false;
    }
    let active = GetForegroundWindow();
    if PREVIOUS.replace(active) != active {
        classify(active);
        reset(false);
    }
    if active.is_null() {
        return false;
    }
    if hot == MODIFIERS_ONLY && ctrl_shift(vk, up) {
        PostMessageW(WINDOW.get(), TOGGLE, 0, 0);
    }
    if up || matches!(vk, VK_LSHIFT | VK_RSHIFT | VK_SHIFT | VK_CAPITAL) {
        return false;
    }
    let ctrl = down(VK_CONTROL);
    let alt = down(VK_MENU);
    if hot != MODIFIERS_ONLY
        && vk == hot
        && ctrl == control
        && alt == option
        && down(VK_SHIFT) == shift
        && !down(VK_LWIN)
        && !down(VK_RWIN)
    {
        if !HOT.replace(true) {
            PostMessageW(WINDOW.get(), TOGGLE, 0, 0);
        }
        return true;
    }
    let prefs = PREFS.get();
    let extra = prefs.extended
        && !ctrl
        && !alt
        && down(VK_SHIFT)
        && !down(VK_LWIN)
        && !down(VK_RWIN)
        && (VK_F5..=VK_F10).contains(&vk);
    if extra && vk < VK_F8 {
        EXTRA_KEYS.set(EXTRA_KEYS.get() | (1 << (vk - VK_F5)));
        PostMessageW(WINDOW.get(), EXTRA, (vk - VK_F5) as usize, 0);
        return true;
    }
    let special = extra && prefs.enabled;
    if !(prefs.enabled
        || prefs.autocorrect
        || prefs.capitalize
        || prefs.expand && prefs.english_macros && PAIRS.with_borrow(|pairs| !pairs.is_empty()))
    {
        crate::tk_reset();
        return false;
    }
    if ctrl || alt || down(VK_LWIN) || down(VK_RWIN) {
        crate::tk_reset();
        SHORTCUT.set(
            BROWSER.get() && ((ctrl && matches!(vk, VK_L | VK_T | VK_E)) || (alt && vk == VK_D)),
        );
        return false;
    }
    if matches!(vk, VK_TAB | VK_RETURN | VK_ESCAPE | VK_F6) {
        reset(false);
        return false;
    }
    if matches!(
        vk,
        VK_LCONTROL | VK_RCONTROL | VK_LMENU | VK_RMENU | VK_LWIN | VK_RWIN | VK_PRIOR..=VK_DOWN
    ) {
        crate::tk_reset();
        return false;
    }
    // Allow Vietnamese composition in rule fields without rewriting the rule itself.
    if active == WINDOW.get() {
        if !prefs.enabled
            || ![VALUE, TYPO, FIX, RULE_SEARCH]
                .iter()
                .any(|&id| GetFocus() == child(id))
        {
            crate::tk_reset();
            return false;
        }
        crate::tk_suppress_expansion();
    }
    if vk == VK_SPACE && crate::tk_plain_space() {
        return false;
    }
    let stamp = FIELD.load(Acquire);
    let kind = stamp & 3;
    if active != WINDOW.get() && (kind == PASSWORD || kind == UNKNOWN) {
        crate::tk_reset();
        if kind == UNKNOWN {
            if let Some(tx) = NOTIFY.get() {
                let _ = tx.try_send(());
            }
        }
        return false;
    }
    let thread = GetWindowThreadProcessId(active, null_mut());
    let mut info: GUITHREADINFO = zeroed();
    info.cbSize = size_of::<GUITHREADINFO>() as u32;
    if GetGUIThreadInfo(thread, &mut info) == 0 || info.hwndFocus.is_null() {
        crate::tk_reset();
        return false;
    }
    {
        let mut cls = [0; 64];
        let size = GetClassNameW(info.hwndFocus, cls.as_mut_ptr(), 64);
        if size == 4
            && cls[..4] == [69, 100, 105, 116]
            && GetWindowLongW(info.hwndFocus, GWL_STYLE) & ES_PASSWORD != 0
        {
            crate::tk_reset();
            return false;
        }
    }
    let mut state = [0; 256];
    state[VK_SHIFT as usize] = if down(VK_SHIFT) { 128 } else { 0 };
    state[VK_CAPITAL as usize] = (GetKeyState(VK_CAPITAL as i32) & 1) as u8;
    let mut text = [0; 8];
    if special {
    } else if vk == VK_BACK {
        text[0] = 8;
    } else if ToUnicodeEx(
        event.vkCode,
        event.scanCode,
        state.as_ptr(),
        text.as_mut_ptr(),
        8,
        4,
        GetKeyboardLayout(thread),
    ) != 1
    {
        crate::tk_reset();
        return false;
    }
    let address = BROWSER.get() && (SHORTCUT.get() || kind == ADDRESS);
    if special && address {
        crate::tk_reset();
        return false;
    }
    let code = if special {
        EXTRA_KEYS.set(EXTRA_KEYS.get() | (1 << (vk - VK_F5)));
        0x110000 + (vk - VK_F8) as u32
    } else {
        text[0] as u32
    };
    let Some(edit) = crate::INPUT.with_borrow_mut(|e| e.key(code, address, false)) else {
        return special;
    };
    if edit.count == 0 && edit.erase == 0 {
        return true;
    }
    let mut units = [0; 2 * crate::CAPACITY + 2];
    let n = crate::sequence(address || prefs.completion, edit.erase, &edit.units[..edit.count], &mut units);
    let mut batch: [INPUT; 4 * crate::CAPACITY + 4] = zeroed();
    for (i, &unit) in units[..n].iter().enumerate() {
        for release in 0..2 {
            let entry = &mut batch[2 * i + release];
            entry.r#type = INPUT_KEYBOARD;
            let key = &mut entry.Anonymous.ki;
            if unit == 8 {
                key.wVk = VK_BACK;
            } else {
                key.wScan = unit;
                key.dwFlags = KEYEVENTF_UNICODE;
            }
            if release != 0 {
                key.dwFlags |= KEYEVENTF_KEYUP;
            }
            key.dwExtraInfo = TAG;
        }
    }
    let target = info.hwndFocus;
    if active != GetForegroundWindow()
        || GetGUIThreadInfo(thread, &mut info) == 0
        || info.hwndFocus != target
        || FIELD.load(Acquire) != stamp
    {
        crate::tk_reset();
        return false;
    }
    let sent = SendInput((2 * n) as u32, batch.as_ptr(), size_of::<INPUT>() as i32);
    if sent != 2 * n as u32 {
        crate::tk_reset();
    }
    sent != 0
}
unsafe extern "system" fn key(code: i32, msg: usize, data: isize) -> isize {
    if code == 0 && data != 0 {
        let start = Instant::now();
        let handled = process(
            &*(data as *const KBDLLHOOKSTRUCT),
            matches!(msg as u32, WM_KEYUP | WM_SYSKEYUP),
        );
        if start.elapsed() >= SLOW_HOOK {
            REHOOK.set(true);
        }
        if handled {
            return 1;
        }
    }
    CallNextHookEx(null_mut(), code, msg, data)
}
/// True when WM_POWERBROADCAST reports a resume, so the hooks should be renewed.
pub(super) fn resumed(msg: u32, wp: usize) -> bool {
    msg == POWER_BROADCAST && matches!(wp, RESUME_SUSPEND | RESUME_AUTOMATIC)
}
pub(super) fn request_rehook() {
    REHOOK.set(true);
}
pub(super) fn take_rehook() -> bool {
    REHOOK.replace(false)
}
pub struct Hooks(HHOOK, HHOOK, HWINEVENTHOOK);
impl Hooks {
    pub unsafe fn install(module: HINSTANCE) -> Option<Self> {
        let (tx, rx) = mpsc::sync_channel(1);
        NOTIFY.set(tx).ok()?;
        std::thread::Builder::new()
            .spawn(move || observe(rx))
            .ok()?;
        let hooks = Self(
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(key), module, 0),
            SetWindowsHookExW(WH_MOUSE_LL, Some(click), module, 0),
            SetWinEventHook(
                EVENT_OBJECT_FOCUS,
                EVENT_OBJECT_FOCUS,
                null_mut(),
                Some(focus),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            ),
        );
        if hooks.0.is_null() || hooks.1.is_null() || hooks.2.is_null() {
            return None;
        }
        refresh_target();
        Some(hooks)
    }
}
impl Hooks {
    /// Replace the keyboard and mouse hooks. The old ones are removed first, so
    /// one key is never handled twice. Returns false if either is missing.
    pub unsafe fn renew(&mut self, module: HINSTANCE) -> bool {
        UnhookWindowsHookEx(self.0);
        UnhookWindowsHookEx(self.1);
        self.0 = SetWindowsHookExW(WH_KEYBOARD_LL, Some(key), module, 0);
        self.1 = SetWindowsHookExW(WH_MOUSE_LL, Some(click), module, 0);
        reset(false);
        !self.0.is_null() && !self.1.is_null()
    }
}
impl Drop for Hooks {
    fn drop(&mut self) {
        unsafe {
            UnhookWindowsHookEx(self.0);
            UnhookWindowsHookEx(self.1);
            UnhookWinEvent(self.2);
        }
    }
}
