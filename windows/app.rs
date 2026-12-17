// SPDX-License-Identifier: GPL-2.0-or-later
use std::{
    cell::{Cell, RefCell},
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::GetModuleHandleW, Registry::*},
        UI::{
            Controls::{
                Dialogs::*, DRAWITEMSTRUCT, EM_SETCUEBANNER, ODS_FOCUS, ODS_NOFOCUSRECT,
                ODS_SELECTED,
            },
            Input::KeyboardAndMouse::*,
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
};
#[path = "input.rs"]
mod input;
#[path = "updater.rs"]
mod updater;
const TOGGLE: u32 = WM_APP + 2;
const UPDATE_TRAY: u32 = WM_APP + 3;
const TRAY: u32 = WM_APP + 1;

const MODE: usize = 101;
const TELEX: usize = 102;
const VNI: usize = 103;
const LOCATION: usize = 104;
const MODERN: usize = 105;
const HIDE: usize = 106;
const QUIT: usize = 107;
const OPEN: usize = 108;
const EDIT: usize = 109;
const CLASS: *const u16 = w!("tKeyPanel");
const KEY: *const u16 = w!("Software\\tKey");
#[derive(Clone, Copy, Default)]
struct Prefs {
    enabled: bool,
    vni: bool,
    modern: bool,
    literal: bool,
    hot: usize,
    free: bool,
    expand: bool,
    allow_only: bool,
    automatic: bool,
    preload: bool,
}

