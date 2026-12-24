// SPDX-License-Identifier: GPL-2.0-or-later
use super::*;
use crate::{editor::Role, game};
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
const VK_PACKET: u16 = 0xE7;
const PASSWORD: usize = 1;
const UNKNOWN: usize = 3;
const ADDRESS: usize = 2;
// One word stores the focus generation and the classification in its low bits.
// Late responses from UI Automation cannot overwrite a newer focus.
// Only the UIA worker probes accessibility. The hook consumes its result
// iff the generation still matches the foreground field.
static GAME_MODE: AtomicUsize = AtomicUsize::new(0);
// Bit 2 is published by the same CAS as the two classification bits.
// A new generation invalidates both pieces of evidence together.
const CHAT_EDIT: usize = 4;
// This combination is never an editable field. A focus change cancels it.
const AFTER_ESCAPE: usize = UNKNOWN | CHAT_EDIT;
static FIELD: AtomicUsize = AtomicUsize::new(UNKNOWN);
static NOTIFY: OnceLock<mpsc::SyncSender<()>> = OnceLock::new();
// The editor that receives the keys, published by the worker before the
// classification of the same generation. A word never crosses two editors.
static EDITOR: AtomicUsize = AtomicUsize::new(0);
// Clicks, Tabs, window changes and everything else that ends a visit.
static MOVES: AtomicUsize = AtomicUsize::new(0);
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
pub(super) const RECOVER_EDIT: usize = 821;
// Poll the keyboard independently. Keep the five-second interval for
// the combined last-input signal and game reconciliation.
pub(super) const WATCHDOG_MS: u32 = crate::hookwatch::KEYBOARD_MS;
pub(super) const UNSEEN: usize = 808;
pub(super) const AHEAD: usize = 809;
/// Long enough for a hook callback that was already on its way to run first.
const UNSEEN_MS: u32 = 30;
thread_local! {
    // No text is retained while a field is unclassified. This token
    // permits a single bounded re-read on the very next key.
    static MISSED_START: Cell<Option<(HWND,usize,Instant)>> = const { Cell::new(None) };
    static PENDING_RANGE: Cell<Option<PendingRange>> = const { Cell::new(None) };
    static DEFERRED_CHAR: Cell<Option<Deferred>> = const { Cell::new(None) };
    static FIRST_FOCUS_KEY: Cell<bool> = const { Cell::new(false) };
    static WORD_EDITOR: Cell<usize> = const { Cell::new(0) };
    static CARET_SOURCE: Cell<Option<HWND>> = const { Cell::new(None) };
    static EDIT_CARET:Cell<Option<(HWND, usize)>>=const {Cell::new(None)};
    static REHOOK:Cell<bool>=const {Cell::new(false)};
    static PREVIOUS:Cell<HWND>=const {Cell::new(null_mut())};
    static SHORTCUT:Cell<bool>=const {Cell::new(false)};
    static WATCH_TICK: Cell<u8> = const { Cell::new(0) };
    static EXTRA_KEYS:Cell<u16>=const{Cell::new(0)};
    // Qt and browser editors do not implement EM_GETSEL. Remember only an
    // immediately preceding Ctrl+A in this focus generation, never field text.
    static SELECT_ALL: Cell<Option<usize>> = const { Cell::new(None) };
    static SHIFT_TAP: Cell<Option<u16>> = const { Cell::new(None) };
    static EXPANDED_ENTER: Cell<bool> = const { Cell::new(false) };
    static ROUTER: RefCell<crate::route::Router> = RefCell::new(crate::route::Router::default());
    // One recent plain vowel, only in a classified, ordinary Win32 Edit.
    // Used only to veto stale context when ownership changes mid-syllable.
    static HANDOFF: Cell<Option<(HWND,usize,u16,Instant)>> = const { Cell::new(None) };
    static DEFERRED: Cell<bool> = const { Cell::new(false) };
    static GAME_CHAT: Cell<bool> = const { Cell::new(false) };
    static HOT:Cell<bool>=const {Cell::new(false)};
    // True only while this hook thread is inside its own SendInput call.
    static SENDING: Cell<bool> = const { Cell::new(false) };
    // Hook callbacks seen so far, and the watchdog's view of them.
    static HOOK_EVENTS: Cell<u32> = const { Cell::new(0) };
    static BEAT: RefCell<crate::hookwatch::Heartbeat> = RefCell::new(crate::hookwatch::Heartbeat::default());
    // Only counts. The window never reads the raw keyboard data.
    static RAW_KEYS: Cell<u32> = const { Cell::new(0) };
    static KEY_EVENTS: Cell<u32> = const { Cell::new(0) };
    static LISTENING: Cell<bool> = const { Cell::new(false) };
    static KEY_BEAT: RefCell<crate::hookwatch::KeyboardWatch> = RefCell::new(crate::hookwatch::KeyboardWatch::default());
    // Keys that another program's hook took before this one saw them.
    static UNSEEN_BEAT: RefCell<crate::hookwatch::Unseen> = RefCell::new(crate::hookwatch::Unseen::default());
    // The window in front when a tick found such input, and the focus moves
    // counted by then, until it is confirmed.
    static SUSPECT: Cell<(HWND, u32)> = const { Cell::new((null_mut(), 0)) };
    // The window the hooks were renewed for, and whether a key has arrived
    // in it since.
    static TRIED: Cell<HWND> = const { Cell::new(null_mut()) };
    static PROVEN: Cell<bool> = const { Cell::new(false) };
    static LAST_FRONT: Cell<(HWND, u32)> = const { Cell::new((null_mut(), 0)) };
    // The program that last got the focus, and how often that has changed.
    static FOCUS_OWNER: Cell<u32> = const { Cell::new(0) };
    static FOCUS_MOVES: Cell<u32> = const { Cell::new(0) };
    static TAKERS: RefCell<Option<crate::hookwatch::Takers>> = const { RefCell::new(None) };
    static AHEAD_NOW: Cell<bool> = const { Cell::new(false) };
    static AHEAD_STEP: Cell<usize> = const { Cell::new(0) };
    // Letter and digit presses handed to the game untouched while chat was closed.
    static PASSED: Cell<u32> = const { Cell::new(0) };
    static GAME_EXE: RefCell<String> = const { RefCell::new(String::new()) };
    // An application without a mode whose input method reads off. It is
    // typed in as before, and watched in case it turns out to switch.
    static CANDIDATE: Cell<bool> = const { Cell::new(false) };
    static WATCHED: Cell<Option<Instant>> = const { Cell::new(None) };
}

// Keep the whole word on one backend. The independent native sources
// currently support plain Unicode with the built-in Telex/VNI defaults.
pub(super) fn configure_route(p: Prefs) {
    let compatible = (GAME_MODE.load(Acquire) == 0 || GAME_CHAT.get())
        && !p.compatibility
        && p.enabled
        && p.encoding == 0
        && p.spell
        && p.free
        && !(p.restore || p.capitalize || p.autocorrect || p.modern || p.literal || p.extended)
        && !(p.expand && PAIRS.with_borrow(|items| !items.is_empty()));
    ROUTER.with_borrow_mut(|router| router.configure(p.method, compatible));
}

unsafe fn hook_owns(field: HWND) -> bool {
    let thread = GetWindowThreadProcessId(field, null_mut());
    thread != 0 && ROUTER.with_borrow(|router| router.hook(thread))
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
    if GAME_MODE.load(Acquire) != 0 {
        gamelog::note(format!("focus leaves the game, chat={}", GAME_CHAT.get()));
    }
    // Invalidate probes even on a return to the same HWND or a mode change.
    gamechat::advance();
    game::tk_game_reset();
    GAME_CHAT.set(false);
    GAME_MODE.store(0, Release);
    CANDIDATE.set(false);
    let panel = hwnd == WINDOW.get();
    // Reaching for the tray menu is not a change of application: a choice made
    // there belongs to the one in use. The menu brings the hidden window forward.
    if (panel && IsWindowVisible(hwnd) == 0) || taskbar(hwnd) {
        configure_route(PREFS.get());
        return;
    }
    IN_PANEL.set(panel);
    let name = executable(hwnd).unwrap_or_default();
    if !panel {
        // A mode the user chose always wins, also over a name tKey knows or
        // has seen switch: that is how a wrong guess is undone.
        let chosen = PRESETS.with_borrow(|apps| {
            apps.get(&name).map(|mode| match mode {
                AppMode::Game(mode) => *mode,
                _ => 0,
            })
        });
        let mode = chosen.unwrap_or_else(|| match gamechat::known(&name) {
            0 if detected(&name) => game::FOLLOW,
            known => known,
        });
        GAME_MODE.store(mode as usize, Release);
        GAME_EXE.replace(name.clone());
        if mode != 0 {
            gamelog::start();
            gamelog::note(format!("focus enters {name} mode={mode}"));
            if mode == game::FOLLOW {
                // It may be in a text box already: ask before the first key.
                request_chat_check(Duration::ZERO);
            }
            if matches!(mode, game::ENTER | game::T | game::FOLLOW) {
                // The game may have kept its chat open while it was away.
                request_chat_check(Duration::from_millis(150));
                request_chat_check(Duration::from_millis(700));
            }
        } else if chosen.is_none() && !name.is_empty() {
            request_watch(Duration::from_millis(150));
        }
        activate(name);
        configure_route(PREFS.get());
        return;
    }
    // tKey's window shows and changes the mode remembered for the app just
    // left, so choosing it there reaches that app.
    let keep = PREFS.get().remember
        && TARGET.with_borrow(|target| !target.is_empty() && preset(target).is_none());
    if !keep {
        activate(String::new());
    }
    configure_route(PREFS.get());
}

pub(super) unsafe fn refresh_target() {
    let hwnd = GetForegroundWindow();
    PREVIOUS.set(hwnd);
    classify(hwnd);
    reset();
}

// Bind the one-shot gesture to its original control. Identical text
// in another control is not proof that it was the intended destination.
unsafe fn focused_control(active: HWND) -> Option<HWND> {
    if active.is_null() {
        return None;
    }
    let thread = GetWindowThreadProcessId(active, null_mut());
    let mut info: GUITHREADINFO = zeroed();
    info.cbSize = size_of::<GUITHREADINFO>() as u32;
    (thread != 0 && GetGUIThreadInfo(thread, &mut info) != 0 && !info.hwndFocus.is_null())
        .then_some(info.hwndFocus)
}

// A click invalidates FIELD. Give the existing worker one short chance to
// classify this same focus generation. No COM query or lock held while waiting.
static CLASSIFIED: Mutex<Option<(usize, mpsc::SyncSender<()>)>> = Mutex::new(None);
fn await_classification(stamp: usize, budget: Duration) -> usize {
    let Some(notify) = NOTIFY.get() else {
        return stamp;
    };
    let (tx, rx) = mpsc::sync_channel(1);
    let Ok(mut slot) = CLASSIFIED.try_lock() else {
        return stamp;
    };
    *slot = Some((stamp, tx));
    drop(slot);
    if FIELD.load(Acquire) == stamp {
        let _ = notify.try_send(());
        // Publication precedes notification. Re-read the same generation
        // even if the wake-up raced the timeout.
        let _ =
            rx.recv_timeout(budget.min(work_until(40).saturating_duration_since(Instant::now())));
    }
    let next = FIELD.load(Acquire);
    if next & !7 == stamp & !7 {
        next
    } else {
        stamp
    }
}

// Only a candidate tone may request bounded text from the COM worker.
use crate::engine::CARET_BUFFER;

#[derive(Clone, Copy, PartialEq)]
struct Context {
    units: [u16; CARET_BUFFER],
    left: usize,
}
#[derive(Clone, Copy)]
enum Anchor {
    Caret,
    BeforeCompletion,
    AfterSelection(usize),
}

struct Probe {
    stamp: usize,
    hwnd: usize,
    native: bool,
    anchor: Anchor,
    expires: Instant,
    reply: mpsc::SyncSender<Option<Context>>,
}
static PROBE: Mutex<Option<Probe>> = Mutex::new(None);

