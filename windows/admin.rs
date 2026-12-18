// SPDX-License-Identifier: GPL-2.0-or-later
use super::*;
use crate::admin_policy::{decide, restart, Action};
use ring::rand::{SecureRandom, SystemRandom};
use std::{os::windows::ffi::OsStrExt, thread, time::Duration};
use windows::{
    core::{Interface, BSTR, VARIANT},
    Win32::{
        System::Com::*,
        UI::Shell::{
            IShellBrowser, IShellDispatch2, IShellFolderViewDual, IShellWindows,
            SID_STopLevelBrowser, ShellWindows, SVGIO_BACKGROUND, SWC_DESKTOP, SWFO_NEEDDISPATCH,
        },
    },
};
use windows_sys::Win32::{Security::*, System::Threading::*};

pub(super) const POLL: usize = 802;
const FAILED: &str = "Không đổi được quyền. tKey vẫn chạy ở quyền hiện tại.";
type Job = thread::JoinHandle<Result<bool, &'static str>>;
thread_local! {
    static ELEVATED:Cell<Option<bool>>=const{Cell::new(None)};
    static SAVED:Cell<bool>=const{Cell::new(false)};
    static TASK:RefCell<Option<Job>>=const{RefCell::new(None)};
}

unsafe fn elevation() -> Option<bool> {
    let mut token = null_mut();
    if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
        return None;
    }
    let mut info: TOKEN_ELEVATION = zeroed();
    let ok = GetTokenInformation(
        token,
        TokenElevation,
        (&mut info as *mut TOKEN_ELEVATION).cast(),
        size_of::<TOKEN_ELEVATION>() as u32,
        &mut 0,
    );
    CloseHandle(token);
    (ok != 0).then_some(info.TokenIsElevated != 0)
}
pub(super) fn standard() -> bool {
    ELEVATED.get() == Some(false)
}
pub(super) fn active() -> bool {
    ELEVATED.get() == Some(true)
}
pub(super) fn pending() -> bool {
    TASK.with_borrow(Option::is_some)
}
pub(super) fn setting() -> (bool, &'static str) {
    let enabled = active() || SAVED.get();
    let text = if pending() {
        "Đang chờ Windows mở lại tKey…"
    } else if ELEVATED.get().is_none() {
        "Không xác định được quyền hiện tại."
    } else if active() {
        "Đang chạy với quyền quản trị. Tắt để mở lại ở quyền thường."
    } else if SAVED.get() {
        "Đang dùng quyền thường. Tắt để ngừng hỏi khi mở tKey."
    } else {
        "Dùng cho game chạy với quyền quản trị. Windows sẽ hỏi khi mở tKey."
    };
    (enabled, text)
}

unsafe fn save(value: bool) -> bool {
    let dword = value as u32;
    if RegSetKeyValueW(
        HKEY_CURRENT_USER,
        KEY,
        w!("RunAsAdmin"),
        REG_DWORD,
        (&dword as *const u32).cast(),
        4,
    ) != 0
    {
        return false;
    }
    SAVED.set(value);
    true
}

fn event_name(id: &str) -> Vec<u16> {
    wide(&format!("Local\\tKey.restart.{id}"))
}

// Verify the new token before the old instance exits. The notification
// carries no data and is local to this Windows session.
pub(super) unsafe fn initialize() -> Result<bool, ()> {
    let actual = elevation();
    ELEVATED.set(actual);
    SAVED.set(load("RunAsAdmin", false));
    for arg in std::env::args_os().skip(1) {
        let Some((want, id)) = arg.to_str().and_then(restart) else {
            continue;
        };
        if actual != Some(want) {
            return Err(());
        }
        // Create the event on the standard side of the UAC boundary.
        // An elevated token may have a different default object ACL.
        let name = event_name(id);
        let ready = if want {
            OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr())
        } else {
            CreateEventW(null(), 1, 1, name.as_ptr())
        };
        if ready.is_null() {
            return Err(());
        }
        let stopped = (!want || SetEvent(ready) != 0) && wait_for_previous();
        CloseHandle(ready);
        if !stopped {
            return Err(());
        }
        SAVED.set(load("RunAsAdmin", false));
        return Ok(true);
    }
    Ok(false)
}