const LOGIN: usize = 111;
const FREE: usize = 112;
const EXPAND: usize = 113;
const HOTKEY: usize = 114;
const ABBR: usize = 115;
const VALUE: usize = 116;
const ADD: usize = 117;
const LIST: usize = 118;
const REMOVE: usize = 119;
const EXCLUSIONS: usize = 120;
const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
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
    static PAIRS:RefCell<Vec<(String,String)>>=const{RefCell::new(Vec::new())};
    static EXCLUDED:RefCell<Vec<String>>=const{RefCell::new(Vec::new())};
    static WINDOW:Cell<HWND>=const{Cell::new(null_mut())};
    static PREFS:Cell<Prefs>=Cell::new(Prefs::default());
    static DPI:Cell<i32>=const{Cell::new(96)};
    static FONTS:Cell<[HFONT;8]>=const{Cell::new([null_mut();8])};
    static TASKBAR:Cell<u32>=const{Cell::new(0)};
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn px(n: i32) -> i32 {
    (n * DPI.get() + 48) / 96
}
fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: px(x),
        top: px(y),
        right: px(x + w),
        bottom: px(y + h),
    }
}
unsafe fn load(name: &str, fallback: bool) -> bool {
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
        v != 0
    } else {
        fallback
    }
}
unsafe fn tray(cmd: u32) {
    let mut data: NOTIFYICONDATAW = zeroed();
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = WINDOW.get();
    data.uID = 1;
    data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    data.uCallbackMessage = TRAY;
    let excluded = input::excluded();
    let resource = if PREFS.get().enabled && !excluded {
        2
    } else {
        3
    };
    data.hIcon = LoadImageW(
        GetModuleHandleW(null()),
        std::ptr::without_provenance(resource),
        IMAGE_ICON,
        GetSystemMetrics(SM_CXSMICON),
        GetSystemMetrics(SM_CYSMICON),
        LR_SHARED,
    );
    let tip = wide(if excluded {
        "tKey • Ứng dụng loại trừ"
    } else if PREFS.get().enabled {
        "tKey • Tiếng Việt"
    } else {
        "tKey • Gõ nguyên văn"
    });
    data.szTip[..tip.len()].copy_from_slice(&tip);
    Shell_NotifyIconW(cmd, &data);
}
unsafe fn apply(p: Prefs) {
    let old = PREFS.replace(p);
    if old.allow_only != p.allow_only {
        input::refresh_target();
    }
    if old.vni != p.vni && SAMPLE.get() {
        show_sample();
    }
    crate::tk_configure(p.vni, p.modern, p.literal);
    crate::tk_options(p.free, p.expand);
    PAIRS.with_borrow(|pairs| {
        crate::INPUT.with_borrow_mut(|e| {
            for (k, v) in pairs {
                e.add(k, v);
            }
        })
    });
    for (name, value) in [
        ("Enabled", p.enabled as u32),
        ("UpdateCheck", p.automatic as u32),
        ("UpdateDownload", p.preload as u32),
        ("VNI", p.vni as u32),
        ("Modern", p.modern as u32),
        ("Literal", p.literal as u32),
        ("Hot", p.hot as u32),
        ("Free", p.free as u32),
        ("Expand", p.expand as u32),
        ("AllowOnly", p.allow_only as u32),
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
    tray(NIM_MODIFY);
    RedrawWindow(
        WINDOW.get(),
        null(),
        null_mut(),
        RDW_INVALIDATE | RDW_ALLCHILDREN,
    );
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
        MODE => p.enabled = !p.enabled,
        TELEX => p.vni = false,
        VNI => p.vni = true,
        LOCATION => p.literal = !p.literal,
        MODERN => p.modern = !p.modern,
        NAV..=LAST_NAV => return go(id - NAV),
        METHOD_LINK | MACRO_LINK => return go(1),
        CODE_LINK => return go(2),
        APPS_LINK => return go(4),
        VI | EN => p.enabled = id == VI,
        BLOCK | ALLOW => p.allow_only = id == ALLOW,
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
        REMOVE_APP => {
            let index = SendMessageW(child(APP_LIST), LB_GETCURSEL, 0, 0) as usize;
            let mut names = EXCLUDED.with_borrow(Clone::clone);
            if index < names.len() {
                names.remove(index);
                save_apps(names);
            }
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
            let menu = CreatePopupMenu();
            for (i, hot) in HOTKEYS.iter().enumerate() {
                let flags = if i == p.hot { MF_CHECKED } else { MF_STRING };
                AppendMenuW(menu, flags, i + 1, wide(hot.0).as_ptr());
            }
            let mut anchor: RECT = zeroed();
            GetWindowRect(child(HOTKEY), &mut anchor);
            let choice = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTALIGN,
                anchor.right,
                anchor.bottom,
                0,
                hwnd,
                null(),
            ) as usize;
            DestroyMenu(menu);
            if !(1..=HOTKEYS.len()).contains(&choice) {
                return;
            }
            // The menu runs a nested message loop. Preserve any mode changes.
            p = PREFS.get();
            p.hot = choice - 1;
            SetWindowTextW(child(HOTKEY), wide(HOTKEYS[p.hot].0).as_ptr());
        }
        LOGIN => toggle_login(),
        FREE => p.free = !p.free,
        EXPAND => p.expand = !p.expand,
        ADD => {
            let key = text(ABBR).trim().to_ascii_lowercase();
            let val = text(VALUE);
            if !crate::INPUT.with_borrow_mut(|e| e.add(&key, &val)) {
                return message("Dùng 1–16 chữ cái A–Z hoặc số. Nội dung dài tối đa 60 ký tự.");
            }
            PAIRS.with_borrow_mut(|items| {
                items.retain(|(k, _)| k != &key);
                items.push((key, val));
                items.sort();
            });
            p.expand = true;
            sync_pairs(true);
        }
        REMOVE => {
            let selected = SendMessageW(child(LIST), LB_GETCURSEL, 0, 0) as usize;
            if PAIRS.with_borrow(|pairs| selected >= pairs.len()) {
                return;
            }
            PAIRS.with_borrow_mut(|pairs| pairs.remove(selected));
            sync_pairs(true);
            SetFocus(child(ABBR));
        }
        OPEN => return show(hwnd),
        HIDE => {
            ShowWindow(hwnd, SW_HIDE);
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
    let mut size = 0;
    if RegGetValueW(
        HKEY_CURRENT_USER,
        subkey,
        name,
        RRF_RT_REG_SZ,
        null_mut(),
        null_mut(),
        &mut size,
    ) != 0
        || size > 1024 * 1024
    {
        return String::new();
    }
    let mut buf = vec![0u16; (size as usize / 2) + 1];
    if RegGetValueW(
        HKEY_CURRENT_USER,
        subkey,
        name,
        RRF_RT_REG_SZ,
        null_mut(),
        buf.as_mut_ptr().cast(),
        &mut size,
    ) != 0
    {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..size as usize / 2])
        .trim_end_matches('\0')
        .to_string()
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
    picker.lpstrTitle = w!("Chọn ứng dụng để gõ nguyên văn");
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
    let mut names = EXCLUDED.with_borrow(Clone::clone);
    let mut running = Vec::<String>::new();
    EnumWindows(Some(collect_apps), &mut running as *mut _ as LPARAM);
    running.sort();
    running.dedup();
    running.retain(|app| !names.contains(app));
    let menu = CreatePopupMenu();
    AppendMenuW(menu, MF_STRING, 1, w!("Chọn tệp .exe…"));
    for (apps, title, offset) in [
        (&names, "Trong danh sách · Chọn để gỡ", 2),
        (&running, "Đang chạy · Chọn để thêm", 2 + names.len()),
    ] {
        if apps.is_empty() {
            continue;
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_GRAYED, 0, wide(title).as_ptr());
        for (i, name) in apps.iter().enumerate() {
            let text = wide(&name.replace('&', "&&"));
            AppendMenuW(menu, MF_STRING, offset + i, text.as_ptr());
        }
    }
    let mut anchor: RECT = zeroed();
    GetWindowRect(child(EXCLUSIONS), &mut anchor);
    let choice = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTALIGN,
        anchor.right,
        anchor.bottom,
        0,
        WINDOW.get(),
        null(),
    ) as usize;
    DestroyMenu(menu);
    match choice {
        0 => return,
        1 => {
            let Some(name) = choose_executable() else {
                return;
            };
            if names.contains(&name) {
                return;
            }
            names.push(name);
        }
        n if n - 2 < names.len() => {
            names.remove(n - 2);
        }
        n => {
            let Some(name) = running.get(n - 2 - names.len()) else {
                return;
            };
            names.push(name.clone());
        }
    }
    save_apps(names);
}
unsafe fn save_apps(mut names: Vec<String>) {
    names.sort();
    if !write_string(KEY, w!("ExcludedApps"), &names.join("\n")) {
        return message("Không lưu được danh sách ứng dụng loại trừ.");
    }
    EXCLUDED.replace(names);
    input::refresh_target();
    sync_apps();
    redraw();
}
unsafe fn show_pairs() {
    let visible = PAGE.get() == 1 && PAIRS.with_borrow(|items| !items.is_empty());
    for id in [LIST, REMOVE] {
        ShowWindow(child(id), if visible { SW_SHOW } else { SW_HIDE });
    }
}