fn request_context(
    field: HWND,
    stamp: usize,
    native: bool,
    anchor: Anchor,
    expires: Instant,
) -> Option<Context> {
    let tx = NOTIFY.get()?;
    if FIELD.load(Acquire) != stamp || Instant::now() >= expires {
        return None;
    }
    let (reply, rx) = mpsc::sync_channel(1);
    *PROBE.try_lock().ok()? = Some(Probe {
        stamp,
        hwnd: field as usize,
        native,
        anchor,
        expires,
        reply,
    });
    let _ = tx.try_send(());
    let context = rx
        .recv_timeout(expires.saturating_duration_since(Instant::now()))
        .ok()??;
    (FIELD.load(Acquire) == stamp && Instant::now() < expires).then_some(context)
}

unsafe fn uia_context(
    client: &IUIAutomation,
    request: &Probe,
    identity: &mut Option<windows::Win32::UI::Accessibility::IUIAutomationElement>,
) -> Option<Context> {
    use windows::Win32::UI::Accessibility::{
        IUIAutomationTextPattern, IUIAutomationValuePattern, TextPatternRangeEndpoint_End as End,
        TextPatternRangeEndpoint_Start as Start, TextUnit_Character as Character,
        UIA_EditControlTypeId, UIA_TextPatternId, UIA_ValuePatternId,
    };
    let live = || FIELD.load(Acquire) == request.stamp && Instant::now() < request.expires;
    if !live() {
        return None;
    }
    let element = client.GetFocusedElement().ok()?;
    if let Some(first) = identity.as_ref() {
        if !client.CompareElements(first, &element).ok()?.as_bool() {
            return None;
        }
    } else {
        *identity = Some(element.clone());
    }
    if element.CurrentIsPassword().ok()?.as_bool()
        || !element.CurrentHasKeyboardFocus().ok()?.as_bool()
    {
        return None;
    }
    if request.native {
        if element.CurrentNativeWindowHandle().ok()?.0 as usize != request.hwnd {
            return None;
        }
    } else {
        // A document range alone does not imply a writable text field.
        let value: IUIAutomationValuePattern =
            element.GetCurrentPatternAs(UIA_ValuePatternId).ok()?;
        if element.CurrentControlType().ok()? != UIA_EditControlTypeId
            || value.CurrentIsReadOnly().ok()?.as_bool()
        {
            return None;
        }
    }
    let pattern: IUIAutomationTextPattern = element.GetCurrentPatternAs(UIA_TextPatternId).ok()?;
    let caret = || {
        let ranges = pattern.GetSelection().ok()?;
        if ranges.Length().ok()? != 1 {
            return None;
        }
        let point = ranges.GetElement(0).ok()?;
        let collapsed = point.CompareEndpoints(Start, &point, End).ok()? == 0;
        match request.anchor {
            Anchor::Caret if collapsed => {}
            // Collapse only the UIA range copy. Never retrieve the suggestion.
            Anchor::BeforeCompletion if request.native && !collapsed => {
                point.MoveEndpointByRange(End, &point, Start).ok()?;
            }
            Anchor::AfterSelection(n) if request.native && !collapsed => {
                if n > CARET_BUFFER - 2 || point.GetText((n + 1) as i32).ok()?.len() != n {
                    return None;
                }
                point.MoveEndpointByRange(Start, &point, End).ok()?;
            }
            _ => return None,
        }
        Some(point)
    };
    let point = caret()?;
    let read = || {
        if !live()
            || element.CurrentIsPassword().ok()?.as_bool()
            || !element.CurrentHasKeyboardFocus().ok()?.as_bool()
        {
            return None;
        }
        let left = point.Clone().ok()?;
        let n = left
            .MoveEndpointByUnit(Start, Character, -((CARET_BUFFER - 2) as i32))
            .ok()?
            .checked_neg()? as usize;
        if n == 0 || n > CARET_BUFFER - 2 {
            return None;
        }
        let text = left.GetText((CARET_BUFFER - 1) as i32).ok()?;
        // UIA may group CRLF or an emoji into one character. The last
        // unit is a truncation sentinel. Never use a clipped prefix as a suffix.
        if text.len() < n || text.len() > CARET_BUFFER - 2 {
            return None;
        }
        let n = text.len();
        let mut units = [0; CARET_BUFFER];
        units[..n].copy_from_slice(text.as_wide());
        if matches!(request.anchor, Anchor::BeforeCompletion) {
            return Some(Context { units, left: n });
        }
        let right = point.Clone().ok()?;
        match right.MoveEndpointByUnit(End, Character, 1).ok()? {
            0 if right
                .CompareEndpoints(End, &pattern.DocumentRange().ok()?, End)
                .ok()?
                == 0 => {}
            1 => {
                let next = right.GetText(2).ok()?;
                if (next.len() != 1 && next.as_wide() != [13, 10]) || next.as_wide()[0] == 0 {
                    return None;
                }
                units[n] = next.as_wide()[0];
            }
            _ => return None,
        }
        Some(Context { units, left: n })
    };
    let result = read()?;
    if !point.Compare(&caret()?).ok()?.as_bool()
        || result != read()?
        || !point.Compare(&caret()?).ok()?.as_bool()
        || !client
            .CompareElements(&element, &client.GetFocusedElement().ok()?)
            .ok()?
            .as_bool()
        || element.CurrentIsPassword().ok()?.as_bool()
        || !element.CurrentHasKeyboardFocus().ok()?.as_bool()
        || !live()
    {
        return None;
    }
    Some(result)
}

// Legacy multiline Edit may lack UIA TextPattern. EM_GETLINE starts at
// a display line, which can split a word. Prove hard breaks at both ends
// when needed. Never retrieve a whole long line to reach a late offset.
unsafe fn edit_line(field: HWND, stamp: usize, pos: usize, until: Instant) -> Option<Context> {
    use windows_sys::Win32::UI::Controls::{
        EM_GETLINE, EM_LINEFROMCHAR, EM_LINEINDEX, EM_LINELENGTH,
    };
    let ask = |msg, arg, data| {
        if Instant::now() >= until
            || FIELD.load(Acquire) != stamp
            || GetWindowLongW(field, GWL_STYLE) & ES_PASSWORD != 0
        {
            return None;
        }
        let mut result = 0;
        let ok = bounded_message(
            field,
            msg,
            arg,
            data,
            SMTO_BLOCK | SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
            2,
            &mut result,
        );
        (ok != 0 && result <= i32::MAX as usize).then_some(result)
    };
    let line = ask(EM_LINEFROMCHAR, pos, 0)?;
    let start = ask(EM_LINEINDEX, line, 0)?;
    let left = pos.checked_sub(start)?;
    if line == 0 || left == 0 || left > CARET_BUFFER - 2 {
        return None;
    }
    // A standard multiline Edit counts CRLF as two units.
    let prev = ask(EM_LINEINDEX, line - 1, 0)?;
    if prev + ask(EM_LINELENGTH, prev, 0)? + 2 != start {
        return None;
    }
    let len = ask(EM_LINELENGTH, pos, 0)?;
    if len < left
        || (len == left
            && ask(WM_GETTEXTLENGTH, 0, 0)? != pos
            && ask(EM_LINEINDEX, line + 1, 0)? != pos + 2)
    {
        return None;
    }
    let mut units = [0u16; CARET_BUFFER];
    let count = len.min(left + 1);
    units[0] = count as u16;
    let n = ask(EM_GETLINE, line, units.as_mut_ptr() as isize)?;
    if n != count || (n > left && units[left] == 0) {
        return None;
    }
    // EM_GETLINE does not guarantee a terminator. Only the returned
    // prefix belongs to the line, including when comparing snapshots.
    units[n..].fill(0);
    Some(Context { units, left })
}

#[derive(Clone, Copy)]
enum NativeRead {
    Prefix { left: usize, rich: bool },
    Line(usize),
    Automation,
}

impl NativeRead {
    unsafe fn read(self, field: HWND, stamp: usize, until: Instant) -> Option<Context> {
        if Instant::now() >= until
            || FIELD.load(Acquire) != stamp
            || GetWindowLongW(field, GWL_STYLE) & (ES_PASSWORD | ES_READONLY) != 0
        {
            return None;
        }
        match self {
            Self::Automation => request_context(field, stamp, true, Anchor::Caret, until),
            Self::Line(pos) => edit_line(field, stamp, pos, until),
            Self::Prefix { left, rich } => {
                // WM_GETTEXT includes one unit past the caret and the trailing NUL.
                let mut units = [0u16; CARET_BUFFER];
                let mut n = 0;
                if bounded_message(
                    field,
                    WM_GETTEXT,
                    left + 2,
                    units.as_mut_ptr() as isize,
                    SMTO_BLOCK | SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
                    3,
                    &mut n,
                ) == 0
                    || n < left
                    || n > left + 1
                    // RichEdit can report caret offsets with CR but export CRLF.
                    || (rich && units[..left].iter().any(|u| matches!(u, 10 | 13)))
                    || (n > left && units[left] == 0)
                {
                    return None;
                }
                Some(Context { units, left })
            }
        }
    }
}

// A classic Edit without TextPattern cannot return an arbitrary window of
// text. Only the active composition may use positional evidence, never
// a correction after navigation. WM_SETTEXT normally clears undo history.
#[derive(Clone, Copy)]
enum Evidence {
    Snapshot(NativeRead, Context),
    Typing { length: usize },
}
type PendingRead = (Evidence, Instant);

unsafe fn edited_length(field: HWND, until: Instant) -> Option<usize> {
    use windows_sys::Win32::UI::Controls::{EM_CANUNDO, EM_GETMODIFY};
    let get = |msg| {
        let mut value = 0;
        (Instant::now() < until
            && bounded_message(
                field,
                msg,
                0,
                0,
                SMTO_BLOCK | SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
                2,
                &mut value,
            ) != 0)
            .then_some(value)
    };
    if get(EM_GETMODIFY)? == 0 || get(EM_CANUNDO)? == 0 {
        return None;
    }
    get(WM_GETTEXTLENGTH)
}

// Printable keys typed while a delayed selection may still be applied.
// Kept in order and inserted once as a single edit, never replayed as keys.
struct Deferred {
    stamp: usize,
    // Grows only during this range's bounded lifetime. No allocation on
    // ordinary keystrokes, and no copying a fixed buffer in the hook.
    units: Vec<u16>,
    collapsed: bool,
}
// After the 2 s key guard, keep verifying and collapsing our exact range
// while the editor stays unresponsive. Offsets are never reused after this.
const PENDING_GRACE: Duration = Duration::from_secs(4);

// A delayed selection can outlive the hook call. Retain the owner and
// offsets only. Never change focus, send text or reissue an edit here.
#[derive(Clone, Copy)]
struct PendingRange {
    field: HWND,
    owner: (u32, u32, HWND),
    start: usize,
    end: usize,
    expires: Instant,
}

unsafe fn control_owner(field: HWND) -> (u32, u32, HWND) {
    let mut pid = 0;
    let thread = GetWindowThreadProcessId(field, &mut pid);
    (thread, pid, GetAncestor(field, GA_ROOT))
}

impl PendingRange {
    unsafe fn restore(self, wait: u32, deselect: bool) -> bool {
        // A timed-out edit must still leave time to verify and collapse our range.
        let previous = KEY_LIMIT.replace(RECOVERY_LIMIT.get().or(KEY_LIMIT.get()));
        let result = self.restore_inner(wait, deselect);
        KEY_LIMIT.set(previous);
        result
    }

    unsafe fn restore_inner(self, wait: u32, deselect: bool) -> bool {
        use windows_sys::Win32::UI::Controls::EM_SETSEL;
        let field = self.field;
        let valid = || {
            // Allow a bounded grace for cleanup, never reuse offsets
            // from an editor left idle indefinitely.
            Instant::now() < self.expires + PENDING_GRACE
                && self.owner.0 != 0
                && self.owner.1 != 0
                && !self.owner.2.is_null()
                && control_owner(field) == self.owner
                && GetWindowLongW(field, GWL_STYLE) & (ES_PASSWORD | ES_READONLY | ES_NUMBER) == 0
        };
        if !valid() {
            return true;
        }
        match read_selection(field, wait) {
            None => return false,
            Some(range) if range != (self.start, self.end) => return true,
            _ => {}
        }
        if !valid() {
            return true;
        }
        if bounded_message(
            field,
            EM_SETSEL,
            // An alternate operation can deselect only the
            // exact existing selection, without setting a new range.
            if deselect { usize::MAX } else { self.end },
            if deselect { 0 } else { self.end as isize },
            SMTO_BLOCK | SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
            4,
            null_mut(),
        ) == 0
        {
            return false;
        }
        // Delivery does not imply the control accepted the request.
        edit_selection(field).is_some_and(|range| range != (self.start, self.end))
    }
}

