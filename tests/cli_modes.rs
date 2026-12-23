use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

const BIN: &str = env!("CARGO_BIN_EXE_toml-fmt");

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "toml-fmt-modes-test-{}-{}-{name}",
            std::process::id(),
            id
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn write(&self, rel: &str, content: &str) -> PathBuf {
        let path = self.0.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, content).unwrap();
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run_with_stdin(args: &[&str], stdin_data: &str) -> std::process::Output {
    let mut child = Command::new(BIN)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin_data.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn temp_artifacts_in(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(".toml-fmt.") && name.ends_with(".tmp"))
        .collect()
}

#[test]
fn in_place_rewrites_unformatted_file_atomically_and_leaves_no_temp_files() {
    let dir = TempDir::new("in-place-update");
    let path = dir.write("config.toml", "a = 1");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    }

    for flag in ["-i", "--in-place"] {
        fs::write(&path, "a = 1").unwrap();
        let out = Command::new(BIN).args([flag]).arg(&path).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "flag: {flag}");
        assert!(out.stdout.is_empty());
        assert!(out.stderr.is_empty());
        assert_eq!(fs::read_to_string(&path).unwrap(), "a = 1\n");
        assert!(temp_artifacts_in(&dir.0).is_empty());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o640, "permissions should be preserved for {flag}");
        }
    }
}

#[test]
fn in_place_skips_rewriting_unchanged_files() {
    let dir = TempDir::new("in-place-skip");
    let path = dir.write("clean.toml", "a = 1\n");

    #[cfg(unix)]
    let before_ino = {
        use std::os::unix::fs::MetadataExt;
        fs::metadata(&path).unwrap().ino()
    };
    let before_mtime = fs::metadata(&path).unwrap().modified().unwrap();

    let out = Command::new(BIN).arg("-i").arg(&path).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty());
    assert!(out.stderr.is_empty());
    assert_eq!(
        fs::metadata(&path).unwrap().modified().unwrap(),
        before_mtime
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(fs::metadata(&path).unwrap().ino(), before_ino);
    }
}

#[test]
fn in_place_with_stdin_or_conflicting_flags_exits_2() {
    let dir = TempDir::new("in-place-conflicts");
    let path = dir.write("sample.toml", "a = 1\n");

    for args in [
        vec!["-i"],
        vec!["--in-place", "-"],
        vec!["-i", "--check", path.to_str().unwrap()],
        vec!["--in-place", "--diff", path.to_str().unwrap()],
    ] {
        let out = Command::new(BIN).args(&args).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "args: {args:?}");
        assert!(out.stdout.is_empty(), "args: {args:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.starts_with("toml-fmt:"),
            "expected toml-fmt: prefix for {args:?}, got: {stderr:?}"
        );
    }
}

#[test]
fn check_exits_0_when_clean_and_1_when_unformatted_without_writing() {
    let dir = TempDir::new("check");
    let clean = dir.write("clean.toml", "a = 1\n");
    let dirty = dir.write("dirty.toml", "b = 2");

    let ok = Command::new(BIN)
        .args(["--check"])
        .arg(&clean)
        .output()
        .unwrap();
    assert_eq!(ok.status.code(), Some(0));
    assert!(ok.stdout.is_empty());
    assert!(ok.stderr.is_empty());

    let fail = Command::new(BIN)
        .args(["--check"])
        .args([&clean, &dirty])
        .output()
        .unwrap();
    assert_eq!(fail.status.code(), Some(1));
    assert!(fail.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&fail.stderr);
    assert!(stderr.starts_with("toml-fmt:"), "got: {stderr:?}");
    assert!(stderr.contains("dirty.toml"), "got: {stderr:?}");
    assert!(!stderr.contains("clean.toml"), "got: {stderr:?}");
    assert_eq!(fs::read_to_string(&dirty).unwrap(), "b = 2");

    let stdin_dirty = run_with_stdin(&["--check"], "c = 3");
    assert_eq!(stdin_dirty.status.code(), Some(1));
    assert!(stdin_dirty.stdout.is_empty());
    let stdin_err = String::from_utf8_lossy(&stdin_dirty.stderr);
    assert!(stdin_err.starts_with("toml-fmt:"), "got: {stdin_err:?}");
    assert!(stdin_err.contains("<stdin>"), "got: {stdin_err:?}");

    let stdin_clean = run_with_stdin(&["--check"], "c = 3\n");
    assert_eq!(stdin_clean.status.code(), Some(0));
    assert!(stdin_clean.stdout.is_empty());
    assert!(stdin_clean.stderr.is_empty());
}