unsafe fn sync_pairs(save: bool) {
    let list = child(LIST);
    SendMessageW(list, LB_RESETCONTENT, 0, 0);
    let pairs = PAIRS.with_borrow(Clone::clone);
    let mut value = String::new();
    for (k, v) in pairs {
        value.push_str(&format!("{k}\t{v}\n"));
        SendMessageW(
            list,
            LB_ADDSTRING,
            0,
            wide(&format!("{k}   →   {v}")).as_ptr() as isize,
        );
    }
    if save && !write_string(KEY, w!("Pairs"), &value) {
        message("Không lưu được danh sách gõ tắt.");
    }
    SetWindowTextW(child(ABBR), w!(""));
    SetWindowTextW(child(VALUE), w!(""));
    show_pairs();
}

const fn rgb(hex: u32) -> u32 {
    ((hex & 255) << 16) | (hex & 0xff00) | (hex >> 16)
}
const WHITE: u32 = 0xffffff;
unsafe fn fill(dc: HDC, r: RECT, color: u32) {
    SetDCBrushColor(dc, color);
    FillRect(dc, &r, GetStockObject(DC_BRUSH));
}

// Only the curved edges need fractional coverage. FillRect also covers the
// final row and column, which GDI RoundRect with a null pen leaves unpainted.
unsafe fn card(dc: HDC, r: RECT, color: u32, radius: i32, bg: u32) {
    let rad = px(radius)
        .min((r.right - r.left) / 2)
        .min((r.bottom - r.top) / 2);
    fill(
        dc,
        RECT {
            top: r.top + rad,
            bottom: r.bottom - rad,
            ..r
        },
        color,
    );
    for i in 0..rad {
        let y = (rad - i) as f32 - 0.5;
        let inset = rad as f32 - ((rad * rad) as f32 - y * y).sqrt();
        let n = inset.ceil() as i32;
        let alpha = ((n as f32 - inset) * 256.0) as u32;
        let mut edge = 0;
        for shift in [0, 8, 16] {
            let a = (color >> shift) & 255;
            let b = (bg >> shift) & 255;
            edge |= ((a * alpha + b * (256 - alpha)) >> 8) << shift;
        }
        for top in [r.top + i, r.bottom - i - 1] {
            let left = r.left + n;
            let right = r.right - n;
            fill(
                dc,
                RECT {
                    left,
                    top,
                    right,
                    bottom: top + 1,
                },
                color,
            );
            SetPixelV(dc, left - 1, top, edge);
            SetPixelV(dc, right, top, edge);
        }
    }
}