// Defer a few printable characters while the host is unresponsive.
// Never retain a command, replay the tone edit or send input to another field.
unsafe fn defer_printable(range: PendingRange, event: &KBDLLHOOKSTRUCT) -> bool {
    let stamp = FIELD.load(Acquire);
    if stamp & 3 != 0
        || WINDOW.get().is_null()
        || !hook_owns(range.field)
        || control_owner(range.field) != range.owner
        || !PREFS.get().enabled
        || GetWindowLongW(range.field, GWL_STYLE) & (ES_PASSWORD | ES_READONLY | ES_NUMBER) != 0
    {
        return false;
    }
    let mut state = [0; 256];
    state[VK_SHIFT as usize] = if down(VK_SHIFT) { 128 } else { 0 };
    state[VK_CAPITAL as usize] = (GetKeyState(VK_CAPITAL as i32) & 1) as u8;
    let mut text = [0; 8];
    if ToUnicodeEx(
        event.vkCode,
        event.scanCode,
        state.as_ptr(),
        text.as_mut_ptr(),
        8,
        4,
        GetKeyboardLayout(range.owner.0),
    ) == 1
        && (32..=126).contains(&text[0])
        && SetTimer(WINDOW.get(), RECOVER_EDIT, 64, None) != 0
        && FIELD.load(Acquire) == stamp
        && Instant::now() < range.expires + PENDING_GRACE
    {
        let mut held = match DEFERRED_CHAR.take() {
            Some(held) if held.stamp == stamp => held,
            _ => Deferred { stamp, units: Vec::new(), collapsed: false },
        };
        held.units.push(text[0]);
        DEFERRED_CHAR.set(Some(held));
        return true;
    }
    false
}

// Watch an unconfirmed selection even when no key is held, so a stalled
// editor that recovers later does not keep our range selected.
unsafe fn watch_pending() {
    if !WINDOW.get().is_null() {
        SetTimer(WINDOW.get(), RECOVER_EDIT, 64, None);
    }
}

// Insert held characters once, only at the collapsed end of our range in the
// same control, focus generation and owner. Returns whether it was sent.
unsafe fn insert_deferred(range: PendingRange, mut held: Deferred, bounds: Option<(usize, usize)>) -> bool {
    use windows_sys::Win32::UI::Controls::EM_REPLACESEL;
    let field = range.field;
    if held.units.is_empty()
        || bounds != Some((range.end, range.end))
        || Instant::now() >= range.expires + PENDING_GRACE
        || FIELD.load(Acquire) != held.stamp
        || !PREFS.get().enabled
        || GetForegroundWindow() != range.owner.2
        || focused_control(range.owner.2) != Some(field)
        || control_owner(field) != range.owner
        || !hook_owns(field)
        || GetWindowLongW(field, GWL_STYLE) & (ES_PASSWORD | ES_READONLY | ES_NUMBER) != 0
    {
        return false;
    }
    held.units.push(0);
    // One undoable insertion. Never replay even on timeout.
    bounded_message(
        field,
        EM_REPLACESEL,
        1,
        held.units.as_ptr() as isize,
        SMTO_BLOCK | SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
        12,
        null_mut(),
    );
    true
}

pub(super) unsafe fn recover_edit() {
    use windows_sys::Win32::UI::Controls::EM_SETSEL;
    let hwnd = WINDOW.get();
    let Some(range) = PENDING_RANGE.get() else {
        DEFERRED_CHAR.set(None);
        KillTimer(hwnd, RECOVER_EDIT);
        return;
    };
    let Some(mut held) = DEFERRED_CHAR.take() else {
        // Nothing held: collapse only our exact range once the editor
        // answers. Unknown keeps polling until the grace period ends.
        if Instant::now() >= range.expires + PENDING_GRACE || range.restore(4, false) {
            PENDING_RANGE.set(None);
            KillTimer(hwnd, RECOVER_EDIT);
        }
        return;
    };
    let field = range.field;
    let current = || {
        Instant::now() < range.expires + PENDING_GRACE
            && FIELD.load(Acquire) == held.stamp
            && PREFS.get().enabled
            && GetForegroundWindow() == range.owner.2
            && focused_control(range.owner.2) == Some(field)
            && control_owner(field) == range.owner
            && hook_owns(field)
            && GetWindowLongW(field, GWL_STYLE) & (ES_PASSWORD | ES_READONLY | ES_NUMBER) == 0
    };
    let flags = SMTO_BLOCK | SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT;
    if current() {
        let mut bounds = read_selection(field, 4);
        if !held.collapsed && bounds == Some((range.start, range.end)) && current() {
            // Only request this collapse once. A timeout here may still be
            // followed by the expected caret on a later timer tick.
            bounded_message(
                field,
                EM_SETSEL,
                range.end,
                range.end as isize,
                flags,
                6,
                null_mut(),
            );
            held.collapsed = true;
            bounds = read_selection(field, 6);
        }
        if bounds.is_none() && current() {
            DEFERRED_CHAR.set(Some(held));
            return;
        }
        // A responsive editor has processed the earlier selection request,
        // so a caret at the end is safe whether or not we sent the collapse.
        if bounds == Some((range.end, range.end)) && current() {
            PENDING_RANGE.set(None);
            insert_deferred(range, held, bounds);
        }
    }
    // Held characters that could not be placed are dropped. Keep watching
    // an unconfirmed range so it is collapsed when the editor answers.
    if PENDING_RANGE.get().is_none() {
        KillTimer(hwnd, RECOVER_EDIT);
    }
}

// Never queue Backspace for an edit we can address to a specific control.
// Select only the verified suffix. The control performs one undoable edit.
// A timeout after dispatch is ambiguous: never replay that edit as keystrokes.
unsafe fn replace_native(
    active: HWND,
    field: HWND,
    stamp: usize,
    pos: usize,
    pending: PendingRead,
    replacement: &[u16],
) -> bool {
    use windows_sys::Win32::UI::Controls::{EM_REPLACESEL, EM_SETSEL};
    let (evidence, until) = pending;
    let n = replacement.len();
    if n == 0
        || matches!(evidence, Evidence::Snapshot(_,ctx) if n > ctx.left)
        || n > pos
        || pos > i32::MAX as usize
        || n >= CARET_BUFFER
        || replacement.contains(&0)
    {
        return false;
    }
    let start = pos - n;
    let mut text = [0u16; CARET_BUFFER];
    text[..n].copy_from_slice(replacement);
    let same_field = || {
        hook_owns(field)
            && FIELD.load(Acquire) == stamp
            && GetForegroundWindow() == active
            && focused_control(active) == Some(field)
            && GetWindowLongW(field, GWL_STYLE) & (ES_PASSWORD | ES_READONLY | ES_NUMBER) == 0
    };
    let live = || Instant::now() < until && same_field();
    let unchanged = |selected: bool| match evidence {
        Evidence::Snapshot(NativeRead::Automation, expected) if selected => {
            request_context(field, stamp, true, Anchor::AfterSelection(n), until) == Some(expected)
        }
        Evidence::Snapshot(source, expected) => source.read(field, stamp, until) == Some(expected),
        Evidence::Typing { length } => edited_length(field, until) == Some(length),
    };
    let send = |msg, w, l| {
        bounded_message(
            field,
            msg,
            w,
            l,
            SMTO_BLOCK | SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
            4,
            null_mut(),
        ) != 0
    };
    // Selection is part of the control, not the foreground window. If
    // focus moves synchronously, leaving our selection behind can erase
    // the vowel on the first keystroke when the user returns. Only undo
    // the exact range on the original control. Never activate it.
    let range = PendingRange {
        field,
        owner: control_owner(field),
        start,
        end: pos,
        // Guard only the immediate aftermath of our own selection.
        expires: Instant::now() + Duration::from_secs(2),
    };
    let collapse_ours = |timed_out: bool| {
        let restored = range.restore(if timed_out { 8 } else { 4 }, false);
        // A responsive control may reject (end, end) but accept the
        // standard (-1, 0) deselection. Recheck owner and exact selection
        // first, while we still know which control made the selection.
        // Keep the original failure result: never replay the tone key.
        // After a timeout, restore() first asks the editor to confirm
        // the exact range again. Never retry the text mutation itself.
        if !restored && !range.restore(4, true) {
            PENDING_RANGE.set(Some(range));
            watch_pending();
        }
        restored
    };
    if !live() || !unchanged(false) || edit_selection(field) != Some((pos, pos)) || !live() {
        return false;
    }
    if !send(EM_SETSEL, start, pos as isize) {
        let _ = collapse_ours(true);
        // A timed-out selection may still complete. Do not pass a key
        // through into a range that the user did not choose.
        crate::tk_reset();
        EDIT_CARET.set(None);
        return true;
    }
    // Selecting text can synchronously trigger a completion, focus change
    // or a rewrite by the parent. Do not touch a replacement selection.
    if !live()
        || edit_selection(field) != Some((start, pos))
        || !unchanged(true)
        || edit_selection(field) != Some((start, pos))
        || !live()
    {
        crate::tk_reset();
        EDIT_CARET.set(None);
        let _ = collapse_ours(false);
        // Our selection can trigger a new selection, or even change focus.
        // Never let the incoming key overwrite that unrelated selection.
        return !live() || edit_selection(field) != Some((pos, pos)) || !live();
    }
    let sent = send(EM_REPLACESEL, 1, text.as_ptr() as isize);
    let after = edit_selection(field);
    // A host can rewrite a word inside its setter. Forget stale state,
    // never try to undo the host's edit or repeat the write.
    if sent && after == Some((pos, pos)) {
        if let Evidence::Snapshot(source, mut context) = evidence {
            if !matches!(source, NativeRead::Automation) {
                context.units[context.left - n..context.left].copy_from_slice(replacement);
                if !live()
                    || source.read(field, stamp, until) != Some(context)
                    || edit_selection(field) != after
                    || !live()
                {
                    crate::tk_reset();
                    EDIT_CARET.set(None);
                }
            }
        }
    }
    if !sent || after != Some((pos, pos)) {
        crate::tk_reset();
        EDIT_CARET.set(None);
        // Never replay a write whose outcome is unknown. Restore the
        // insertion point even after focus loss or an expired deadline.
        let refused = sent && after == Some((start, pos)) && live() && unchanged(true);
        if collapse_ours(!sent || after.is_none())
            && refused
            && edit_selection(field) == Some((pos, pos))
            && live()
        {
            return false;
        }
    }
    true
}

fn native_class(name: &[u16]) -> bool {
    ["Edit", "RichEdit20W", "RICHEDIT50W"]
        .iter()
        .any(|candidate| {
            candidate.len() == name.len()
                && candidate
                    .bytes()
                    .zip(name)
                    .all(|(a, &b)| b < 128 && a.eq_ignore_ascii_case(&(b as u8)))
        })
}

unsafe fn correction(
    field: HWND,
    stamp: usize,
    code: u32,
    handoff: Option<u16>,
) -> Option<(crate::engine::Edit, Option<usize>, Option<PendingRead>)> {
    let mut cls = [0; 32];
    let size = GetClassNameW(field, cls.as_mut_ptr(), 32);
    let native = native_class(&cls[..size as usize]);
    let pos = if native {
        if IsWindowUnicode(field) == 0
            || GetWindowLongW(field, GWL_STYLE) & (ES_PASSWORD | ES_READONLY) != 0
        {
            return None;
        }
        let (start, end) = edit_selection(field)?;
        if start == 0 || start != end {
            return None;
        }
        Some(start)
    } else {
        None
    };
    let source = match pos {
        Some(left) if left <= CARET_BUFFER - 2 => Some(NativeRead::Prefix {
            left,
            rich: size != 4,
        }),
        Some(pos) if size == 4 && GetWindowLongW(field, GWL_STYLE) & ES_MULTILINE != 0 => {
            Some(NativeRead::Line(pos))
        }
        _ => None,
    };
    let until = work_until(24);
    let mut confirm = None;
    let context = if let Some((source, first)) = source.and_then(|source| {
        source
            .read(field, stamp, until)
            .map(|first| (source, first))
    }) {
        if source.read(field, stamp, until)? != first {
            return None;
        }
        confirm = Some((Evidence::Snapshot(source, first), until));
        first
    } else {
        // Do not use a different provider after an ambiguous short read.
        if matches!(source, Some(NativeRead::Prefix { .. })) || Instant::now() >= until {
            return None;
        }
        let expires = work_until(30);
        let context = request_context(field, stamp, native, Anchor::Caret, expires)?;
        if native {
            confirm = Some((Evidence::Snapshot(NativeRead::Automation, context), expires));
        }
        if pos.is_some_and(|p| context.left != p.min(CARET_BUFFER - 2)) {
            return None;
        }
        context
    };
    let left = context.left;
    if let Some(vowel) = handoff {
        // No indirect/synthetic writes on handoff. Require a fresh,
        // verified snapshot and an exact match immediately before the caret.
        if left == 0 || !native || confirm.is_none() || context.units[left - 1] != vowel {
            return None;
        }
    }
    let edit = crate::INPUT
        .with_borrow(|e| e.reaccent(code, &context.units[..left], context.units[left]))?;
    if let Some(start) = pos {
        if edit_selection(field)? != (start, start)
            || GetWindowLongW(field, GWL_STYLE) & (ES_PASSWORD | ES_READONLY) != 0
        {
            return None;
        }
    }
    Some((edit, pos, confirm))
}

