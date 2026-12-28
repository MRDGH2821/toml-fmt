use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[cfg(unix)]
mod signal {
    use std::cell::UnsafeCell;
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;
    use std::sync::Once;
    use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

    const MAX_PATH_BYTES: usize = 4096;
    const STATE_EMPTY: u8 = 0;
    const STATE_WRITING: u8 = 1;
    const STATE_READY: u8 = 2;
    const STATE_CLAIMED: u8 = 3;

    struct PathSlot(UnsafeCell<[u8; MAX_PATH_BYTES]>);
    // Safety: Access is synchronized by `ACTIVE_TEMP_STATE` transitions
    // (`EMPTY -> WRITING -> READY -> CLAIMED -> EMPTY`).
    unsafe impl Sync for PathSlot {}

    static ACTIVE_TEMP_PATH: PathSlot = PathSlot(UnsafeCell::new([0; MAX_PATH_BYTES]));
    static ACTIVE_TEMP_STATE: AtomicU8 = AtomicU8::new(STATE_EMPTY);
    static INTERRUPTED: AtomicBool = AtomicBool::new(false);
    static INSTALL_ONCE: Once = Once::new();

    extern "C" fn handle_signal(sig: libc::c_int) {
        INTERRUPTED.store(true, Ordering::Release);
        cleanup_active_temp_path();
        // Safety: `_exit` is async-signal-safe and exits with standard 128 + signal code.
        unsafe {
            libc::_exit(128 + sig);
        }
    }

    pub(crate) fn cleanup_active_temp_path() {
        if ACTIVE_TEMP_STATE
            .compare_exchange(
                STATE_READY,
                STATE_CLAIMED,
                Ordering::Acquire,
                Ordering::Relaxed,
            )
            .is_ok()
        {
            // Safety: `STATE_CLAIMED` grants exclusive read access to the NUL-terminated path,
            // and `libc::unlink` is async-signal-safe.
            unsafe {
                let ptr = ACTIVE_TEMP_PATH.0.get() as *const libc::c_char;
                libc::unlink(ptr);
            }
            ACTIVE_TEMP_STATE.store(STATE_EMPTY, Ordering::Release);
        }
    }

    pub fn install_handlers() {
        INSTALL_ONCE.call_once(|| {
            // Safety: `handle_signal` only uses atomic operations, `unlink`, and `_exit`.
            unsafe {
                let mut sa: libc::sigaction = std::mem::zeroed();
                sa.sa_sigaction = handle_signal as *const () as libc::sighandler_t;
                libc::sigemptyset(&mut sa.sa_mask);
                sa.sa_flags = 0;
                libc::sigaction(libc::SIGINT, &sa, std::ptr::null_mut());
                libc::sigaction(libc::SIGTERM, &sa, std::ptr::null_mut());
            }
        });
    }

    pub fn register_temp_path(path: &Path) -> bool {
        let bytes = OsStr::as_bytes(path.as_os_str());
        if bytes.is_empty() || bytes.len() >= MAX_PATH_BYTES || bytes.contains(&0) {
            return false;
        }
        if ACTIVE_TEMP_STATE
            .compare_exchange(
                STATE_EMPTY,
                STATE_WRITING,
                Ordering::Acquire,
                Ordering::Relaxed,
            )
            .is_err()
        {
            return false;
        }
        // Safety: `STATE_WRITING` grants exclusive write access while no handler can read it.
        unsafe {
            let buf = &mut *ACTIVE_TEMP_PATH.0.get();
            buf[..bytes.len()].copy_from_slice(bytes);
            buf[bytes.len()] = 0;
        }
        ACTIVE_TEMP_STATE.store(STATE_READY, Ordering::Release);
        true
    }

    pub fn unregister_temp_path() {
        let _ = ACTIVE_TEMP_STATE.compare_exchange(
            STATE_READY,
            STATE_EMPTY,
            Ordering::AcqRel,
            Ordering::Relaxed,
        );
    }

