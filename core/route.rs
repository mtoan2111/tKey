// SPDX-License-Identifier: GPL-2.0-or-later
//! Coordination between the tray and independent system input sources.
//! A live source advertises readiness in its input thread (Windows) or
//! login session (Mac). The tray can veto either method. No text is shared.
//! Leases are released by the OS even on abnormal termination.

#[cfg(windows)]
mod platform {
    use std::ffi::c_void;
    type Handle = *mut c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateEventW(sa: *const c_void, manual: i32, state: i32, name: *const u16) -> Handle;
        fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> Handle;
        fn CloseHandle(handle: Handle) -> i32;
        fn GetLastError() -> u32;
    }

    pub struct Lease(Handle);
    impl Drop for Lease {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }

    pub struct Signal([u16; 48]);
    impl Signal {
        // Fixed stack storage: no allocations, COM or waiting in the hook.
        pub fn new(method: u32, thread: Option<u32>) -> Self {
            let mut name = [0; 48];
            let prefix = b"Local\\tKey.Input.10.";
            for (out, b) in name.iter_mut().zip(prefix) {
                *out = *b as u16;
            }
            let i = prefix.len();
            name[i] = if thread.is_some() { 78 } else { 86 };
            name[i + 1] = 48 + method as u16;
            let mut id = thread.unwrap_or_default();
            for c in &mut name[i + 2..i + 12] {
                *c = 48 + (id % 10) as u16;
                id /= 10;
            }
            Self(name)
        }
        pub fn acquire(&self) -> Option<Lease> {
            unsafe {
                let h = CreateEventW(std::ptr::null(), 1, 1, self.0.as_ptr());
                if h.is_null() {
                    return None;
                }
                let lease = Lease(h);
                // Only one publisher per scope. Never join an older instance.
                (GetLastError() != 183).then_some(lease)
            }
        }
        pub fn present(&self) -> Option<bool> {
            unsafe {
                let h = OpenEventW(0x00100000, 0, self.0.as_ptr()); // SYNCHRONIZE
                if h.is_null() {
                    return (GetLastError() == 2).then_some(false); // FILE_NOT_FOUND
                }
                CloseHandle(h);
                Some(true)
            }
        }
    }
}

#[cfg(unix)]
mod platform {
    use std::fs::{File, OpenOptions, TryLockError};
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    use std::path::PathBuf;

    // Both bundles run as the logged-in user. Resolve the OS private temp
    // directory, not an app-specific TMPDIR. Never unlink a live lock.
    #[cfg(target_os = "macos")]
    fn directory() -> Option<PathBuf> {
        use std::os::unix::ffi::OsStrExt;
        extern "C" {
            fn confstr(name: i32, buf: *mut u8, len: usize) -> usize;
        }
        let mut buf = [0u8; 1024];
        let n = unsafe { confstr(65537, buf.as_mut_ptr(), buf.len()) }; // _CS_DARWIN_USER_TEMP_DIR
        if n < 2 || n > buf.len() {
            return None;
        }
        Some(PathBuf::from(std::ffi::OsStr::from_bytes(&buf[..n - 1])))
    }
    #[cfg(not(target_os = "macos"))]
    fn directory() -> Option<PathBuf> {
        Some(std::env::temp_dir())
    }

    pub struct Signal(Option<File>);
    pub struct Lease(File);
    impl Drop for Lease {
        fn drop(&mut self) {
            let _ = self.0.unlock();
        }
    }
    impl Signal {
        pub fn new(method: u32, thread: Option<u32>) -> Self {
            let role = if thread.is_some() { "source" } else { "tray" };
            let file = directory().and_then(|dir| {
                let name = format!("vn.tkey.input.10.{role}.{method}");
                let mut opts = OpenOptions::new();
                #[cfg(target_os = "macos")]
                opts.custom_flags(0x100); // O_NOFOLLOW
                let f = opts
                    .create(true)
                    .mode(0o600)
                    .read(true)
                    .write(true)
                    .open(dir.join(name))
                    .ok()?;
                let m = f.metadata().ok()?;
                if !m.is_file() || m.nlink() != 1 || m.mode() & 0o077 != 0 {
                    return None;
                }
                Some(f)
            });
            Self(file)
        }
        pub fn acquire(&self) -> Option<Lease> {
            let f = self.0.as_ref()?.try_clone().ok()?;
            // A simultaneous presence probe can briefly hold a shared
            // lock. Never block the keyboard callback on another process.
            for attempt in 0..3 {
                match f.try_lock() {
                    Ok(()) => return Some(Lease(f)),
                    Err(TryLockError::WouldBlock) if attempt < 2 => std::thread::yield_now(),
                    _ => return None,
                }
            }
            None
        }
        pub fn present(&self) -> Option<bool> {
            let f = self.0.as_ref()?;
            match f.try_lock_shared() {
                Err(TryLockError::WouldBlock) => Some(true),
                Ok(()) => f.unlock().ok().map(|_| false),
                Err(_) => None,
            }
        }
    }
}
use platform::{Lease, Signal};

#[cfg(unix)]
pub fn no_active_source() -> bool {
    (0..=1).all(|method| Signal::new(method, Some(0)).present() == Some(false))
}

pub struct Source {
    _ready: Lease,
    veto: Signal,
}
impl Source {
    pub fn start(vni: bool, thread: u32) -> Option<Self> {
        let method = vni as u32;
        let veto = Signal::new(method, None);
        veto.present()?;
        Some(Self {
            _ready: Signal::new(method, Some(thread)).acquire()?,
            veto,
        })
    }
    pub fn allowed(&self) -> bool {
        self.veto.present() == Some(false)
    }
}

#[derive(Default)]
pub struct Router {
    veto: [Option<Lease>; 2],
    // On macOS the descriptor is opened on configuration, not in the tap.
    #[cfg(unix)]
    ready: Option<Signal>,
    method: Option<u32>,
    valid: bool,
}
impl Router {
    pub fn configure(&mut self, method: usize, compatible: bool) {
        let next = (compatible && method <= 1).then_some(method as u32);
        if self.valid && next == self.method {
            return;
        }
        self.valid = false;
        // Block the old source before permitting the new one.
        for (id, slot) in self.veto.iter_mut().enumerate() {
            if Some(id as u32) != next && slot.is_none() {
                *slot = Signal::new(id as u32, None).acquire();
                if slot.is_none() {
                    return;
                }
            }
        }
        #[cfg(unix)]
        {
            self.ready = next.map(|id| Signal::new(id, Some(0)));
            if self
                .ready
                .as_ref()
                .is_some_and(|signal| signal.present().is_none())
            {
                return;
            }
        }
        if let Some(id) = next {
            self.veto[id as usize] = None;
        }
        self.method = next;
        self.valid = true;
    }
    // Uncertain ownership always passes the event to the OS. Do not
    // attempt a second replacement if a source declined or failed to edit.
    pub fn hook(&self, thread: u32) -> bool {
        if !self.valid {
            return false;
        }
        let Some(method) = self.method else {
            return true;
        };
        #[cfg(windows)]
        {
            thread != 0 && Signal::new(method, Some(thread)).present() == Some(false)
        }
        #[cfg(unix)]
        {
            let _ = (method, thread);
            self.ready.as_ref().and_then(Signal::present) == Some(false)
        }
    }
}