// A focus notification can arrive before the accessibility provider is ready.
// Retry an inconclusive result on the worker. New focus events take priority.
// Never reuse a previous field classification.
#[derive(Default)]
struct FocusRetry {
    attempts: usize,
}

impl FocusRetry {
    fn after(&mut self, kind: usize, published: bool) -> Option<Duration> {
        if !published || kind != UNKNOWN {
            return None;
        }
        let delay = [8, 24].get(self.attempts).copied()?;
        self.attempts += 1;
        Some(Duration::from_millis(delay))
    }
}

fn observe(rx: mpsc::Receiver<()>) {
    // UIA providers can block. Do not run COM queries on the hook thread.
    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        if let Ok(client) =
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        {
            let mut retry = FocusRetry::default();
            let mut editors = crate::editor::Editors::default();
            let mut delay = None;
            let mut settling: Option<(usize, Instant, usize)> = None;
            loop {
                match delay.take() {
                    Some(wait) => match rx.recv_timeout(wait) {
                        Ok(()) => retry = FocusRetry::default(),
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    },
                    None => {
                        if rx.recv().is_err() {
                            break;
                        }
                        retry = FocusRetry::default();
                    }
                }
                let request = PROBE.lock().ok().and_then(|mut p| p.take());
                if let Some(request) = request {
                    // Match the accessible element, not just its text. Two
                    // fields of a browser frequently share the same HWND.
                    let mut identity = None;
                    let result = uia_context(&client, &request, &mut identity).filter(|first| {
                        request.native
                            || uia_context(&client, &request, &mut identity).as_ref() == Some(first)
                    });
                    let _ = request.reply.try_send(result);
                    if FIELD.load(Acquire) & 3 != UNKNOWN {
                        continue;
                    }
                }
                let stamp = FIELD.load(Acquire);
                // Let the host process Esc before querying the old focus.
                // Only the UIA worker waits. A new generation bypasses the wait.
                if stamp & 7 == AFTER_ESCAPE {
                    let now = Instant::now();
                    let (end, attempt) = match settling {
                        Some((old, end, attempt)) if old == stamp => (end, attempt),
                        _ => (now + Duration::from_millis(24), 0),
                    };
                    settling = Some((stamp, end, attempt));
                    if end > now {
                        delay = Some(end - now);
                        continue;
                    }
                } else {
                    settling = None;
                }
                let moves = MOVES.load(Acquire);
                let hwnd = GetForegroundWindow();
                let mut kind = UNKNOWN;
                let mut chat_edit = false;
                if let Ok(field) = client.GetFocusedElement() {
                    kind = match field.CurrentIsPassword() {
                        Ok(value) if value.as_bool() => PASSWORD,
                        Ok(_) => 0,
                        Err(_) => UNKNOWN,
                    };
                    if kind == 0 && GAME_MODE.load(Acquire) == game::AUTO as usize {
                        use windows::Win32::UI::Accessibility::{
                            IUIAutomationValuePattern, UIA_EditControlTypeId, UIA_ValuePatternId,
                        };
                        let mut pid = 0;
                        GetWindowThreadProcessId(hwnd, &mut pid);
                        chat_edit = pid != 0
                            && field.CurrentProcessId().ok() == Some(pid as i32)
                            && field.CurrentHasKeyboardFocus().is_ok_and(|v| v.as_bool())
                            && field.CurrentIsEnabled().is_ok_and(|v| v.as_bool())
                            && field.CurrentControlType().ok() == Some(UIA_EditControlTypeId)
                            && field
                                .GetCurrentPatternAs::<IUIAutomationValuePattern>(
                                    UIA_ValuePatternId,
                                )
                                .and_then(|v| v.CurrentIsReadOnly())
                                .is_ok_and(|v| !v.as_bool());
                    }
                    if kind == 0
                        && (field.CurrentAutomationId().is_ok_and(|s| crate::address_label(&s.to_string()))
                            || field.CurrentClassName().is_ok_and(|s| crate::address_label(&s.to_string()))
                            || (field.CurrentControlType().is_ok_and(|role| {
                                use windows::Win32::UI::Accessibility::{
                                    UIA_ComboBoxControlTypeId, UIA_EditControlTypeId,
                                };
                                role == UIA_EditControlTypeId || role == UIA_ComboBoxControlTypeId
                            }) && field.CurrentName().is_ok_and(|s| crate::address_label(&s.to_string()))))
                    {
                        kind = ADDRESS;
                    }
                    // A row that was removed while we asked has no type. That is
                    // not another editor, so ask again.
                    let control = field.CurrentControlType();
                    if control.is_err() {
                        kind = UNKNOWN;
                    }
                    if let (Ok(control), true) = (control, kind != UNKNOWN) {
                        let focusable = field.CurrentIsKeyboardFocusable();
                        let role = role(control, focusable.map_or(true, |v| v.as_bool()));
                        let now = crate::editor::Focused {
                            element: field,
                            window: hwnd as usize,
                            moves,
                            kind,
                            role,
                        };
                        let (editor, inherited) = editors.see(now, |a, b| {
                            client.CompareElements(a, b).is_ok_and(|v| v.as_bool())
                        });
                        kind = inherited;
                        EDITOR.store(editor, Release);
                    }
                }
                // A successful UIA read can still describe the chat Esc just
                // closed. Do not re-enable composition from that stale field.
                // A click, Enter or focus change starts a fresh generation.
                if let Some((_, _, attempt)) = settling {
                    if chat_edit && FIELD.load(Acquire) == stamp {
                        if let Some(wait) = [40, 80, 160].get(attempt) {
                            let wait = Duration::from_millis(*wait);
                            settling = Some((stamp, Instant::now() + wait, attempt + 1));
                            delay = Some(wait);
                            continue;
                        }
                        chat_edit = false;
                    }
                }
                let state =
                    (stamp & !7) | kind | if chat_edit && kind == 0 { CHAT_EDIT } else { 0 };
                let published = GetForegroundWindow() == hwnd
                    && FIELD
                        .compare_exchange(stamp, state, AcqRel, Acquire)
                        .is_ok();
                if published && kind != UNKNOWN {
                    if let Ok(mut slot) = CLASSIFIED.lock() {
                        if slot
                            .as_ref()
                            .is_some_and(|(expected, _)| *expected == stamp)
                        {
                            if let Some((_, tx)) = slot.take() {
                                let _ = tx.try_send(());
                            }
                        }
                    }
                }
                delay = retry.after(kind, published);
            }
        }
        CoUninitialize();
    }
}
// Rows and menu items are highlighted while the keyboard stays in an editor.
// Some applications give those rows another type, but then they still say that
// they cannot take the keyboard themselves, as VS Code does with a group.
fn role(
    control: windows::Win32::UI::Accessibility::UIA_CONTROLTYPE_ID,
    focusable: bool,
) -> Role {
    use windows::Win32::UI::Accessibility::*;
    if [UIA_EditControlTypeId, UIA_ComboBoxControlTypeId].contains(&control) {
        Role::Editor
    } else if [
        UIA_ListItemControlTypeId,
        UIA_ListControlTypeId,
        UIA_MenuItemControlTypeId,
        UIA_MenuControlTypeId,
        UIA_TreeItemControlTypeId,
        UIA_TreeControlTypeId,
        UIA_DataItemControlTypeId,
    ]
    .contains(&control)
        || !focusable
    {
        Role::Suggestion
    } else {
        Role::Other
    }
}

fn clear_gestures() {
    DEFERRED_CHAR.set(None);
    HANDOFF.set(None);
    MISSED_START.set(None);
    FIRST_FOCUS_KEY.set(false);
    CARET_SOURCE.set(None);
    SELECT_ALL.set(None);
    SHIFT_TAP.set(None);
    crate::tk_ctrl_shift(false, false, true);
}

fn clear_composition() {
    clear_gestures();
    EDIT_CARET.set(None);
    crate::tk_reset();
    SHORTCUT.set(false);
}

fn reset() {
    invalidate(UNKNOWN);
}

fn invalidate(state: usize) {
    clear_composition();
    MOVES.fetch_add(1, AcqRel);
    reclassify(state);
}