    #[cfg(test)]
    pub(crate) fn is_interrupted() -> bool {
        INTERRUPTED.load(Ordering::Acquire)
    }
}

#[cfg(not(unix))]
mod signal {
    use std::path::Path;

    pub fn install_handlers() {}

    pub fn register_temp_path(_path: &Path) -> bool {
        false
    }

    pub fn unregister_temp_path() {}
}

pub fn install_signal_handlers() {
    signal::install_handlers();
}

struct TempGuard {
    path: PathBuf,
    active: bool,
    registered: bool,
}

impl TempGuard {
    fn new(path: PathBuf) -> Self {
        let registered = signal::register_temp_path(&path);
        Self {
            path,
            active: true,
            registered,
        }
    }

    fn disarm(mut self) {
        self.active = false;
        if self.registered {
            signal::unregister_temp_path();
            self.registered = false;
        }
    }
}

impl Drop for TempGuard {
    fn drop(&mut self) {
        if self.active {
            let _ = fs::remove_file(&self.path);
        }
        if self.registered {
            signal::unregister_temp_path();
        }
    }
}

pub fn write_file_atomically(target: &Path, content: &[u8]) -> io::Result<()> {
    let parent = match target.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    let perms = match fs::metadata(target) {
        Ok(metadata) => Some(metadata.permissions()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => None,
        Err(err) => return Err(err),
    };
    let pid = std::process::id();

    let (mut file, guard) = loop {
        let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp_path = parent.join(format!(".toml-fmt.{pid}.{id}.tmp"));
        let guard = TempGuard::new(temp_path.clone());
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
        {
            Ok(file) => break (file, guard),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
                // Another file already occupied this name; disarm without removing it.
                guard.disarm();
                continue;
            }
            Err(err) => {
                guard.disarm();
                return Err(err);
            }
        }
    };

    file.write_all(content)?;
    file.sync_all()?;
    if let Some(perms) = perms {
        file.set_permissions(perms)?;
    }
    drop(file);

    fs::rename(&guard.path, target)?;
    guard.disarm();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static SLOT_LOCK: Mutex<()> = Mutex::new(());

    fn unique_temp_dir(name: &str) -> PathBuf {
        let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "toml-fmt-atomic-unit-{}-{}-{name}",
            std::process::id(),
            id
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn leftover_temps(dir: &Path) -> Vec<String> {
        fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with(".toml-fmt.") && n.ends_with(".tmp"))
            .collect()
    }

    #[test]
    fn writes_new_file_atomically_without_leftover_temp_files() {
        let _lock = SLOT_LOCK.lock().unwrap();
        let dir = unique_temp_dir("create-new");
        let target = dir.join("created.toml");
        assert!(!target.exists());

        write_file_atomically(&target, b"a = 1\n").unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "a = 1\n");
        assert!(leftover_temps(&dir).is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_rename_removes_temp_file() {
        let _lock = SLOT_LOCK.lock().unwrap();
        let dir = unique_temp_dir("failed-rename");
        // Renaming a regular file over an existing directory fails on Unix and Windows.
        let target_dir = dir.join("is_a_dir");
        fs::create_dir(&target_dir).unwrap();

        let err = write_file_atomically(&target_dir, b"new content").unwrap_err();
        assert!(!err.to_string().is_empty());
        assert!(leftover_temps(&dir).is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn signal_cleanup_unlinks_registered_temp_file() {
        let _lock = SLOT_LOCK.lock().unwrap();
        let dir = unique_temp_dir("sig-cleanup");
        let temp_path = dir.join(".toml-fmt.test.tmp");
        fs::write(&temp_path, b"partial").unwrap();

        assert!(signal::register_temp_path(&temp_path));
        signal::cleanup_active_temp_path();
        assert!(!temp_path.exists());
        assert!(!signal::is_interrupted());

        let _ = fs::remove_dir_all(&dir);
    }
}