#[test]
fn diff_prints_unified_diff_without_writing_and_respects_no_color() {
    let dir = TempDir::new("diff");
    let clean = dir.write("clean.toml", "a = 1\n");
    let dirty = dir.write("dirty.toml", "a = 1");

    let ok = Command::new(BIN)
        .args(["--diff"])
        .arg(&clean)
        .output()
        .unwrap();
    assert_eq!(ok.status.code(), Some(0));
    assert!(ok.stdout.is_empty());
    assert!(ok.stderr.is_empty());

    let fail = Command::new(BIN)
        .env("NO_COLOR", "1")
        .args(["--diff"])
        .arg(&dirty)
        .output()
        .unwrap();
    assert_eq!(fail.status.code(), Some(1));
    assert!(fail.stderr.is_empty());
    let stdout = String::from_utf8_lossy(&fail.stdout);
    assert!(stdout.contains("--- a/"), "got: {stdout:?}");
    assert!(stdout.contains("+++ b/"), "got: {stdout:?}");
    assert!(stdout.contains("@@ "), "got: {stdout:?}");
    assert!(stdout.contains("-a = 1\n"), "got: {stdout:?}");
    assert!(stdout.contains("+a = 1\n"), "got: {stdout:?}");
    assert!(
        stdout.contains("\\ No newline at end of file"),
        "got: {stdout:?}"
    );
    assert!(
        !stdout.contains('\x1b'),
        "unexpected ANSI escape sequence: {stdout:?}"
    );
    assert_eq!(fs::read_to_string(&dirty).unwrap(), "a = 1");

    let stdin_diff = run_with_stdin(&["--diff", "-"], "x = 1");
    assert_eq!(stdin_diff.status.code(), Some(1));
    let stdin_stdout = String::from_utf8_lossy(&stdin_diff.stdout);
    assert!(
        stdin_stdout.contains("--- <stdin>"),
        "got: {stdin_stdout:?}"
    );
    assert!(
        stdin_stdout.contains("+++ <stdin>"),
        "got: {stdin_stdout:?}"
    );
}

#[test]
fn traverses_directories_recursively_in_deterministic_order() {
    let dir = TempDir::new("walk");
    dir.write("b.toml", "b = 2\n");
    dir.write("nested/a.toml", "a = 1\n");
    dir.write("nested/deeper/c.toml", "c = 3");
    dir.write("ignored.txt", "not toml");
    dir.write(".git/config.toml", "git = true");
    let extra = dir.write("explicit.cfg", "d = 4");

    // Default stdout mode combines directory traversal + explicit file path.
    let out = Command::new(BIN).arg(&dir.0).arg(&extra).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "b = 2\na = 1\nc = 3\nd = 4\n"
    );

    // Check mode finds nested/deeper/c.toml and explicit.cfg, ignores .git and ignored.txt.
    let check = Command::new(BIN)
        .args(["--check"])
        .arg(&dir.0)
        .arg(&extra)
        .output()
        .unwrap();
    assert_eq!(check.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&check.stderr);
    assert!(stderr.contains("c.toml"), "got: {stderr:?}");
    assert!(stderr.contains("explicit.cfg"), "got: {stderr:?}");
    assert!(!stderr.contains("ignored.txt"), "got: {stderr:?}");
    assert!(!stderr.contains(".git"), "got: {stderr:?}");

    // In-place updates discovered .toml files and skips .git / ignored.txt.
    let in_place = Command::new(BIN).args(["-i"]).arg(&dir.0).output().unwrap();
    assert_eq!(in_place.status.code(), Some(0));
    assert_eq!(
        fs::read_to_string(dir.0.join("nested/deeper/c.toml")).unwrap(),
        "c = 3\n"
    );
    assert_eq!(
        fs::read_to_string(dir.0.join(".git/config.toml")).unwrap(),
        "git = true"
    );
    assert_eq!(
        fs::read_to_string(dir.0.join("ignored.txt")).unwrap(),
        "not toml"
    );

    // Empty directory exits 0.
    let empty = TempDir::new("walk-empty");
    let empty_out = Command::new(BIN)
        .args(["--check"])
        .arg(&empty.0)
        .output()
        .unwrap();
    assert_eq!(empty_out.status.code(), Some(0));
    assert!(empty_out.stdout.is_empty());
    assert!(empty_out.stderr.is_empty());
}

#[test]
fn io_or_parse_error_exit_3_takes_precedence_over_check_exit_1() {
    let dir = TempDir::new("precedence");
    let dirty = dir.write("dirty.toml", "a = 1");
    let missing = dir.0.join("missing.toml");

    let out = Command::new(BIN)
        .args(["--check"])
        .args([&dirty, &missing])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("dirty.toml"), "got: {stderr:?}");
    assert!(stderr.contains("missing.toml"), "got: {stderr:?}");
}

#[cfg(unix)]
#[test]
fn sigterm_and_sigint_exit_with_standard_signal_codes() {
    for (sig, expected_code) in [(libc::SIGTERM, 143), (libc::SIGINT, 130)] {
        let child = Command::new(BIN)
            .args(["--check"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();

        // Wait briefly so the child installs its signal handlers before blocking on stdin.
        std::thread::sleep(std::time::Duration::from_millis(50));
        unsafe {
            libc::kill(child.id() as libc::pid_t, sig);
        }

        let out = child.wait_with_output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(expected_code),
            "expected exit {expected_code} for signal {sig}"
        );
    }
}