// Ask the interactive Explorer desktop to open this same executable.
// Spawning it directly from an elevated process would inherit that token.
unsafe fn desktop_open(exe: &[u16], args: &str) -> windows::core::Result<()> {
    let shell: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
    let desktop = shell.FindWindowSW(
        &VARIANT::from(0i32),
        &VARIANT::default(),
        SWC_DESKTOP,
        &mut 0,
        SWFO_NEEDDISPATCH,
    )?;
    let provider: IServiceProvider = desktop.cast()?;
    let browser: IShellBrowser = provider.QueryService(&SID_STopLevelBrowser)?;
    let view: IShellFolderViewDual = browser
        .QueryActiveShellView()?
        .GetItemObject(SVGIO_BACKGROUND)?;
    let app: IShellDispatch2 = view.Application()?.cast()?;
    app.ShellExecute(
        &BSTR::from_wide(exe)?,
        &VARIANT::from(args),
        &VARIANT::default(),
        &VARIANT::from("open"),
        &VARIANT::from(1i32),
    )
}

// Start `exe` with the token of the interactive shell, which is not elevated.
// Needs the privilege an elevated process has. Err is the Windows error code.
unsafe fn token_open(exe: &[u16], args: &str) -> Result<(), u32> {
    let mut pid = 0;
    let shell = GetShellWindow();
    if shell.is_null() || GetWindowThreadProcessId(shell, &mut pid) == 0 {
        return Err(GetLastError());
    }
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if process.is_null() {
        return Err(GetLastError());
    }
    let mut token = null_mut();
    let opened = OpenProcessToken(process, TOKEN_DUPLICATE | TOKEN_QUERY, &mut token);
    CloseHandle(process);
    if opened == 0 {
        return Err(GetLastError());
    }
    let mut primary = null_mut();
    let duplicated = DuplicateTokenEx(
        token,
        TOKEN_ALL_ACCESS,
        null(),
        SecurityImpersonation,
        TokenPrimary,
        &mut primary,
    );
    CloseHandle(token);
    if duplicated == 0 {
        return Err(GetLastError());
    }
    let mut command: Vec<u16> = [&[34][..], exe, &[34, 32][..]].concat();
    command.extend(args.encode_utf16());
    command.push(0);
    let mut info: STARTUPINFOW = zeroed();
    info.cb = size_of::<STARTUPINFOW>() as u32;
    let mut made: PROCESS_INFORMATION = zeroed();
    let ok = CreateProcessWithTokenW(
        primary,
        0,
        null(),
        command.as_mut_ptr(),
        0,
        null(),
        null(),
        &info,
        &mut made,
    );
    let error = GetLastError();
    CloseHandle(primary);
    if ok == 0 {
        return Err(error);
    }
    CloseHandle(made.hThread);
    CloseHandle(made.hProcess);
    Ok(())
}

