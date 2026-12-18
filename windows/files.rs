// SPDX-License-Identifier: GPL-2.0-or-later
// File writing and list merging for the tools page, kept apart from the
// window code so that tests can run them anywhere.
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

fn sibling(path: &Path, attempt: u32) -> PathBuf {
    let name = path.file_name().map_or_else(Default::default, |n| n.to_owned());
    let mut temp = std::ffi::OsString::from(".");
    temp.push(name);
    temp.push(format!(".tkey-{}-{attempt}.tmp", std::process::id()));
    path.with_file_name(temp)
}

// Write the whole file next to the target and swap it in. Writing straight to
// the target would also change every other name of the same file, such as a
// hard link to the source, and would leave half a file if the disk filled up.
pub fn replace(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut attempt = 0;
    let (temp, mut file) = loop {
        let temp = sibling(path, attempt);
        match fs::OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => break (temp, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && attempt < 100 => attempt += 1,
            Err(e) => return Err(e),
        }
    };
    let result = file
        .write_all(data)
        .and_then(|()| file.sync_all())
        .and_then(|()| {
            drop(file);
            fs::rename(&temp, path)
        });
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

// Add the lines of a TSV file to a list. A later line replaces an earlier one
// with the same code. Err holds the number of the first line that is not a
// code, a tab and a text that fits in the encoding.
pub fn merge(
    list: &[(String, String)],
    input: &str,
    encoding: usize,
) -> Result<Vec<(String, String)>, usize> {
    let mut merged: BTreeMap<&str, &str> = list.iter().map(|(k, v)| (&**k, &**v)).collect();
    for (number, line) in input
        .trim_start_matches('\u{feff}')
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.is_empty())
    {
        let (key, value) = line
            .split_once('\t')
            .filter(|(k, v)| crate::engine::valid_macro_for(k, v, encoding))
            .ok_or(number + 1)?;
        merged.insert(key, value);
    }
    Ok(merged.into_iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect())
}

// RegGetValueW reports bytes, including the terminating UTF-16 NUL.
pub const PAIR_BYTES: u32 = 1024 * 1024;

// A size-only RegGetValueW call may include space for one extra NUL.
// Bound the allocation, but apply the storage limit to the actual byte count.
pub fn read_reg_sz(
    hint: u32,
    limit: u32,
    read: impl FnOnce(&mut [u16]) -> Result<u32, ()>,
) -> Result<String, ()> {
    let capacity = hint.min(limit.saturating_add(2)) / 2;
    if capacity == 0 {
        return Err(());
    }
    let mut buf = vec![0u16; capacity as usize];
    let bytes = read(&mut buf)?;
    if bytes > limit || bytes % 2 != 0 {
        return Err(());
    }
    let units = buf.get(..(bytes / 2) as usize).ok_or(())?;
    let text = units.strip_suffix(&[0]).ok_or(())?;
    if text.contains(&0) {
        return Err(());
    }
    String::from_utf16(text).map_err(|_| ())
}

pub fn pair_text(pairs: &[(String, String)]) -> String {
    pairs.iter().map(|(k, v)| format!("{k}\t{v}\n")).collect()
}

pub fn save_pairs(
    pairs: &[(String, String)],
    write: impl FnOnce(&str) -> bool,
) -> Result<(), &'static str> {
    let text = pair_text(pairs);
    if text.encode_utf16().count() >= PAIR_BYTES as usize / 2 {
        return Err("Danh sách gõ tắt quá lớn. Hãy rút ngắn nội dung hoặc bớt mục.");
    }
    if !write(&text) {
        return Err("Không lưu được danh sách gõ tắt. Danh sách cũ được giữ nguyên.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tkey-files-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }
    fn names(dir: &Path) -> Vec<String> {
        let mut v: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    #[test]
    fn writes_new_and_existing_files() {
        let dir = scratch("new");
        let path = dir.join("out.txt");
        replace(&path, b"one").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"one");
        replace(&path, b"two two").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"two two");
        assert_eq!(names(&dir), ["out.txt"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_hard_link_to_the_source_leaves_the_source_alone() {
        let dir = scratch("link");
        let source = dir.join("source.txt");
        let alias = dir.join("alias.txt");
        fs::write(&source, "Tiếng Việt").unwrap();
        if fs::hard_link(&source, &alias).is_err() {
            fs::remove_dir_all(dir).unwrap();
            return;
        }
        replace(&alias, b"converted").unwrap();
        assert_eq!(fs::read_to_string(&source).unwrap(), "Tiếng Việt");
        assert_eq!(fs::read(&alias).unwrap(), b"converted");
        assert_eq!(names(&dir), ["alias.txt", "source.txt"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_failed_write_keeps_the_old_target_and_leaves_no_temporary_file() {
        let dir = scratch("fail");
        // A directory cannot be replaced by a file.
        let target = dir.join("target");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("keep.txt"), "keep").unwrap();
        assert!(replace(&target, b"data").is_err());
        assert_eq!(fs::read_to_string(target.join("keep.txt")).unwrap(), "keep");
        assert_eq!(names(&dir), ["target"]);
        // A missing folder fails without creating anything.
        assert!(replace(&dir.join("missing").join("out.txt"), b"data").is_err());
        assert_eq!(names(&dir), ["target"]);
        fs::remove_dir_all(dir).unwrap();
    }

    fn naive(list: &[(String, String)], input: &str) -> Option<Vec<(String, String)>> {
        let mut pairs = list.to_vec();
        for line in input.lines().filter(|l| !l.is_empty()) {
            let (key, value) = line
                .split_once('\t')
                .filter(|(k, v)| crate::engine::valid_macro(k, v))?;
            pairs.retain(|(k, _)| k != key);
            pairs.push((key.to_owned(), value.to_owned()));
        }
        pairs.sort();
        Some(pairs)
    }

    #[test]
    fn merging_matches_the_old_rules_and_scales() {
        let list = vec![("tp".to_owned(), "Thành phố".to_owned()), ("vn".into(), "Việt Nam".into())];
        let input = "tp\tTP\nab\tfirst\nab\tsecond\n\nzz\tlast\n";
        assert_eq!(merge(&list, input, 0).ok(), naive(&list, input));
        assert_eq!(
            merge(&list, input, 0).unwrap(),
            [("ab", "second"), ("tp", "TP"), ("vn", "Việt Nam"), ("zz", "last")]
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
        );
        assert_eq!(merge(&list, "bad line\n", 0), Err(1));
        assert_eq!(merge(&list, "ok\tfine\n\nno tab here\n", 0), Err(3));
        assert_eq!(merge(&list, "\u{feff}a\tb\n", 0).unwrap().len(), 3);
        // A line that fits in Unicode can be too long once written in VIQR.
        let long = format!("tp\t{}\n", "ắ".repeat(86));
        assert!(merge(&list, &long, 0).is_ok());
        assert_eq!(merge(&list, &long, 4), Err(1));
        assert!(merge(&list, &format!("tp\t{}\n", "ắ".repeat(85)), 4).is_ok());
        let big: String = (0..40_000).map(|i| format!("tp{i}\tvalue\n")).collect();
        let start = std::time::Instant::now();
        assert_eq!(merge(&[], &big, 0).unwrap().len(), 40_000);
        assert!(start.elapsed().as_secs() < 2, "{:?}", start.elapsed());
    }
}
