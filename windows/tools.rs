// SPDX-License-Identifier: GPL-2.0-or-later
use super::*;
use std::{fs, path::PathBuf};
use windows_sys::Win32::System::{DataExchange::*, Memory::*};

unsafe fn choose(save: bool, title: &str) -> Option<PathBuf> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    let mut path = vec![0u16; 32768];
    let mut picker: OPENFILENAMEW = zeroed();
    let title = wide(title);
    picker.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    picker.hwndOwner = WINDOW.get();
    picker.lpstrTitle = title.as_ptr();
    picker.lpstrFilter = w!("Văn bản\0*.txt;*.tsv;*.map\0Tất cả\0*.*\0");
    picker.lpstrFile = path.as_mut_ptr();
    picker.nMaxFile = path.len() as u32;
    picker.Flags = OFN_NOCHANGEDIR | OFN_EXPLORER | OFN_PATHMUSTEXIST;
    let ok = if save {
        picker.Flags |= OFN_OVERWRITEPROMPT;
        picker.lpstrDefExt = w!("txt");
        GetSaveFileNameW(&mut picker)
    } else {
        picker.Flags |= OFN_FILEMUSTEXIST;
        GetOpenFileNameW(&mut picker)
    };
    if ok == 0 {
        return None;
    }
    let end = path.iter().position(|&c| c == 0)?;
    Some(OsString::from_wide(&path[..end]).into())
}
fn read(path: &PathBuf, limit: u64) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    fs::File::open(path)
        .ok()?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= limit as usize && !bytes.contains(&0)).then_some(bytes)
}

pub(super) unsafe fn load_text(map: bool) {
    let Some(path) = choose(
        false,
        if map {
            "Nạp sơ đồ phím"
        } else {
            "Nhập danh sách gõ tắt"
        },
    ) else {
        return;
    };
    let Some(input) = read(&path, 512 * 1024).and_then(|v| String::from_utf8(v).ok()) else {
        return message("Cần tệp UTF-8 tối đa 512 KB.");
    };
    let mut p = PREFS.get();
    if map {
        if crate::method::Method::parse(&input).is_none() {
            return message("Sơ đồ không hợp lệ. Mỗi dòng có dạng s = Tone1.");
        }
        if !write_string(KEY, w!("Keymap"), &input) {
            return message("Không lưu được sơ đồ.");
        }
        KEYMAP.replace(input);
        p.method = 5;
    } else {
        let merged = PAIRS.with_borrow(|list| crate::files::merge(list, &input, p.encoding));
        let pairs = match merged {
            Ok(pairs) => pairs,
            Err(line) => {
                return message(&format!(
                    "Dòng {line} chưa hợp lệ: cần mã, một phím Tab và nội dung tối đa 255 đơn vị UTF-16 sau khi đổi sang bảng mã đang chọn. Tệp chưa được nhập."
                ));
            }
        };
        if MessageBoxW(
            WINDOW.get(),
            w!("Nhập danh sách và thay thế các mã trùng?"),
            w!("tKey"),
            MB_YESNO | MB_ICONQUESTION,
        ) != IDYES
        {
            return;
        }
        if !commit_pairs(pairs) {
            return;
        }
        p.expand = true;
    }
    apply(p)
}
pub(super) unsafe fn export() {
    let data = if PAIR_READ_ERROR.get() {
        // Only read a larger, previously saved value for an explicit recovery export.
        match read_checked(KEY, w!("Pairs"), 16 * crate::files::PAIR_BYTES) {
            Ok(Some(data)) => data,
            _ => return message("Không đọc được bản gốc. Hãy sao lưu khóa Pairs trong Registry."),
        }
    } else {
        PAIRS.with_borrow(|p| crate::files::pair_text(p))
    };
    if let Some(path) = choose(true, "Xuất gõ tắt dưới dạng UTF-8") {
        if crate::files::replace(&path, data.as_bytes()).is_err() {
            message("Không ghi được tệp.")
        } else if PAIR_READ_ERROR.get() {
            PAIR_BACKUP_SAVED.set(true);
            message("Đã sao lưu. Hãy rút gọn tệp rồi dùng Nhập để khôi phục danh sách.");
        }
    }
}
pub(super) unsafe fn file() {
    let Some(path) = choose(false, "Chọn tệp văn bản thuần") else {
        return;
    };
    let Some(bytes) = read(&path, 8 * 1024 * 1024) else {
        return message("Chỉ hỗ trợ văn bản thuần tối đa 8 MB.");
    };
    let Some(data) = crate::codec::file(&bytes, FROM.get(), TO.get()) else {
        return message("Kiểm tra bảng mã nguồn và các ký tự ngoài bảng mã đích.");
    };
    let Some(dest) = choose(true, "Lưu kết quả vào tệp khác") else {
        return;
    };
    if dest
        .canonicalize()
        .is_ok_and(|d| Some(d) == path.canonicalize().ok())
        || dest
            .to_string_lossy()
            .eq_ignore_ascii_case(&path.to_string_lossy())
    {
        return message("Hãy chọn tệp khác để giữ bản gốc.");
    }
    if crate::files::replace(&dest, &data).is_err() {
        message("Không ghi được tệp.")
    }
}
struct Board;
impl Drop for Board {
    fn drop(&mut self) {
        unsafe {
            CloseClipboard();
        }
    }
}
pub(super) unsafe fn clipboard() -> Option<()> {
    const TEXT: u32 = 13; // CF_UNICODETEXT
    if OpenClipboard(WINDOW.get()) == 0 {
        return None;
    }
    let _board = Board;
    let handle = GetClipboardData(TEXT);
    if handle.is_null() {
        return None;
    }
    let n = GlobalSize(handle) / 2;
    if n == 0 || n > 8 * 1024 * 1024 {
        return None;
    }
    let ptr = GlobalLock(handle) as *const u16;
    if ptr.is_null() {
        return None;
    }
    let data = std::slice::from_raw_parts(ptr, n);
    let input = String::from_utf16(&data[..data.iter().position(|&c| c == 0).unwrap_or(n)]);
    GlobalUnlock(handle);
    let output = wide(&crate::codec::convert(&input.ok()?, FROM.get(), TO.get())?);
    write_clipboard(&output)
}
pub(super) unsafe fn copy_pair(value: &str) -> Option<()> {
    if OpenClipboard(WINDOW.get()) == 0 {
        return None;
    }
    let _board = Board;
    write_clipboard(&wide(value))
}
unsafe fn write_clipboard(output: &[u16]) -> Option<()> {
    const TEXT: u32 = 13; // CF_UNICODETEXT
    let mem = GlobalAlloc(GMEM_MOVEABLE, output.len() * 2);
    if mem.is_null() {
        return None;
    }
    let ptr = GlobalLock(mem) as *mut u16;
    if !ptr.is_null() {
        std::ptr::copy_nonoverlapping(output.as_ptr(), ptr, output.len());
        GlobalUnlock(mem);
        if EmptyClipboard() != 0 && !SetClipboardData(TEXT, mem).is_null() {
            return Some(());
        }
    }
    GlobalFree(mem);
    None
}
