// SPDX-License-Identifier: GPL-2.0-or-later
use std::io::{self, Cursor, Read};

// Only called after signature verification. Never extract archive paths to disk.
pub(crate) fn image(package: &[u8]) -> io::Result<Vec<u8>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(package))?;
    let entry = archive.by_name("tKey/tKey.exe")?;
    if !entry.is_file() || entry.size() > crate::update::MAX_FILE {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut result = Vec::new();
    entry
        .take(crate::update::MAX_FILE + 1)
        .read_to_end(&mut result)?;
    let offset = result.get(60..64).ok_or(io::ErrorKind::InvalidData)?;
    let pe = u32::from_le_bytes(offset.try_into().unwrap()) as usize;
    let machine = if cfg!(all(windows, target_arch = "aarch64")) {
        0xaa64u16
    } else if cfg!(all(windows, target_arch = "x86")) {
        0x14c
    } else {
        0x8664
    };
    if !result.starts_with(b"MZ")
        || result.len() as u64 > crate::update::MAX_FILE
        || !result.get(pe..).is_some_and(|bytes| {
            bytes.starts_with(b"PE\0\0")
                && bytes.get(4..6) == Some(machine.to_le_bytes().as_slice())
        })
    {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_corrupt_zip() {
        assert!(image(b"bad zip").is_err())
    }
    #[test]
    #[ignore = "run after scripts/windows.py"]
    fn packaged_executable() {
        assert_eq!(
            image(&std::fs::read("dist/tKey-Windows-x64.zip").unwrap()).unwrap(),
            std::fs::read("dist/Windows/tKey.exe").unwrap()
        );
    }
}
