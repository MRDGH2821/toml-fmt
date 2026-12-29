mod common;

use std::fs;
use std::path::Path;
use std::process::Stdio;

use common::{
    TempDir as SharedTempDir, assert_clean_ok, assert_err_exit, cmd_isolated, run_with_stdin,
};

fn temp_dir(name: &str) -> SharedTempDir {
    SharedTempDir::new("toml-fmt-modes-test", name)
}

fn temp_artifacts_in(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap().flatten() {
        if let Ok(name) = entry.file_name().into_string()
            && name.starts_with(".toml-fmt.")
            && name.ends_with(".tmp")
        {
            found.push(name);
        }
    }
    found
}

#[test]
fn in_place_rewrites_unformatted_file_atomically_and_leaves_no_temp_files() {
    let dir = temp_dir("in-place-update");
    let xdg = temp_dir("in-place-update-xdg");
    let path = dir.write("config.toml", "a = 1");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    }

    for flag in ["-i", "--in-place"] {
        fs::write(&path, "a = 1").unwrap();
        let out = cmd_isolated(xdg.path())
            .current_dir(dir.path())
            .args([flag])
            .arg(&path)
            .output()
            .unwrap();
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
    let dir = temp_dir("in-place-skip");
    let xdg = temp_dir("in-place-skip-xdg");
    let path = dir.write("clean.toml", "a = 1\n");

    #[cfg(unix)]
    let before_ino = {
        use std::os::unix::fs::MetadataExt;
        fs::metadata(&path).unwrap().ino()
    };
    let before_mtime = fs::metadata(&path).unwrap().modified().unwrap();

    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg("-i")
        .arg(&path)
        .output()
        .unwrap();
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
    let dir = temp_dir("in-place-conflicts");
    let xdg = temp_dir("in-place-conflicts-xdg");
    let path = dir.write("sample.toml", "a = 1\n");

    for args in [
        vec!["-i"],
        vec!["--in-place", "-"],
        vec!["-i", "--check", path.to_str().unwrap()],
        vec!["--in-place", "--diff", path.to_str().unwrap()],
    ] {
        let out = cmd_isolated(xdg.path())
            .current_dir(dir.path())
            .args(&args)
            .output()
            .unwrap();
        assert_err_exit(&out, 2, None);
    }
}

#[test]
fn check_exits_0_when_clean_and_1_when_unformatted_without_writing() {
    let dir = temp_dir("check");
    let xdg = temp_dir("check-xdg");
    let clean = dir.write("clean.toml", "a = 1\n");
    let dirty = dir.write("dirty.toml", "b = 2");

    let ok = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["--check"])
        .arg(&clean)
        .output()
        .unwrap();
    assert_clean_ok(&ok);

    let fail = cmd_isolated(xdg.path())
        .current_dir(dir.path())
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
    let dir = temp_dir("diff");
    let xdg = temp_dir("diff-xdg");
    let clean = dir.write("clean.toml", "a = 1\n");
    let dirty = dir.write("dirty.toml", "a = 1");

    let ok = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["--diff"])
        .arg(&clean)
        .output()
        .unwrap();
    assert_clean_ok(&ok);

    let fail = cmd_isolated(xdg.path())
        .current_dir(dir.path())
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
    let dir = temp_dir("walk");
    let xdg = temp_dir("walk-xdg");
    dir.write("b.toml", "b = 2\n");
    dir.write("nested/a.toml", "a = 1\n");
    dir.write("nested/deeper/c.toml", "c = 3");
    dir.write("ignored.txt", "not toml");
    dir.write(".git/config.toml", "git = true");
    let extra = dir.write("explicit.cfg", "d = 4");

    // Default stdout mode combines directory traversal + explicit file path.
    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&dir.0)
        .arg(&extra)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "b = 2\na = 1\nc = 3\nd = 4\n"
    );

    // Check mode finds nested/deeper/c.toml and explicit.cfg, ignores .git and ignored.txt.
    let check = cmd_isolated(xdg.path())
        .current_dir(dir.path())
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
    let in_place = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["-i"])
        .arg(&dir.0)
        .output()
        .unwrap();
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
    let empty = temp_dir("walk-empty");
    let empty_out = cmd_isolated(xdg.path())
        .current_dir(empty.path())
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
    let dir = temp_dir("precedence");
    let xdg = temp_dir("precedence-xdg");
    let dirty = dir.write("dirty.toml", "a = 1");
    let missing = dir.0.join("missing.toml");

    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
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
    let dir = temp_dir("signals");
    let xdg = temp_dir("signals-xdg");
    for (sig, expected_code) in [(libc::SIGTERM, 143), (libc::SIGINT, 130)] {
        let child = common::cmd_isolated(&xdg.0)
            .current_dir(&dir.0)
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
