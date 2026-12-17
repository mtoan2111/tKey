// SPDX-License-Identifier: GPL-2.0-or-later
//! Stable GitHub releases only. The repository can deliver bytes but cannot
//! authorize them: the offline Ed25519 key signs the version, platform and bytes.
use ring::signature::{UnparsedPublicKey, ED25519};
use serde_json::Value;
use std::time::Duration;

const LATEST: &str = "https://api.github.com/repos/mtoan2111/tKey/releases/latest";
const DOWNLOAD: &str = "https://github.com/mtoan2111/tKey/releases/download";
const KEY: &[u8; 32] = include_bytes!("update.pub");
const CURRENT: &str = env!("CARGO_PKG_VERSION");
const TARGET: &str = if cfg!(all(windows, target_arch = "aarch64")) {
    "Windows-arm64.zip"
} else if cfg!(all(windows, target_arch = "x86")) {
    "Windows-x86.zip"
} else if cfg!(windows) {
    "Windows-x64.zip"
} else {
    "macOS.pkg"
};
pub(crate) const MAX_FILE: u64 = 64 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(i32)]
pub(crate) enum Error {
    Network = -1,
    Metadata = -2,
    Missing = -3,
    Signature = -4,
    Empty = -5,
}
type Result<T> = std::result::Result<T, Error>;

fn version(s: &str) -> Result<[u32; 3]> {
    let mut parts = s.split('.');
    let mut numbers = [0; 3];
    for number in &mut numbers {
        let part = parts.next().ok_or(Error::Metadata)?;
        if part.len() > 9
            || part.len() > 1 && part.starts_with('0')
            || !part.bytes().all(|c| c.is_ascii_digit())
        {
            return Err(Error::Metadata);
        }
        *number = part.parse().map_err(|_| Error::Metadata)?;
    }
    if parts.next().is_some() {
        return Err(Error::Metadata);
    }
    Ok(numbers)
}
fn select(json: &[u8], current: &str, target: &str) -> Result<Option<String>> {
    let info: Value = serde_json::from_slice(json).map_err(|_| Error::Metadata)?;
    if info["draft"] != false || info["prerelease"] != false {
        return Err(Error::Metadata);
    }
    let next = info["tag_name"]
        .as_str()
        .and_then(|s| s.strip_prefix('v'))
        .ok_or(Error::Metadata)?;
    if version(next)? <= version(current)? {
        return Ok(None);
    }
    let assets = info["assets"].as_array().ok_or(Error::Metadata)?;
    let name = format!("tKey-{next}-{target}");
    for file in [&name, &format!("{name}.sig")] {
        if !assets
            .iter()
            .any(|a| a["name"].as_str() == Some(file.as_str()) && a["state"] == "uploaded")
        {
            return Err(Error::Missing);
        }
    }
    Ok(Some(next.to_string()))
}

fn get(url: &str, limit: u64) -> Result<Vec<u8>> {
    // Use the same portable provider for Windows GNU, MSVC and macOS.
    #[allow(deprecated)] // ring does not offer hybrid post-quantum TLS.
    let _ = rustls::crypto::ring::default_provider().install_default();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(5)
        .timeout_global(Some(Duration::from_secs(if limit == MAX_FILE {
            120
        } else {
            20
        })))
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .get(url)
        .header("User-Agent", concat!("tKey/", env!("CARGO_PKG_VERSION")))
        .call()
        .map_err(|_| Error::Network)?;
    match response.status().as_u16() {
        200 => response
            .body_mut()
            .with_config()
            .limit(limit)
            .read_to_vec()
            .map_err(|_| Error::Network),
        404 if url == LATEST => Err(Error::Empty),
        404 => Err(Error::Missing),
        _ => Err(Error::Network),
    }
}

pub(crate) fn check() -> Result<Option<String>> {
    select(&get(LATEST, 1024 * 1024)?, CURRENT, TARGET)
}
fn verify(key: &[u8], file: &str, bytes: &[u8], signature: &[u8]) -> Result<()> {
    let mut message = format!("tKey-update-v1\n{file}\n").into_bytes();
    message.extend_from_slice(bytes);
    UnparsedPublicKey::new(&ED25519, key)
        .verify(&message, signature)
        .map_err(|_| Error::Signature)
}
fn fetch(next: &str, current: &str, target: &str) -> Result<Vec<u8>> {
    if version(next)? <= version(current)? {
        return Err(Error::Metadata);
    }
    let name = format!("tKey-{next}-{target}");
    let url = format!("{DOWNLOAD}/v{next}/{name}");
    let sig = get(&format!("{url}.sig"), 1024)?;
    if sig.len() != 64 {
        return Err(Error::Signature);
    }
    let bytes = get(&url, MAX_FILE)?;
    verify(KEY, &name, &bytes, &sig)?;
    Ok(bytes)
}
pub(crate) fn download(next: &str) -> Result<Vec<u8>> {
    fetch(next, CURRENT, TARGET)
}

