// SPDX-License-Identifier: GPL-2.0-or-later
use super::*;
use crate::update;
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    process::Command,
    thread::{self, JoinHandle},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub(super) const DAILY: usize = 800;
pub(super) const POLL: usize = 801;
enum Step {
    Current,
    Available(String),
    Ready(String, Vec<u8>),
    Started,
}
type Task = JoinHandle<Result<Step, &'static str>>;
thread_local! {
    pub(super) static INSTALLING:Cell<bool>=const{Cell::new(false)};
    static TASK:RefCell<Option<Task>>=const{RefCell::new(None)};
    static READY:RefCell<Option<(String,Vec<u8>)>>=const{RefCell::new(None)};
    static STATUS:RefCell<String>=RefCell::new("Nguồn cập nhật · GitHub Releases".into());
    static PROMPT:Cell<bool>=const{Cell::new(false)};
    static CONFIRMED:Cell<bool>=const{Cell::new(false)};
}
pub(super) fn status() -> String {
    STATUS.with_borrow(Clone::clone)
}
unsafe fn display(s: &str) {
    STATUS.replace(s.into());
    let text = if READY.with_borrow(Option::is_some) {
        w!("Cài bản mới")
    } else {
        w!("Kiểm tra ngay")
    };
    SetWindowTextW(child(CHECK_UPDATE), text);
    redraw();
}
fn explain(e: update::Error) -> &'static str {
    match e {
        update::Error::Empty => "Chưa có bản phát hành trên GitHub.",
        update::Error::Signature => "Chữ ký không hợp lệ. Đã huỷ cập nhật.",
        update::Error::Missing => "Thiếu gói Windows hoặc tệp chữ ký.",
        update::Error::Metadata => "Thông tin bản phát hành không hợp lệ.",
        update::Error::Network => "Không kết nối được GitHub. Hãy thử lại sau.",
    }
}
unsafe fn start(note: &str, job: impl FnOnce() -> Result<Step, &'static str> + Send + 'static) {
    TASK.replace(Some(thread::spawn(job)));
    EnableWindow(child(CHECK_UPDATE), 0);
    SetTimer(WINDOW.get(), POLL, 300, None);
    display(note);
}
pub(super) unsafe fn check(manual: bool) {
    if TASK.with_borrow(Option::is_some) || PROMPT.get() {
        return;
    }
    if manual && READY.with_borrow(Option::is_some) {
        return ask();
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let last = read_string(KEY, w!("LastUpdateCheck"))
        .parse::<u64>()
        .unwrap_or_default();
    if !manual && (!PREFS.get().automatic || (now >= last && now - last < 86400)) {
        return;
    }
    write_string(KEY, w!("LastUpdateCheck"), &now.to_string());
    let preload = PREFS.get().preload;
    start("Đang kiểm tra GitHub…", move || {
        let Some(v) = update::check().map_err(explain)? else {
            return Ok(Step::Current);
        };
        if preload {
            fetch(v)
        } else {
            Ok(Step::Available(v))
        }
    });
}
fn fetch(v: String) -> Result<Step, &'static str> {
    let package = update::download(&v).map_err(explain)?;
    let image =
        crate::win_package::image(&package).map_err(|_| "Gói cập nhật Windows không hợp lệ.")?;
    Ok(Step::Ready(v, image))
}
unsafe fn ask() {
    let Some((v, cached)) =
        READY.with_borrow(|r| r.as_ref().map(|(v, b)| (v.clone(), !b.is_empty())))
    else {
        return;
    };
    display(&format!(
        "Có tKey {v}. {}",
        if cached {
            "Đã xác minh chữ ký."
        } else {
            "Sẵn sàng tải."
        }
    ));
    let question = wide(&format!(
        "Cập nhật tKey {VERSION} lên {v} ngay?\n\nỨng dụng sẽ mở lại và giữ các cài đặt hiện tại."
    ));
    PROMPT.set(true);
    let answer = MessageBoxW(
        WINDOW.get(),
        question.as_ptr(),
        w!("Cập nhật tKey"),
        MB_YESNO | MB_ICONINFORMATION | MB_DEFBUTTON2,
    );
    PROMPT.set(false);
    if answer != IDYES {
        return;
    }
    if cached {
        install()
    } else {
        CONFIRMED.set(true);
        start("Đang tải và xác minh bản mới…", move || fetch(v));
    }
}
unsafe fn install() {
    let Some((_, image)) = READY.take() else {
        return;
    };
    INSTALLING.set(true);
    start("Đang cài bản cập nhật…", move || {
        replace_image(&image).map_err(|_| {
            "Không thể thay tKey.exe. Hãy kiểm tra quyền ghi hoặc tải gói Windows trên GitHub."
        })?;
        Ok(Step::Started)
    })
}
pub(super) unsafe fn poll() {
    if !TASK.with_borrow(|job| job.as_ref().is_some_and(JoinHandle::is_finished)) {
        return;
    }
    KillTimer(WINDOW.get(), POLL);
    let Some(job) = TASK.take() else { return };
    EnableWindow(child(CHECK_UPDATE), 1);
    INSTALLING.set(false);
    let confirmed = CONFIRMED.replace(false);
    match job.join().unwrap_or(Err("Không thể kiểm tra cập nhật.")) {
        Ok(Step::Current) => {
            READY.take();
            display("Bạn đang dùng phiên bản mới nhất.");
        }
        Ok(Step::Available(v)) => {
            READY.replace(Some((v, vec![])));
            ask();
        }
        Ok(Step::Ready(v, data)) => {
            READY.replace(Some((v, data)));
            if confirmed {
                install()
            } else {
                ask()
            }
        }
        Ok(Step::Started) => {
            DestroyWindow(WINDOW.get());
        }
        Err(note) => {
            display(note);
            if confirmed {
                message(note);
            }
        }
    }
}
// Keep the previous executable alongside the new one. Never accept an
// external path or command from a release, a window message or a CLI flag.
fn replace_image(image: &[u8]) -> io::Result<()> {
    let exe = std::env::current_exe()?;
    let unique = format!(
        "{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    );
    let staged = exe.with_extension(format!("{unique}.new"));
    let backup = exe.with_extension(format!("{VERSION}-{unique}.bak"));
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&staged)?;
    let result = (|| {
        file.write_all(image)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&exe, &backup)?;
        if let Err(e) = fs::rename(&staged, &exe) {
            fs::rename(&backup, &exe)?;
            return Err(e);
        }
        if let Err(e) = Command::new(&exe).arg("--after-update").spawn() {
            fs::rename(&exe, &staged)?;
            fs::rename(&backup, &exe)?;
            return Err(e);
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(staged);
    }
    result
}
pub(super) unsafe fn wait_for_previous() {
    if std::env::args_os().any(|arg| arg == "--after-update") {
        for _ in 0..150 {
            if FindWindowW(CLASS, null()).is_null() {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
}