fn reclassify(state: usize) {
    FIELD
        .try_update(AcqRel, Acquire, |v| Some((v.wrapping_add(8) & !7) | state))
        .ok();
    if let Some(tx) = NOTIFY.get() {
        let _ = tx.try_send(());
    }
}
unsafe extern "system" fn focus(_: HWINEVENTHOOK, _: u32, source: HWND, _: i32, _: i32, _: u32, _: u32) {
    // Counted from the event's own window. By the time this runs the focus
    // may be back where it was, and a visit that short still took its keys.
    let mut owner = 0;
    GetWindowThreadProcessId(source, &mut owner);
    if FOCUS_OWNER.replace(owner) != owner || owner == 0 {
        FOCUS_MOVES.set(FOCUS_MOVES.get().wrapping_add(1));
    }
    let active = GetForegroundWindow();
    if PREVIOUS.replace(active) != active {
        classify(active);
        reset();
    } else if active == WINDOW.get() {
        reset();
    } else {
        // The element changed, not necessarily the editor: a suggestion list
        // opening or closing arrives here after almost every letter. Protect
        // the field again and let the next key compare the two editors.
        clear_gestures();
        reclassify(UNKNOWN);
    }
    FIRST_FOCUS_KEY.set(true);
    // A program known to take the keyboard does so as it gets the focus.
    if taker(active) {
        AHEAD_STEP.set(0);
        SetTimer(WINDOW.get(), AHEAD, crate::hookwatch::AHEAD_MS[0], None);
    }
}
fn key_name(vk: u16) -> &'static str {
    match vk {
        VK_RETURN => "Enter",
        VK_ESCAPE => "Esc",
        VK_T => "T",
        _ => "key",
    }
}
unsafe extern "system" fn click(code: i32, msg: usize, data: isize) -> isize {
    if code == 0 {
        HOOK_EVENTS.set(HOOK_EVENTS.get().wrapping_add(1));
    }
    if code == 0 && matches!(msg as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN) {
        if GAME_MODE.load(Acquire) != 0 && gamelog::enabled() {
            gamelog::mouse(msg as u32, GAME_CHAT.get(), GetForegroundWindow());
        }
        if GAME_MODE.load(Acquire) == game::FOLLOW as usize {
            // A click can open the game's text box, or leave it.
            request_chat_check(Duration::from_millis(60));
            request_chat_check(Duration::from_millis(250));
        } else if CANDIDATE.get() {
            watch_candidate(Duration::from_millis(60));
        }
        if matches!(GAME_MODE.load(Acquire) as u8, game::ENTER | game::T | game::FOLLOW)
            && !GAME_CHAT.get()
            && PENDING_RANGE
                .get()
                .is_none_or(|range| range.owner.2 != GetForegroundWindow())
            && GetForegroundWindow() == PREVIOUS.get()
        {
            // Focus changes are still handled by the independent WinEvent hook.
            return CallNextHookEx(null_mut(), code, msg, data);
        }
        // Mouse-down can precede a focus change. A click in another
        // control must not discard protection of the old selection.
        if let Some(range) = PENDING_RANGE.get() {
            let target = if data != 0 {
                // WH_MOUSE_LL supplies an MSLLHOOKSTRUCT for HC_ACTION.
                WindowFromPoint((*(data as *const MSLLHOOKSTRUCT)).pt)
            } else {
                focused_control(GetForegroundWindow()).unwrap_or(null_mut())
            };
            if target.is_null() || target == range.field || IsChild(range.field, target) != 0 {
                PENDING_RANGE.set(None);
            }
        }
        reset();
        if msg as u32 == WM_LBUTTONDOWN {
            FIRST_FOCUS_KEY.set(true);
            CARET_SOURCE.set(focused_control(GetForegroundWindow()));
        }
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

// Read the offsets separately from the bounded context. Never fetch the
// entire field to find the selection.
thread_local! {
    static KEY_LIMIT: Cell<Option<Instant>> = const { Cell::new(None) };
    static RECOVERY_LIMIT: Cell<Option<Instant>> = const { Cell::new(None) };
}

// Stop ordinary sends at 32 ms. Only verified recovery may use the last 16 ms.
// An OS call can still overrun its timeout, so check again before every send.
fn work_until(ms: u64) -> Instant {
    let until = Instant::now() + Duration::from_millis(ms);
    KEY_LIMIT.get().map_or(until, |end| until.min(end))
}

unsafe fn bounded_message(
    field: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    flags: u32,
    timeout: u32,
    result: *mut usize,
) -> LRESULT {
    let ms = KEY_LIMIT.get().map_or(timeout, |end| {
        end.saturating_duration_since(Instant::now())
            .as_millis()
            .min(timeout as u128) as u32
    });
    if ms == 0 {
        return 0;
    }
    SendMessageTimeoutW(field, msg, w, l, flags, ms, result)
}

unsafe fn edit_selection(field: HWND) -> Option<(usize, usize)> {
    read_selection(field, 4)
}

unsafe fn read_selection(field: HWND, timeout: u32) -> Option<(usize, usize)> {
    use windows_sys::Win32::UI::Controls::EM_GETSEL;
    // Use the full 32-bit output parameters. The packed return value
    // loses the selection in documents longer than 65,535 units.
    let (mut start, mut end) = (u32::MAX, u32::MAX);
    let ok = bounded_message(
        field,
        EM_GETSEL,
        (&mut start as *mut u32) as usize,
        (&mut end as *mut u32) as isize,
        SMTO_BLOCK | SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
        timeout,
        null_mut(),
    );
    (ok != 0 && start <= end && end != u32::MAX).then_some((start as usize, end as usize))
}

// A native editor can still report the previous caret while processing
// the preceding key. Re-read once, without sleeping or replaying any key.
// A real move, selection, new target or failed read still breaks composition.
unsafe fn typing_selection(
    active: HWND,
    field: HWND,
    stamp: usize,
    expected: Option<(HWND, usize)>,
) -> Option<(usize, usize)> {
    let (start, end) = edit_selection(field)?;
    if start != end || !expected.is_some_and(|(h, pos)| h == field && pos.abs_diff(start) == 1) {
        return Some((start, end));
    }
    let range = read_selection(field, 2)?;
    (FIELD.load(Acquire) == stamp
        && GetForegroundWindow() == active
        && focused_control(active) == Some(field)
        && GetWindowLongW(field, GWL_STYLE) & ES_PASSWORD == 0)
        .then_some(range)
}

fn moved(field: HWND, expected: Option<(HWND, usize)>, start: usize, end: usize) -> bool {
    start != end || expected.is_some_and(|pos| pos != (field, start))
}

// A Shift used with another key must never expand a word on release.
fn shift_tap(vk: u16, up: bool, solo: bool) -> bool {
    let shift = matches!(vk, VK_LSHIFT | VK_RSHIFT | VK_SHIFT);
    if !up {
        SHIFT_TAP.set((shift && solo).then_some(vk));
        false
    } else {
        shift && SHIFT_TAP.take() == Some(vk) && solo
    }
}

unsafe fn game_key(mode: u8, vk: u16) -> u8 {
    let action = if (matches!(vk, VK_RETURN | VK_ESCAPE) || (vk == VK_T && mode == game::T))
        && !down(VK_CONTROL)
        && !down(VK_MENU)
        && !down(VK_LWIN)
        && !down(VK_RWIN)
    {
        match vk {
            VK_RETURN => game::RETURN_KEY,
            VK_ESCAPE => game::ESCAPE,
            VK_T if !down(VK_SHIFT) => game::T_KEY,
            _ => 0,
        }
    } else {
        0
    };
    if action == 0 && matches!(vk, VK_RETURN | VK_ESCAPE) {
        // A modified command belongs to the host even while chat is open.
        // Record the key as held: once the modifier is released its
        // autorepeat must not look like a fresh Enter that opens chat.
        game::hold(vk as u8);
        clear_composition();
        gamelog::note(format!("{} with a modifier goes to the game", key_name(vk)));
        return 0;
    }
    let edit = mode == game::AUTO && FIELD.load(Acquire) & 7 == CHAT_EDIT;
    let result = game::tk_game_event(mode, vk as u8, action, false, false, edit);
    if action != 0 && gamelog::enabled() {
        gamelog::note(format!(
            "{} action={action} result={result:#x} chat_before={} chat_after={}",
            key_name(vk),
            GAME_CHAT.get(),
            result & game::IN_CHAT != 0
        ));
        gamelog::probe(GetForegroundWindow(), key_name(vk));
    }
    if result & game::CHANGED != 0 {
        let chat = result & game::IN_CHAT != 0;
        let previous = GAME_CHAT.replace(chat);
        if chat != previous {
            configure_route(PREFS.get());
        }
        if chat && !previous && gamelog::enabled() {
            gamelog::note(format!(
                "chat opens; {} letter or digit presses went to the game untouched while it was closed",
                PASSED.replace(0)
            ));
        }
        if chat && !previous && mode != game::AUTO {
            // The game may have focused a different (even protected) field.
            // Warm up only on opening, never infer editability from Enter.
            reset();
            FIRST_FOCUS_KEY.set(true);
        } else if mode == game::AUTO && action == game::ESCAPE {
            invalidate(AFTER_ESCAPE);
        } else if mode == game::AUTO && action == game::RETURN_KEY {
            reset();
        } else {
            clear_composition();
        }
    }
    if action != 0 && matches!(mode, game::ENTER | game::T) {
        gamechat::advance();
        request_chat_check(Duration::from_millis(40));
    }
    if mode == game::FOLLOW {
        // Any key may open or close the text box of a game that tKey only
        // follows. A game can need more than 40 ms after Enter or Esc.
        request_chat_check(Duration::from_millis(40));
        if action != 0 {
            request_chat_check(Duration::from_millis(250));
        }
    }
    result
}

/// Compare the game's own chat state with ours shortly from now.
unsafe fn request_chat_check(after: Duration) {
    let purpose = if GAME_MODE.load(Acquire) == game::FOLLOW as usize {
        gamechat::Purpose::Follow
    } else {
        gamechat::Purpose::Compare
    };
    GAME_EXE.with_borrow(|exe| {
        gamechat::check(
            gamechat::generation(),
            PREVIOUS.get(),
            WINDOW.get(),
            GAME_CHAT.get(),
            exe,
            after,
            purpose,
        )
    });
}

/// Read the input method of an application that has no mode, to learn
/// whether it switches it off and on like a game does.
unsafe fn request_watch(after: Duration) {
    GAME_EXE.with_borrow(|exe| {
        gamechat::check(
            gamechat::generation(),
            PREVIOUS.get(),
            WINDOW.get(),
            false,
            exe,
            after,
            gamechat::Purpose::Learn,
        )
    });
}

/// The same after a key or click, at most five times a second.
unsafe fn watch_candidate(after: Duration) {
    let now = Instant::now();
    if WATCHED
        .get()
        .is_some_and(|last| now.duration_since(last) < Duration::from_millis(200))
    {
        return;
    }
    WATCHED.set(Some(now));
    request_watch(after);
}

/// The worker read "off" for the application in front, which has no mode.
pub(super) unsafe fn game_quiet(seq: u32, window: HWND) {
    if window == PREVIOUS.get() && gamechat::current(seq, window) && GAME_MODE.load(Acquire) == 0 {
        CANDIDATE.set(true);
    }
}

/// The application in front has now been seen with its input method both off
/// and on: from here on it is followed like a game, and its name is kept.
pub(super) unsafe fn game_learned(seq: u32, window: HWND, open: bool) {
    if window != PREVIOUS.get()
        || !gamechat::current(seq, window)
        || GAME_MODE.load(Acquire) != 0
    {
        return;
    }
    CANDIDATE.set(false);
    let name = GAME_EXE.with_borrow(Clone::clone);
    if name.is_empty() || PRESETS.with_borrow(|apps| apps.contains_key(&name)) {
        return;
    }
    remember_game(&name);
    gamelog::start();
    gamelog::note(format!("{name} switches its input method: followed from now, open={open}"));
    game::tk_game_reset();
    game::tk_game_sync(open);
    GAME_MODE.store(game::FOLLOW as usize, Release);
    GAME_CHAT.set(open);
    configure_route(PREFS.get());
    if !open {
        clear_composition();
    }
}

/// The application in front, which tKey took for a game by itself, has its
/// input method on and shows a text caret: an ordinary application with a
/// text field. Its name is dropped and it is typed in like any other.
pub(super) unsafe fn game_text_field(seq: u32, window: HWND) {
    if window != PREVIOUS.get()
        || !gamechat::current(seq, window)
        || GAME_MODE.load(Acquire) != game::FOLLOW as usize
    {
        return;
    }
    let name = GAME_EXE.with_borrow(Clone::clone);
    // A listed game is followed whatever it shows.
    if gamechat::known(&name) != 0 || !forget_game(&name) {
        return;
    }
    gamelog::note(format!("{name} shows a text caret: not a game, no longer followed"));
    game::tk_game_reset();
    GAME_MODE.store(0, Release);
    configure_route(PREFS.get());
    if !GAME_CHAT.replace(false) {
        // Nothing was composed while its text box was believed closed.
        reset();
        FIRST_FOCUS_KEY.set(true);
    }
}

/// Reject results from another foreground session or before a newer delimiter.
pub(super) unsafe fn game_sync(seq: u32, game_window: HWND, open: bool) {
    if game_window != PREVIOUS.get()
        || !gamechat::current(seq, game_window)
        || !matches!(GAME_MODE.load(Acquire) as u8, game::ENTER | game::T | game::FOLLOW)
        || GAME_CHAT.get() == open
    {
        return;
    }
    gamelog::note(format!("chat state corrected: game says open={open}"));
    game::tk_game_sync(open);
    GAME_CHAT.set(open);
    configure_route(PREFS.get());
    if open {
        reset();
        FIRST_FOCUS_KEY.set(true);
    } else {
        clear_composition();
    }
}

// Ask for keyboard activity notifications, or stop asking. Only counts are
// kept: the packet is never inspected and legacy input stays enabled. This is
// an optional signal and never required to install the hooks.
unsafe fn raw_keyboard(hwnd: HWND, on: bool) -> bool {
    use windows_sys::Win32::UI::Input::{
        RegisterRawInputDevices, RAWINPUTDEVICE, RIDEV_INPUTSINK, RIDEV_REMOVE,
    };
    let keyboard = RAWINPUTDEVICE {
        usUsagePage: 1, // Generic Desktop
        usUsage: 6,     // Keyboard
        dwFlags: if on { RIDEV_INPUTSINK } else { RIDEV_REMOVE },
        hwndTarget: if on { hwnd } else { null_mut() },
    };
    RegisterRawInputDevices(&keyboard, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0
}

// Watch the entire silent interval, including the gaps between ticks. Once
// a hook callback proves the keyboard is alive, stop on the window thread,
// outside the low-level callback. No recurring raw traffic while typing.
pub(super) unsafe fn watch_keyboard(hwnd: HWND, on: bool) {
    if !hwnd.is_null() && LISTENING.get() != on && raw_keyboard(hwnd, on) {
        LISTENING.set(on);
    }
}

pub(super) unsafe fn keyboard_activity() {
    if LISTENING.get() {
        if KEY_EVENTS.get() != 0 {
            watch_keyboard(WINDOW.get(), false);
        } else {
            RAW_KEYS.set(RAW_KEYS.get().saturating_add(1));
        }
    }
}

unsafe fn check_hooks() {
    // Input that neither hook saw for two intervals means Windows removed them.
    let mut last = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if GetLastInputInfo(&mut last) != 0
        && BEAT.with_borrow_mut(|beat| beat.check(last.dwTime, HOOK_EVENTS.get()))
    {
        REHOOK.set(true);
    }
    if GAME_MODE.load(Acquire) != 0 {
        game::reconcile(|vk| down(u16::from(vk)));
    }
    configure_route(PREFS.get());
}

unsafe fn taker(window: HWND) -> bool {
    !window.is_null()
        && executable(window).is_some_and(|name| {
            TAKERS.with_borrow_mut(|takers| takers.get_or_insert_with(|| load_takers()).contains(&name))
        })
}

unsafe fn load_takers() -> crate::hookwatch::Takers {
    let text = read_checked(KEY, w!("KeyboardTakers"), 64 * 1024);
    crate::hookwatch::Takers::read(&text.ok().flatten().unwrap_or_default())
}

unsafe fn learn_taker(window: HWND) {
    let Some(name) = executable(window) else {
        return;
    };
    TAKERS.with_borrow_mut(|takers| {
        let takers = takers.get_or_insert_with(|| load_takers());
        if takers.learn(&name) {
            write_string(KEY, w!("KeyboardTakers"), &takers.text());
        }
    });
}

// Input that reached Windows and neither hook: another program's hook is in
// front of ours, or ours is gone. Either way the hooks are installed again,
// which also puts them in front. That is done once for a window, so a window
// whose keys can never be seen (one that runs as administrator) costs one try.
unsafe fn watch_unseen(hwnd: HWND, front: HWND, moves: u32) {
    let tried = TRIED.get();
    if !tried.is_null() {
        if PROVEN.take() {
            // Keys came back in that window after the renewal, however long
            // the user waited before typing again: its program takes the
            // keyboard. A wrong guess only moves the hook to the front there.
            learn_taker(tried);
            TRIED.set(null_mut());
        } else if tried != front {
            TRIED.set(null_mut());
        }
    }
    let mut last = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if GetLastInputInfo(&mut last) != 0
        && UNSEEN_BEAT
            .with_borrow_mut(|beat| beat.check(last.dwTime, HOOK_EVENTS.get(), front as usize, moves))
        && TRIED.get().is_null()
        && !front.is_null()
        && front != hwnd
        && SetTimer(hwnd, UNSEEN, UNSEEN_MS, None) != 0
    {
        SUSPECT.set((front, moves));
    }
}

/// The second look at input no hook saw. The tick emptied KEY_EVENTS, so a
/// count here is a callback that was on its way when the tick looked. So was
/// a focus move counted since: the key may belong to the window before.
pub(super) unsafe fn unseen() {
    let hwnd = WINDOW.get();
    KillTimer(hwnd, UNSEEN);
    let (front, moves) = SUSPECT.replace((null_mut(), 0));
    if front.is_null()
        || KEY_EVENTS.get() != 0
        || GetForegroundWindow() != front
        || FOCUS_MOVES.get() != moves
    {
        return;
    }
    TRIED.set(front);
    PROVEN.set(false);
    REHOOK.set(true);
    PostMessageW(hwnd, WM_NULL, 0, 0);
}

/// Put the keyboard hook in front again, a few times after the focus moved
/// into a program that takes the keyboard.
pub(super) unsafe fn step_ahead() {
    let hwnd = WINDOW.get();
    KillTimer(hwnd, AHEAD);
    if !taker(GetForegroundWindow()) {
        return;
    }
    AHEAD_NOW.set(true);
    let step = AHEAD_STEP.get() + 1;
    AHEAD_STEP.set(step);
    if let Some(wait) = crate::hookwatch::AHEAD_MS.get(step) {
        SetTimer(hwnd, AHEAD, *wait, None);
    }
    // The hook is replaced before dispatch, like a renewal.
    PostMessageW(hwnd, WM_NULL, 0, 0);
}

pub(super) fn take_ahead() -> bool {
    AHEAD_NOW.replace(false)
}

pub(super) unsafe fn watchdog() {
    let tick = (WATCH_TICK.get() + 1) % crate::hookwatch::SYSTEM_TICKS;
    WATCH_TICK.set(tick);
    if tick == 0 {
        check_hooks();
    }
    // Mouse activity can keep the combined heartbeat alive indefinitely.
    let seen = KEY_EVENTS.take();
    let raw = RAW_KEYS.take();
    let hwnd = WINDOW.get();
    let front = GetForegroundWindow();
    let moves = FOCUS_MOVES.get();
    let stayed = LAST_FRONT.replace((front, moves)) == (front, moves);
    if KEY_BEAT.with_borrow_mut(|beat| beat.check(raw, seen)) {
        REHOOK.set(true);
        // The slower keyboard watch found the same thing. Learn from it too.
        if stayed && !front.is_null() && front != hwnd {
            TRIED.set(front);
            PROVEN.set(false);
        }
    }
    watch_unseen(hwnd, front, moves);
    watch_keyboard(hwnd, seen == 0);
    // Renewal runs before dispatch. Wake the next iteration even if the
    // last input has stopped and there are no other messages pending.
    if REHOOK.get() && !hwnd.is_null() {
        PostMessageW(hwnd, WM_NULL, 0, 0);
    }
}

/// A synthetic key that tKey must leave alone. Remote-desktop tools (AnyDesk,
/// TeamViewer, RDP) inject the controller's keys with SendInput, so those carry
/// LLKHF_INJECTED too and have to be composed like typed keys. What stays
/// ignored: Unicode packets (text that is already composed), anything while
/// Game Mode infers the chat from keys, and tKey's own output. An application
/// that is only followed may be an ordinary one, and no key changes what tKey
/// believes about it, so keys typed into it from another computer are handled
/// like typed ones.
fn ignored_synthetic(event: &KBDLLHOOKSTRUCT) -> bool {
    let mode = GAME_MODE.load(Acquire) as u8;
    event.flags & LLKHF_INJECTED != 0
        && (event.vkCode == u32::from(VK_PACKET)
            || SENDING.get()
            || !matches!(mode, 0 | game::FOLLOW))
}

/// One press or release that tKey sends: a character, or Backspace for unit 8.
/// Backspace carries its scan code like the real key. Remote-desktop viewers
/// such as AnyDesk forward that code and drop a key without one, so the old
/// letters stayed on the other computer next to the new ones.
fn stroke(unit: u16, release: bool) -> KEYBDINPUT {
    const BACKSPACE_SCAN: u16 = 0x0e;
    let (vk, scan, flags) = match unit {
        8 => (VK_BACK, BACKSPACE_SCAN, 0),
        _ => (0, unit, KEYEVENTF_UNICODE),
    };
    KEYBDINPUT {
        wVk: vk,
        wScan: scan,
        dwFlags: flags | if release { KEYEVENTF_KEYUP } else { 0 },
        time: 0,
        dwExtraInfo: TAG,
    }
}

/// Whether the edit starts with the temporary character that replaces a
/// selected completion. An address bar always gets it. Elsewhere the option
/// asks for it, but a native control reports its selection: with nothing
/// selected there is no completion, and a field that is full refuses the
/// character, so the Backspace sent for it would remove a letter instead.
fn temporary(address: bool, completion: bool, selection: Option<(usize, usize)>) -> bool {
    address || (completion && selection.is_none_or(|(start, end)| start != end))
}

unsafe fn process(event: &KBDLLHOOKSTRUCT, up: bool) -> bool {
    let vk = event.vkCode as u8;
    let first = !up
        && event.dwExtraInfo != TAG
        && event.flags & LLKHF_INJECTED == 0
        && GAME_MODE.load(Acquire) != 0
        && !game::tracked(vk);
    let consumed = process_key(event, up);
    if consumed && first && game::tracked(vk) {
        game::mark_consumed(vk);
    }
    consumed
}

unsafe fn process_key(event: &KBDLLHOOKSTRUCT, up: bool) -> bool {
    if event.dwExtraInfo == TAG {
        return false;
    }
    if !up
        && (PENDING_RANGE.get().is_none() || ignored_synthetic(event))
        && !matches!(
            event.vkCode as u16,
            VK_SHIFT | VK_LSHIFT | VK_RSHIFT | VK_CAPITAL
        )
    {
        DEFERRED_CHAR.set(None);
    }
    if ignored_synthetic(event) {
        HANDOFF.set(None);
        MISSED_START.set(None);
        // A foreign synthetic event invalidates the predicted caret, but
        // does not prove that the range we selected was collapsed. Keep
        // its owner and expiry until the next real key verifies the range.
        EDIT_CARET.set(None);
        CARET_SOURCE.set(None);
        SELECT_ALL.set(None);
        SHIFT_TAP.set(None);
        crate::tk_ctrl_shift(false, false, true);
        crate::tk_reset();
        return false;
    }
    let vk = event.vkCode as u16;
    if up && GAME_MODE.load(Acquire) != 0 {
        game::tk_game_event(0, vk as u8, 0, true, false, false);
    }
    // Classify before looking at macros. A first movement key must not
    // inherit the preceding app's language or any pending Shift gesture.
    let active = if up {
        PREVIOUS.get()
    } else {
        GetForegroundWindow()
    };
    if !up && PREVIOUS.replace(active) != active {
        classify(active);
        reset();
        FIRST_FOCUS_KEY.set(true);
    }
    if active.is_null() && !up {
        return false;
    }
    let mode = GAME_MODE.load(Acquire) as u8;
    if mode == 0 && !up && CANDIDATE.get() {
        watch_candidate(Duration::from_millis(40));
    }
    if mode != 0 && !up {
        let result = game_key(mode, vk);
        if result & game::COMPOSE == 0 {
            if !GAME_CHAT.get() && matches!(vk, VK_A..=VK_Z | VK_0..=VK_9) {
                PASSED.set(PASSED.get().wrapping_add(1));
            }
            return result & game::SUPPRESS_REPEAT != 0;
        }
    }
    let selected_all = if up { None } else { SELECT_ALL.take() };
    let prefs = PREFS.get();
    let (_, hot, control, shift, option) = HOTKEYS[prefs.hot];
    // Suppress auto-repeat and the matching key-up after a successful replacement.
    if vk == VK_RETURN && EXPANDED_ENTER.get() {
        if up {
            EXPANDED_ENTER.set(false);
        }
        return true;
    }
    let macros = prefs.expand && (prefs.enabled || prefs.english_macros);
    let solo = macros
        && prefs.macro_key == 2
        && matches!(vk, VK_LSHIFT | VK_RSHIFT | VK_SHIFT)
        && match vk {
            VK_LSHIFT => !down(VK_RSHIFT),
            VK_RSHIFT => !down(VK_LSHIFT),
            _ => up || !down(VK_SHIFT),
        }
        && !down(VK_CONTROL)
        && !down(VK_MENU)
        && !down(VK_LWIN)
        && !down(VK_RWIN);
    let tapped = shift_tap(vk, up, solo);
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
    if up && !tapped && hot != MODIFIERS_ONLY {
        return false;
    }
    if hot == MODIFIERS_ONLY && ctrl_shift(vk, up) {
        PostMessageW(WINDOW.get(), TOGGLE, 0, 0);
    }
    if !tapped && (up || matches!(vk, VK_LSHIFT | VK_RSHIFT | VK_SHIFT | VK_CAPITAL)) {
        return false;
    }
    // TSF belongs to the focused editor's thread, which may be different
    // from that of the top-level window. Never wait for COM from the hook.
    let field = focused_control(active);
    let defer = !field.is_some_and(|field| hook_owns(field));
    let changed = DEFERRED.replace(defer) != defer;
    let recent = HANDOFF.take();
    if changed {
        // Invalidate composition, but retain the worker's classification of
        // the same field. An actual focus change already invalidates FIELD.
        MISSED_START.set(None);
        EDIT_CARET.set(None);
        CARET_SOURCE.set(None);
        SHIFT_TAP.set(None);
        crate::tk_reset();
        FIRST_FOCUS_KEY.set(true);
    }
    let handoff = recent.filter(|&(prior, stamp, _, at)| {
        changed
            && !defer
            && field == Some(prior)
            && FIELD.load(Acquire) == stamp
            && at.elapsed() < Duration::from_millis(400)
    });
    let mut caret_source = CARET_SOURCE.take().or(handoff.map(|token| token.0));
    let first = FIRST_FOCUS_KEY.take();
    let missed = MISSED_START.take();
    if let Some(range) = PENDING_RANGE.get() {
        // Navigation or an explicit selection belongs to the user.
        if matches!(vk, VK_ESCAPE | VK_PRIOR..=VK_DOWN) || (vk == VK_A && down(VK_CONTROL)) {
            if focused_control(active) == Some(range.field) {
                PENDING_RANGE.set(None);
            }
            DEFERRED_CHAR.set(None);
        } else if !matches!(
            vk,
            VK_TAB
                | VK_CONTROL
                | VK_MENU
                | VK_LCONTROL
                | VK_RCONTROL
                | VK_LMENU
                | VK_RMENU
                | VK_LWIN
                | VK_RWIN
                | VK_SHIFT
                | VK_LSHIFT
                | VK_RSHIFT
                | VK_CAPITAL
        ) && focused_control(active) == Some(range.field)
        {
            PENDING_RANGE.set(None);
            let held = DEFERRED_CHAR.take();
            // Expiry ends suppression of commands, not our verified cleanup.
            // Unknown is not proof that the selection went away.
            let restored = range.restore(4, true);
            let now = Instant::now();
            let plain = !down(VK_CONTROL) && !down(VK_MENU) && !down(VK_LWIN) && !down(VK_RWIN);
            if !restored && focused_control(active) == Some(range.field) && GetForegroundWindow() == active {
                if now < range.expires {
                    // Do not overwrite a selection made by tKey. Do not
                    // intercept shortcuts or an unrelated control's keys.
                    crate::tk_reset();
                    if plain
                        && matches!(vk, VK_BACK|VK_DELETE|VK_SPACE|VK_RETURN|VK_0..=VK_9|VK_A..=VK_Z|VK_NUMPAD0..=VK_DIVIDE|VK_OEM_1..=VK_OEM_3|VK_OEM_4..=VK_OEM_8|VK_OEM_102)
                    {
                        PENDING_RANGE.set(Some(range));
                        match held {
                            // Backspace removes the last held character
                            // instead of being applied after it.
                            Some(mut keys) if vk == VK_BACK && !keys.units.is_empty() => {
                                keys.units.pop();
                                DEFERRED_CHAR.set((!keys.units.is_empty()).then_some(keys));
                            }
                            _ => {
                                DEFERRED_CHAR.set(held);
                                if !defer {
                                    defer_printable(range, event);
                                }
                            }
                        }
                        return true;
                    }
                } else if now < range.expires + PENDING_GRACE && plain {
                    // The editor is still unresponsive after the guard. A key
                    // passed now would be applied after our queued selection
                    // and replace the vowel. Hold printable keys only.
                    PENDING_RANGE.set(Some(range));
                    if vk == VK_BACK {
                        if let Some(mut keys) = held {
                            keys.units.pop();
                            DEFERRED_CHAR.set((!keys.units.is_empty()).then_some(keys));
                            crate::tk_reset();
                            return true;
                        }
                    }
                    let waiting = held.is_some();
                    DEFERRED_CHAR.set(held);
                    if !defer && defer_printable(range, event) {
                        crate::tk_reset();
                        return true;
                    }
                    if !waiting {
                        // Nothing was held: a command keeps its old behaviour.
                        DEFERRED_CHAR.set(None);
                    } else {
                        // Never let a key overtake characters still held.
                        return true;
                    }
                }
            } else if restored {
                if let Some(held) = held {
                    // The editor answered: write the held characters before
                    // this key, so the order the user typed is kept.
                    let bounds = read_selection(range.field, 4);
                    if insert_deferred(range, held, bounds) {
                        crate::tk_reset();
                    }
                }
            }
        }
    }
    let mut expected = EDIT_CARET.take();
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
    // The hotkey and cleanup of a selection left by an earlier failed
    // edit remain available, but do not plan a new edit on the other path.
    if defer {
        let stamp = FIELD.load(Acquire);
        if let Some(field) = field.filter(|_| {
            active != WINDOW.get()
                && stamp & 3 == 0
                && !SHORTCUT.get()
                && matches!(vk, VK_A | VK_E | VK_I | VK_O | VK_U | VK_Y)
                && !ctrl
                && !alt
                && !down(VK_SHIFT)
                && !down(VK_LWIN)
                && !down(VK_RWIN)
                && GetKeyState(VK_CAPITAL as i32) & 1 == 0
        }) {
            let mut class = [0; 16];
            let n = GetClassNameW(field, class.as_mut_ptr(), class.len() as i32);
            if n == 4
                && native_class(&class[..4])
                && IsWindowUnicode(field) != 0
                && GetWindowLongW(field, GWL_STYLE) & (ES_PASSWORD | ES_READONLY | ES_NUMBER) == 0
            {
                HANDOFF.set(Some((field, stamp, vk + 32, Instant::now())));
            }
        }
        return false;
    }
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
    if matches!(vk, VK_PRIOR..=VK_DOWN) && !alt && !down(VK_LWIN) && !down(VK_RWIN) {
        crate::tk_reset();
        if !down(VK_SHIFT) {
            CARET_SOURCE.set(focused_control(active));
        }
        return false;
    }
    if ctrl || alt || down(VK_LWIN) || down(VK_RWIN) {
        if macros
            && vk == VK_A
            && ctrl
            && !alt
            && !down(VK_SHIFT)
            && !down(VK_LWIN)
            && !down(VK_RWIN)
            && active != WINDOW.get()
        {
            let stamp = FIELD.load(Acquire);
            if stamp & 3 == 0 {
                SELECT_ALL.set(Some(stamp));
            }
        }
        crate::tk_reset();
        // A shortcut can invalidate a TSF handoff but never proves that
        // the next control is a URL bar (Ctrl+L also aligns text).
        SHORTCUT.set((ctrl && matches!(vk, VK_L | VK_T | VK_E)) || (alt && vk == VK_D));
        return false;
    }
    let enter = vk == VK_RETURN
        && macros
        && prefs.macro_key == 1
        && !down(VK_SHIFT)
        && active != WINDOW.get();
    if matches!(vk, VK_TAB | VK_ESCAPE | VK_F6) || (vk == VK_RETURN && !enter) {
        reset();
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
        // Space ends a word, not the sequence of physical caret advances.
        // Losing the prediction here made the first stale position of the
        // next word look valid and reset that word on its second letter.
        if let Some((owner, pos)) = expected {
            if field == Some(owner) && matches!(FIELD.load(Acquire) & 3, 0 | ADDRESS) {
                EDIT_CARET.set(pos.checked_add(1).map(|p| (owner, p)));
            }
        }
        return false;
    }
    // A mouse-down can precede the focus change. A new control must never
    // inherit a correction request, but can start a new word once classified.
    let target_before = if (first || caret_source.is_some()) && active != WINDOW.get() {
        let Some(target) = focused_control(active) else {
            crate::tk_reset();
            return false;
        };
        if caret_source.is_some_and(|source| source != target) {
            reset();
            caret_source = None;
        }
        Some(target)
    } else {
        None
    };
    let mut stamp = FIELD.load(Acquire);
    if stamp & 3 == UNKNOWN {
        // Only a second letter still awaiting the very same classification
        // gets more time. Never infer that a slow field is a normal one.
        let follow_up = missed.is_some_and(|(field, prior, at)| {
            prior == stamp
                && at.elapsed() < Duration::from_millis(400)
                && (VK_A..=VK_Z).contains(&vk)
                && focused_control(active) == Some(field)
        });
        let word = active != WINDOW.get() && crate::INPUT.with_borrow(|e| e.composing());
        if target_before.is_some() || follow_up || word {
            // Losing this race drops the word that is being typed. Excel needs
            // about 30 ms to answer for the editor it opens on a cell.
            let budget = Duration::from_millis(if follow_up || word { 36 } else { 8 });
            stamp = await_classification(stamp, budget);
        }
    }
    let kind = stamp & 3;
    if active != WINDOW.get() && (kind == PASSWORD || kind == UNKNOWN) {
        crate::tk_reset();
        if kind == UNKNOWN {
            if let Some(field) = target_before {
                if prefs.enabled
                    && (VK_A..=VK_Z).contains(&vk)
                    && !down(VK_SHIFT)
                    && FIELD.load(Acquire) == stamp
                {
                    MISSED_START.set(Some((field, stamp, Instant::now())));
                }
            }
            if let Some(tx) = NOTIFY.get() {
                let _ = tx.try_send(());
            }
        }
        return false;
    }
    let editor = EDITOR.load(Acquire);
    if active != WINDOW.get() && WORD_EDITOR.replace(editor) != editor {
        expected = None;
        crate::tk_reset();
    }
    let thread = GetWindowThreadProcessId(active, null_mut());
    let mut info: GUITHREADINFO = zeroed();
    info.cbSize = size_of::<GUITHREADINFO>() as u32;
    if GetGUIThreadInfo(thread, &mut info) == 0 || info.hwndFocus.is_null() {
        crate::tk_reset();
        return false;
    }
    if target_before
        .is_some_and(|target| target != info.hwndFocus || active != GetForegroundWindow())
    {
        crate::tk_reset();
        return false;
    }
    let native;
    let mut caret = None;
    let mut native_range = None;
    let mut cleared = selected_all == Some(stamp);
    {
        let mut cls = [0; 64];
        let size = GetClassNameW(info.hwndFocus, cls.as_mut_ptr(), 64);
        native = native_class(&cls[..size as usize]);
        if native && GetWindowLongW(info.hwndFocus, GWL_STYLE) & ES_PASSWORD != 0 {
            crate::tk_reset();
            return false;
        }
        if native {
            // A bar or completion setting changes how to deliver text, not
            // whether the control can silently move its insertion point.
            let field = info.hwndFocus;
            if let Some((start, end)) = typing_selection(active, field, stamp, expected) {
                let inline = (kind == ADDRESS || prefs.completion)
                    && start != end
                    && expected == Some((field, start));
                if !inline && moved(field, expected, start, end) {
                    crate::tk_reset();
                }
                if size == 4 && !prefs.completion && kind == 0 {
                    cleared = start == 0 || (start == 1 && end == 1);
                }
                caret = Some(start);
                native_range = Some((start, end));
            } else if expected.is_some() || size == 4 {
                crate::tk_reset();
                return false;
            }
        }
    }
    if macros && vk == VK_BACK && cleared && active != WINDOW.get() && kind == 0 {
        crate::tk_reset();
        EDIT_CARET.set(caret.map(|_| (info.hwndFocus, 0)));
        return false;
    }
    let mut state = [0; 256];
    state[VK_SHIFT as usize] = if down(VK_SHIFT) { 128 } else { 0 };
    state[VK_CAPITAL as usize] = (GetKeyState(VK_CAPITAL as i32) & 1) as u8;
    let mut text = [0; 8];
    if special || enter || tapped {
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
    let address = kind == ADDRESS;
    if special && address {
        crate::tk_reset();
        return false;
    }
    let code = if enter {
        crate::MACRO_ENTER
    } else if tapped {
        crate::MACRO_SHIFT
    } else if special {
        EXTRA_KEYS.set(EXTRA_KEYS.get() | (1 << (vk - VK_F5)));
        0x110000 + (vk - VK_F8) as u32
    } else {
        text[0] as u32
    };
    let correcting = caret_source == Some(info.hwndFocus)
        && prefs.enabled
        && kind == 0
        && !address
        && active != WINDOW.get()
        && !special
        && !tapped
        && !enter
        && !down(VK_SHIFT)
        && crate::tk_caret_tone(code);
    // A missed first character may be recovered only in a newly
    // classified, ordinary, one-letter native field. Do not cache or
    // replay the original key, or infer history in existing documents.
    if !correcting
        && native
        && prefs.enabled
        && kind == 0
        && !address
        && !special
        && !tapped
        && !enter
        && active != WINDOW.get()
        && !prefs.autocorrect
        && !prefs.capitalize
        && !prefs.expand
        && missed.is_some_and(|(field, generation, time)| {
            field == info.hwndFocus
                && generation & !7 == stamp & !7
                && time.elapsed() < Duration::from_millis(400)
        })
        && IsWindowUnicode(info.hwndFocus) != 0
        && edit_selection(info.hwndFocus) == Some((1, 1))
    {
        let field = info.hwndFocus;
        let source = NativeRead::Prefix {
            left: 1,
            rich: false,
        };
        let until = work_until(8);
        if let Some(one) = source.read(field, stamp, until) {
            let unit = one.units[0];
            if one.units[1] == 0
                && unit <= 127
                && (unit as u8).is_ascii_alphabetic()
                && source.read(field, stamp, until) == Some(one)
                && edit_selection(field) == Some((1, 1))
                && FIELD.load(Acquire) == stamp
                && GetForegroundWindow() == active
                && focused_control(active) == Some(field)
            {
                crate::INPUT.with_borrow_mut(|e| {
                    if e.key(unit as u32, false, false).is_some() {
                        e.reset();
                    }
                });
            }
        }
    }
    let typed = if !correcting
        && native_range.is_some()
        && prefs.enabled
        && active != WINDOW.get()
        && IsWindowUnicode(info.hwndFocus) != 0
    {
        crate::INPUT.with_borrow(|e| e.replacement_source(code))
    } else {
        None
    };
    let mut confirm = None;
    let result = if correcting {
        let change = correction(info.hwndFocus, stamp, code, handoff.map(|token| token.2));
        crate::tk_reset();
        let Some((edit, position, check)) = change else {
            return false;
        };
        confirm = check;
        caret = position;
        Some(edit)
    } else {
        crate::INPUT.with_borrow_mut(|e| e.key(code, address, false))
    };
    let Some(edit) = result else {
        if enter {
            reset();
        } else if tapped {
            EDIT_CARET.set(caret.map(|start| (info.hwndFocus, start)));
        } else if vk == VK_BACK {
            // Backspace is executed by the control after this callback.
            // Predict only a single unit in an uninterrupted composition.
            // A selection, a different target, or a different resulting
            // position on the next key invalidates the prediction.
            let field = info.hwndFocus;
            if native && kind == 0 && !address && prefs.enabled {
                if let Some(pos) = caret.filter(|&pos| {
                    pos > 0
                        && expected == Some((field, pos))
                        && FIELD.load(Acquire) == stamp
                        && edit_selection(field) == Some((pos, pos))
                }) {
                    EDIT_CARET.set(Some((field, pos - 1)));
                }
            }
        } else if !special {
            EDIT_CARET.set(caret.map(|start| (info.hwndFocus, start + 1)));
        }
        return special;
    };
    // Once Enter has matched, never forward it as a chat send, even if
    // the target moves or refuses the replacement.
    if enter {
        EXPANDED_ENTER.set(true);
    }
    if let Some(start) = caret {
        let Some(left) = start.checked_sub(edit.erase) else {
            crate::tk_reset();
            return enter;
        };
        EDIT_CARET.set(Some((info.hwndFocus, left + edit.count)));
    }
    if edit.count == 0 && edit.erase == 0 {
        return true;
    }
    // A tone or shape change can race with an application completion.
    // Compare with what we typed, including the unchanged part of the word.
    if let Some((word, len)) =
        typed.filter(|(_, len)| edit.erase > 0 && edit.erase <= *len)
    {
        let field = info.hwndFocus;
        let mut check = || -> Option<()> {
            let (pos, end) = edit_selection(field)?;
            if native_range != Some((pos, end))
                || pos < len
                || GetWindowLongW(field, GWL_STYLE) & (ES_READONLY | ES_PASSWORD | ES_NUMBER) != 0
            {
                return None;
            }
            let mut cls = [0; 32];
            let rich = GetClassNameW(field, cls.as_mut_ptr(), 32) != 4;
            let until = work_until(24);
            let (source, context) = if pos <= CARET_BUFFER - 2 {
                let source = NativeRead::Prefix { left: pos, rich };
                (source, source.read(field, stamp, until)?)
            } else if pos != end {
                let context = request_context(
                    field, stamp, true, Anchor::BeforeCompletion, until.min(work_until(5)),
                )?;
                (NativeRead::Automation, context)
            } else {
                let line = NativeRead::Line(pos);
                let direct = if !rich && GetWindowLongW(field, GWL_STYLE) & ES_MULTILINE != 0 {
                    line.read(field, stamp, until)
                } else {
                    None
                };
                if let Some(context) = direct {
                    (line, context)
                } else {
                    // No unbounded WM_GETTEXT for a late caret. Keep the
                    // initial probe short on the ordinary typing path.
                    let probe = until.min(Instant::now() + Duration::from_millis(5));
                    let Some(context) = request_context(field, stamp, true, Anchor::Caret, probe) else {
                        // Do not send global Backspaces for an unreadable
                        // native field. Only address an uninterrupted word
                        // typed here, with the exact predicted caret and
                        // evidence of an undoable edit in the same control.
                        if expected != Some((field, pos))
                            || FIELD.load(Acquire) != stamp
                            || edit_selection(field) != Some((pos, pos))
                            || GetWindowLongW(field, GWL_STYLE)
                                & (ES_READONLY | ES_PASSWORD | ES_NUMBER)
                                != 0
                        {
                            return None;
                        }
                        let length = edited_length(field, until)?;
                        if length < pos {
                            return None;
                        }
                        caret = Some(pos);
                        if edit.erase == edit.count {
                            confirm = Some((Evidence::Typing { length }, until));
                        }
                        return Some(());
                    };
                    if context.left != CARET_BUFFER - 2 {
                        return None;
                    }
                    (NativeRead::Automation, context)
                }
            };
            if context.left < len || context.units[context.left - len..context.left] != word[..len]
            {
                return None;
            }
            caret = Some(pos);
            // replace_native selects exactly as many units as it writes.
            // Other edits and inline completions use the checked batch.
            if pos == end && edit.erase == edit.count {
                confirm = Some((Evidence::Snapshot(source, context), until));
            }
            Some(())
        };
        if check().is_none() {
            EDIT_CARET.set(None);
            crate::tk_reset();
            return false;
        }
    }
    if let (Some(pending), Some(pos)) = (confirm, caret) {
        let applied = replace_native(
            active,
            info.hwndFocus,
            stamp,
            pos,
            pending,
            &edit.units[..edit.count],
        );
        if !applied {
            EDIT_CARET.set(None);
            crate::tk_reset();
        }
        return applied;
    }
    let mut units = [0; 2 * crate::CAPACITY + 2];
    let n = crate::sequence(
        temporary(address, prefs.completion && !correcting, native_range),
        edit.erase,
        &edit.units[..edit.count],
        &mut units,
    );
    let mut batch: [INPUT; 4 * crate::CAPACITY + 4] = zeroed();
    for (i, &unit) in units[..n].iter().enumerate() {
        for release in 0..2 {
            let entry = &mut batch[2 * i + release];
            entry.r#type = INPUT_KEYBOARD;
            entry.Anonymous.ki = stroke(unit, release != 0);
        }
    }
    // A completion or programmatic selection may arrive during batch
    // preparation. Never apply a deletion to a different range.
    if edit.erase > 0
        && native
        && (native_range.is_none()
            || edit_selection(info.hwndFocus) != native_range
            || GetWindowLongW(info.hwndFocus, GWL_STYLE) & (ES_PASSWORD | ES_READONLY | ES_NUMBER) != 0)
    {
        EDIT_CARET.set(None);
        crate::tk_reset();
        return enter;
    }
    let target = info.hwndFocus;
    if active != GetForegroundWindow()
        || GetGUIThreadInfo(thread, &mut info) == 0
        || info.hwndFocus != target
        || !hook_owns(target)
        || FIELD.load(Acquire) != stamp
    {
        crate::tk_reset();
        return enter;
    }
    if GAME_MODE.load(Acquire) != 0 && !GAME_CHAT.get() {
        gamelog::note(format!("WRONG: tKey typed {n} units while the game's chat was closed"));
    }
    SENDING.set(true);
    let sent = SendInput((2 * n) as u32, batch.as_ptr(), size_of::<INPUT>() as i32);
    SENDING.set(false);
    if sent != 2 * n as u32 {
        crate::tk_reset();
    }
    enter || (sent != 0 && !tapped)
}
unsafe extern "system" fn key(code: i32, msg: usize, data: isize) -> isize {
    if code == 0 {
        HOOK_EVENTS.set(HOOK_EVENTS.get().wrapping_add(1));
        KEY_EVENTS.set(KEY_EVENTS.get().wrapping_add(1));
        let tried = TRIED.get();
        if !tried.is_null() && !PROVEN.get() && GetForegroundWindow() == tried {
            PROVEN.set(true);
        }
    }
    if code == 0 && data != 0 {
        let start = Instant::now();
        let event = &*(data as *const KBDLLHOOKSTRUCT);
        let up = matches!(msg as u32, WM_KEYUP | WM_SYSKEYUP);
        // WH_KEYBOARD_LL runs before Windows updates the asynchronous key
        // state. A fresh physical press can repair a missing release.
        if !up
            && GAME_MODE.load(Acquire) != 0
            && event.dwExtraInfo != TAG
            && event.flags & LLKHF_INJECTED == 0
            && game::can_reconcile(event.vkCode as u8)
            && !down(event.vkCode as u16)
        {
            game::tk_game_event(0, event.vkCode as u8, 0, true, false, false);
        }
        let old = KEY_LIMIT.replace(Some(start + Duration::from_millis(32)));
        let recovery = RECOVERY_LIMIT.replace(Some(start + Duration::from_millis(48)));
        let handled = process(event, up);
        RECOVERY_LIMIT.set(recovery);
        KEY_LIMIT.set(old);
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
        HOT.set(false);
        EXTRA_KEYS.set(0);
        EXPANDED_ENTER.set(false);
        refresh_target();
        !self.0.is_null() && !self.1.is_null()
    }
}
impl Hooks {
    /// Put the keyboard hook in front of one that another program installed
    /// after ours. The new hook is there before the old one goes, so no key
    /// passes unseen. Callbacks only run from the message loop, which this is
    /// not, so no key is handled twice either. Nothing was missed, and the
    /// state of the word being typed stays as it is.
    pub unsafe fn ahead(&mut self, module: HINSTANCE) {
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(key), module, 0);
        if !hook.is_null() {
            UnhookWindowsHookEx(self.0);
            self.0 = hook;
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_that_cannot_take_the_keyboard_is_a_suggestion() {
        use windows::Win32::UI::Accessibility::*;
        // VS Code reports a suggestion as a group, Zalo its message box.
        assert!(role(UIA_GroupControlTypeId, false) == Role::Suggestion);
        assert!(role(UIA_GroupControlTypeId, true) == Role::Other);
        assert!(role(UIA_ListItemControlTypeId, true) == Role::Suggestion);
        for focusable in [false, true] {
            assert!(role(UIA_EditControlTypeId, focusable) == Role::Editor);
        }
    }

    #[test]
    fn the_temporary_character_does_not_end_a_word() {
        let mut units = [0; 4];
        assert_eq!(crate::sequence(true, 1, &[0xe0], &mut units), 4);
        assert!(char::from_u32(units[0].into()).is_some_and(char::is_alphabetic));
        assert_eq!(units[1..], [8, 8, 0xe0]);
    }

    #[test]
    fn a_native_field_with_nothing_selected_gets_no_temporary_character() {
        // The selection is unknown outside native controls: keep the option.
        assert!(temporary(false, true, None));
        assert!(temporary(false, true, Some((3, 9))));
        assert!(!temporary(false, true, Some((10, 10))));
        assert!(!temporary(false, false, None));
        // An address bar completes after the selection was read.
        assert!(temporary(true, false, Some((10, 10))));
    }

    #[test]
    fn backspace_is_sent_with_its_scan_code() {
        for release in [false, true] {
            let up = if release { KEYEVENTF_KEYUP } else { 0 };
            let key = stroke(8, release);
            assert_eq!((key.wVk, key.wScan, key.dwFlags), (VK_BACK, 0x0e, up));
            assert_eq!(key.dwExtraInfo, TAG);
            let key = stroke(0x1ea1, release);
            let text = KEYEVENTF_UNICODE | up;
            assert_eq!((key.wVk, key.wScan, key.dwFlags), (0, 0x1ea1, text));
        }
    }
}
