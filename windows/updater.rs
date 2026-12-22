// SPDX-License-Identifier: GPL-2.0-or-later
use super::*;
use crate::update;
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    process::Command,
    thread::{self, JoinHandle},
    time::{SystemTime, UNIX_EPOCH},
};

pub(super) const DAILY: usize = 800;
pub(super) const POLL: usize = 801;
enum Step {
    Current,
    Available(String),
    Ready(String, Vec<u8>),
    Started,
}
// What the user is told, and whether trying again soon can help.
struct Failure(&'static str, bool);
type Task = JoinHandle<Result<Step, Failure>>;
thread_local! {
    pub(super) static INSTALLING:Cell<bool>=const{Cell::new(false)};
    static TASK:RefCell<Option<Task>>=const{RefCell::new(None)};
    static READY:RefCell<Option<(String,Vec<u8>)>>=const{RefCell::new(None)};
    static STATUS:RefCell<String>=RefCell::new("Nguồn cập nhật · GitHub Releases".into());
    static PROMPT:Cell<bool>=const{Cell::new(false)};
    static CONFIRMED:Cell<bool>=const{Cell::new(false)};
    // When the check now running began, kept until its result is known.
    static CHECKING:Cell<Option<u64>>=const{Cell::new(None)};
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
fn explain(e: update::Error) -> Failure {
    let note = match e {
        update::Error::Empty => "Chưa có bản phát hành trên GitHub.",
        update::Error::Signature => "Chữ ký không hợp lệ. Đã huỷ cập nhật.",
        update::Error::Missing => "Thiếu gói Windows hoặc tệp chữ ký.",
        update::Error::Metadata => "Thông tin bản phát hành không hợp lệ.",
        update::Error::Network => "Không kết nối được GitHub. Hãy thử lại sau.",
    };
    Failure(note, e == update::Error::Network)
}
// A check that never reached GitHub is not today's check: the next timer tick
// tries again. Every other result, a refused release too, waits a day.
fn counts(result: &Result<Step, Failure>) -> bool {
    !matches!(result, Err(Failure(_, true)))
}
unsafe fn start(note: &str, job: impl FnOnce() -> Result<Step, Failure> + Send + 'static) {
    TASK.replace(Some(thread::spawn(job)));
    EnableWindow(child(CHECK_UPDATE), 0);
    SetTimer(WINDOW.get(), POLL, 300, None);
    display(note);
}
pub(super) fn busy() -> bool {
    TASK.with_borrow(Option::is_some) || PROMPT.get() || INSTALLING.get()
}
pub(super) unsafe fn check(manual: bool) {
    if busy() || admin::pending() {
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
    CHECKING.set(Some(now));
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
fn fetch(v: String) -> Result<Step, Failure> {
    let package = update::download(&v).map_err(explain)?;
    let image = crate::win_package::image(&package)
        .map_err(|_| Failure("Gói cập nhật Windows không hợp lệ.", false))?;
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
    // Never replace or launch files from a portable update as administrator.
    if !admin::standard() {
        return message("Hãy tắt quyền quản trị trong Nâng cao rồi kiểm tra lại để cài cập nhật.");
    }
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
            Failure(
                "Không thể thay tKey.exe. Hãy kiểm tra quyền ghi hoặc tải gói Windows trên GitHub.",
                false,
            )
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
    let result = job
        .join()
        .unwrap_or(Err(Failure("Không thể kiểm tra cập nhật.", false)));
    if let Some(began) = CHECKING.take().filter(|_| counts(&result)) {
        write_string(KEY, w!("LastUpdateCheck"), &began.to_string());
    }
    match result {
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
        Err(Failure(note, _)) => {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_check_that_reached_github_counts_for_the_day() {
        assert!(!counts(&Err(explain(update::Error::Network))));
        for refused in [
            update::Error::Empty,
            update::Error::Signature,
            update::Error::Missing,
            update::Error::Metadata,
        ] {
            assert!(counts(&Err(explain(refused))));
        }
        assert!(counts(&Ok(Step::Current)));
        assert!(counts(&Ok(Step::Available("9.9.9".into()))));
    }
}