unsafe fn panel(dc: HDC, mut r: RECT, radius: i32, border: u32, bg: u32) {
    card(dc, r, border, radius, bg);
    InflateRect(&mut r, -px(1), -px(1));
    card(dc, r, palette().card, radius - 1, border);
}
unsafe fn label(dc: HDC, mut r: RECT, text: &str, font: usize, color: u32, align: u32) {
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
            EndPaint(hwnd, &ps);
        }
        WM_DRAWITEM if lp != 0 => {
            draw(&*(lp as *const DRAWITEMSTRUCT));
            return 1;
        }
        WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
            let c = palette();
            let bg = if GetDlgCtrlID(lp as HWND) == EDIT as i32 {
                c.field
            } else {
                c.card
            };
            SetTextColor(wp as HDC, c.ink);
            SetBkColor(wp as HDC, bg);
            SetDCBrushColor(wp as HDC, bg);
            return GetStockObject(DC_BRUSH) as isize;
        }
        WM_SETTINGCHANGE | WM_THEMECHANGED if !WINDOW.get().is_null() => update_theme(),
        WM_COMMAND => {
            let id = wp & 65535;
            let event = (wp >> 16) as u32;
            if id == SEARCH && event == EN_CHANGE {
                filter_nav();
                return 0;
            }
            if id == EDIT && event == EN_CHANGE {
                if SAMPLE.replace(false) {
                    SetWindowTextW(child(SAMPLE_BUTTON), w!("Dùng ví dụ"));
                }
                InvalidateRect(hwnd, &rect(710, 396, 360, 53), 0);
                InvalidateRect(child(SAMPLE_BUTTON), null(), 0);
                return 0;
            }
            if (matches!(id, EDIT | ABBR | VALUE | SEARCH)
                && matches!(event, EN_SETFOCUS | EN_KILLFOCUS))
                || (id == LIST && matches!(event, LBN_SETFOCUS | LBN_KILLFOCUS))
            {
                InvalidateRect(hwnd, null(), 0);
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
        WM_TIMER if wp == updater::DAILY => updater::check(false),
        WM_TIMER if wp == updater::POLL => updater::poll(),
        TOGGLE => action(MODE),
        UPDATE_TRAY => tray(NIM_MODIFY),
        TRAY => {
            if lp as u32 == WM_LBUTTONUP {
                show(hwnd);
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
                    (QUIT, "Thoát tKey"),
                ] {
                    AppendMenuW(menu, MF_STRING, id, wide(label).as_ptr());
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
        FONTS.get()[if id == EDIT { 3 } else { 0 }] as usize,
        1,
    );
}
unsafe fn setup(p: Prefs) {
    THEME.set(
        read_string(KEY, w!("Theme"))
            .parse::<usize>()
            .unwrap_or(0)
            .min(2),
    );
    setup_panel();
    let dict = read_string(KEY, w!("Pairs"));
    PAIRS.with_borrow_mut(|items| {
        for line in dict.lines() {
            if let Some((k, v)) = line.split_once('\t') {
                items.push((k.to_owned(), v.to_owned()));
            }
        }
    });
    sync_pairs(false);
    EXCLUDED.replace(
        read_string(KEY, w!("ExcludedApps"))
            .lines()
            .map(str::to_lowercase)
            .collect(),
    );
    AUTOSTART.set(!read_string(RUN, w!("tKey")).is_empty());
    sync_apps();
    tray(NIM_ADD);
    apply(p);
    show_sample();
    go(0);
    update_theme();
}
#[no_mangle]
pub unsafe extern "system" fn WinMain(
    instance: HINSTANCE,
    _: HINSTANCE,
    _: *mut u8,
    _: i32,
) -> i32 {
    updater::wait_for_previous();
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
    FONTS.set(
        [
            (14, 400, w!("Segoe UI")),
            (15, 600, w!("Segoe UI")),
            (28, 600, w!("Segoe UI")),
            (20, 400, w!("Consolas")),
            (18, 400, w!("Segoe MDL2 Assets")),
            (13, 400, w!("Segoe UI")),
            (34, 600, w!("Segoe UI")),
            (20, 700, w!("Segoe UI")),
        ]
        .map(|(size, bold, face)| {
            CreateFontW(-px(size), 0, 0, 0, bold, 0, 0, 0, 1, 0, 0, 5, 0, face)
        }),
    );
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
        0,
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
    let mut hot = 0u32;
    RegGetValueW(
        HKEY_CURRENT_USER,
        KEY,
        w!("Hot"),
        RRF_RT_REG_DWORD,
        null_mut(),
        (&mut hot as *mut u32).cast(),
        &mut 4,
    );
    setup(Prefs {
        enabled: load("Enabled", true),
        modern: load("Modern", false),
        vni: load("VNI", false),
        literal: load("Literal", false),
        hot: (hot as usize).min(HOTKEYS.len() - 1),
        free: load("Free", true),
        expand: load("Expand", false),
        allow_only: load("AllowOnly", false),
        automatic: load("UpdateCheck", true),
        preload: load("UpdateDownload", true),
    });
    let Some(_hooks) = input::Hooks::install(instance) else {
        message("Không thể đăng ký bộ gõ. Hãy mở lại tKey.");
        DestroyWindow(hwnd);
        return 1;
    };
    if !std::env::args_os().any(|a| a == "--login") {
        show(hwnd);
    }
    SetTimer(hwnd, updater::DAILY, 1800000, None);
    updater::check(false);
    let mut msg: MSG = zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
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

include!("panel.rs");