unsafe fn launch(admin: bool, login: bool, owner: usize) -> Result<bool, &'static str> {
    let path = std::env::current_exe().map_err(|_| FAILED)?;
    let mut exe: Vec<u16> = path.as_os_str().encode_wide().collect();
    let mut random = [0u8; 16];
    SystemRandom::new().fill(&mut random).map_err(|_| FAILED)?;
    let id = format!("{:032x}", u128::from_le_bytes(random));
    let mode = if admin { "admin" } else { "standard" };
    let mut args = format!("--tkey-{mode}={id}");
    if login {
        args.push_str(" --login")
    }
    let name = event_name(&id);
    if admin {
        exe.push(0);
        let parameters = wide(&args);
        let mut info: SHELLEXECUTEINFOW = zeroed();
        info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
        info.hwnd = owner as HWND;
        info.fMask = SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI;
        info.lpVerb = w!("runas");
        info.lpFile = exe.as_ptr();
        info.lpParameters = parameters.as_ptr();
        info.nShow = SW_SHOWNORMAL;
        let ready = CreateEventW(null(), 1, 0, name.as_ptr());
        if ready.is_null() {
            return Err(FAILED);
        }
        let result = if ShellExecuteExW(&mut info) == 0 {
            if GetLastError() == ERROR_CANCELLED {
                Ok(false)
            } else {
                Err(FAILED)
            }
        } else if WaitForSingleObject(ready, 5000) == WAIT_OBJECT_0 {
            Ok(true)
        } else {
            Err(FAILED)
        };
        CloseHandle(ready);
        return result;
    }
    if let Err(first) = desktop_open(&exe, &args) {
        // Explorer's scripting objects are not always reachable; start the
        // program with the Explorer process's own (standard) token instead.
        if let Err(second) = token_open(&exe, &args) {
            let text = format!(
                "Không mở được tKey ở quyền thường. Hãy mở lại tKey bằng tay. (Explorer {:#010x}, token {second})",
                first.code().0
            );
            return Err(Box::leak(text.into_boxed_str()));
        }
    }
    for _ in 0..100 {
        let ready = OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, 0, name.as_ptr());
        if !ready.is_null() {
            CloseHandle(ready);
            return Ok(true);
        }
        thread::sleep(Duration::from_millis(50));
    }
    Err(FAILED)
}

pub(super) unsafe fn change(clicked: bool, login: bool) {
    if pending() {
        return;
    }
    let Some(now) = ELEVATED.get() else {
        if clicked {
            message("Không xác định được quyền hiện tại.")
        }
        return;
    };
    let admin = match decide(now, SAVED.get(), clicked) {
        Action::Stay => return,
        Action::ClearPreference => {
            if !save(false) {
                message("Không lưu được lựa chọn.")
            }
            redraw();
            return;
        }
        Action::AskAdmin => true,
        Action::ReturnToDesktop => {
            // Turning this off is the user's decision: record it first, so a
            // failed restart cannot leave tKey asking for rights at every start.
            if SAVED.get() && !save(false) {
                return message("Không lưu được lựa chọn.");
            }
            false
        }
    };
    if updater::busy() {
        return message("Hãy chờ tKey kiểm tra hoặc cài cập nhật xong.");
    }
    let owner = WINDOW.get() as usize;
    if SetTimer(WINDOW.get(), POLL, 100, None) == 0 {
        return message(FAILED);
    }
    // Keep the keyboard hook and window message loop responsive during UAC.
    let job = thread::Builder::new().spawn(move || {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(|_| FAILED)?;
        let result = launch(admin, login, owner);
        CoUninitialize();
        result
    });
    let Ok(job) = job else {
        KillTimer(WINDOW.get(), POLL);
        return message(FAILED);
    };
    TASK.replace(Some(job));
    EnableWindow(child(ADMIN), 0);
    redraw();
}

pub(super) unsafe fn poll() {
    if !TASK.with_borrow(|job| job.as_ref().is_some_and(Job::is_finished)) {
        return;
    }
    KillTimer(WINDOW.get(), POLL);
    let Some(job) = TASK.take() else { return };
    EnableWindow(child(ADMIN), 1);
    match job.join().unwrap_or(Err(FAILED)) {
        Ok(true) if save(!active()) => {
            DestroyWindow(WINDOW.get());
            return;
        }
        Ok(true) => message("Không lưu được quyền khởi động. tKey giữ nguyên phiên hiện tại."),
        Ok(false) => (),
        Err(note) if !SAVED.get() && active() => message(&format!(
            "{note}\nLần mở sau tKey sẽ không hỏi quyền quản trị nữa."
        )),
        Err(note) => message(note),
    }
    redraw();
    updater::check(false);
}