#[cfg(target_os = "macos")]
mod bridge {
    use super::*;
    use std::ffi::{c_char, CStr};
    // Caller provides a writable 32-byte version buffer.
    #[no_mangle]
    unsafe extern "C" fn tk_update_check(out: *mut c_char) -> i32 {
        match check() {
            Ok(Some(v)) if !out.is_null() && v.len() < 32 => {
                std::ptr::copy_nonoverlapping(v.as_ptr(), out.cast(), v.len());
                *out.add(v.len()) = 0;
                1
            }
            Ok(None) => 0,
            Ok(Some(_)) => Error::Metadata as i32,
            Err(e) => e as i32,
        }
    }
    // The Swift client copies the verified bytes synchronously in this callback.
    #[no_mangle]
    unsafe extern "C" fn tk_update_download(
        next: *const c_char,
        ctx: *mut std::ffi::c_void,
        receive: extern "C" fn(*mut std::ffi::c_void, *const u8, usize),
    ) -> i32 {
        let Ok(next) = CStr::from_ptr(next).to_str() else {
            return Error::Metadata as i32;
        };
        match download(next) {
            Ok(bytes) => {
                receive(ctx, bytes.as_ptr(), bytes.len());
                0
            }
            Err(e) => e as i32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};
    fn fixture(tag: &str) -> Value {
        serde_json::json!({"draft":false,"prerelease":false,"tag_name":tag,
        "assets":[{"name":"tKey-0.2.12-macOS.pkg","state":"uploaded"},{"name":"tKey-0.2.12-macOS.pkg.sig","state":"uploaded"}]})
    }
    #[test]
    fn stable_newer_release_only() {
        let mut info = fixture("v0.2.12");
        let choose = |value: &Value, current: &str| {
            select(value.to_string().as_bytes(), current, "macOS.pkg")
        };
        assert_eq!(choose(&info, "0.2.9"), Ok(Some("0.2.12".into())));
        assert_eq!(choose(&info, "0.2.12"), Ok(None));
        assert_eq!(choose(&info, "0.3.0"), Ok(None));
        assert_eq!(
            select(info.to_string().as_bytes(), "0.2.9", "Windows-x64.zip"),
            Err(Error::Missing)
        );
        info["prerelease"] = true.into();
        assert_eq!(choose(&info, "0.2.9"), Err(Error::Metadata));
        info["prerelease"] = false.into();
        info["assets"][1]["state"] = "new".into();
        assert_eq!(choose(&info, "0.2.9"), Err(Error::Missing));
        for tag in [
            "v0.2.99-rc",
            "v1.0.1/../pkg",
            "v01.2.3",
            "v.1.2",
            "v1.2",
            "v1.2.+3",
        ] {
            assert_eq!(choose(&fixture(tag), "0.2.9"), Err(Error::Metadata));
        }
        assert_eq!(download(CURRENT), Err(Error::Metadata));
    }
    #[test]
    fn signature_binds_target_version_and_payload() {
        let key = Ed25519KeyPair::from_seed_unchecked(&[42; 32]).unwrap();
        let file = "tKey-1.0.0-macOS.pkg";
        let sig = key.sign(format!("tKey-update-v1\n{file}\noriginal").as_bytes());
        let valid = |name, bytes| verify(key.public_key().as_ref(), name, bytes, sig.as_ref());
        assert_eq!(valid(file, b"original"), Ok(()));
        assert_eq!(valid(file, b"tampered"), Err(Error::Signature));
        assert_eq!(
            valid("tKey-2.0.0-macOS.pkg", b"original"),
            Err(Error::Signature)
        );
        assert_eq!(
            valid("tKey-1.0.0-Windows-x64.zip", b"original"),
            Err(Error::Signature)
        );
        assert_eq!(
            verify(KEY, file, b"original", sig.as_ref()),
            Err(Error::Signature)
        );
    }
    #[test]
    #[ignore = "explicit GitHub release smoke test"]
    fn live_release() {
        let json = get(LATEST, 1024 * 1024).unwrap();
        for target in [
            "macOS.pkg",
            "Windows-x64.zip",
            "Windows-x86.zip",
            "Windows-arm64.zip",
        ] {
            let next = select(&json, "0.0.0", target).unwrap().unwrap();
            let bytes = fetch(&next, "0.0.0", target).unwrap();
            eprintln!("Verified tKey {next} {target} ({} bytes)", bytes.len());
            assert_eq!(select(&json, &next, target).unwrap(), None);
        }
    }
}
