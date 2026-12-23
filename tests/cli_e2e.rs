use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

const BIN: &str = env!("CARGO_BIN_EXE_toml-fmt");

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "toml-fmt-cli-test-{}-{}-{name}",
            std::process::id(),
            id
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn write(&self, name: &str, content: &str) -> PathBuf {
        let path = self.0.join(name);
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

#[test]
fn formats_stdin_with_no_args_and_with_dash() {
    let input = "# comment\ninline = {\n  a = 1,\n}\n";

    for args in [&[][..], &["-"][..]] {
        let out = run_with_stdin(args, input);
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(String::from_utf8_lossy(&out.stdout), input);
        assert!(out.stderr.is_empty());
    }
}

#[test]
fn formats_file_to_stdout_without_modifying_disk() {
    let dir = TempDir::new("file-stdout");
    let content = "# keep me\n[pkg]\nname = \"toml-fmt\"\n";
    let path = dir.write("sample.toml", content);

    let out = Command::new(BIN).arg(&path).output().unwrap();

    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), content);
    assert!(out.stderr.is_empty());
    assert_eq!(fs::read_to_string(&path).unwrap(), content);
}

#[test]
fn formats_multiple_files_in_order() {
    let dir = TempDir::new("multi-file");
    let first = "a = 1\n";
    let second = "b = 2\n";
    let p1 = dir.write("first.toml", first);
    let p2 = dir.write("second.toml", second);

    let out = Command::new(BIN).args([&p1, &p2]).output().unwrap();

    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{first}{second}")
    );
    assert!(out.stderr.is_empty());
}

#[test]
fn toml_version_v1_0_0_rejects_v1_1_syntax() {
    let out = run_with_stdin(&["--toml-version", "v1.0.0"], "inline = { a = 1, }\n");

    assert_eq!(out.status.code(), Some(3));
    assert!(out.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.starts_with("toml-fmt:"),
        "expected toml-fmt: prefix, got: {stderr:?}"
    );
}

#[test]
fn cli_usage_errors_exit_2_with_prefixed_stderr() {
    for args in [&["--unknown-flag"][..], &["--toml-version", "v9.9.9"][..]] {
        let out = Command::new(BIN).args(args).output().unwrap();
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
fn parse_and_io_errors_exit_3_with_prefixed_stderr() {
    let dir = TempDir::new("errors");
    let missing = dir.0.join("does-not-exist.toml");

    let io_out = Command::new(BIN).arg(&missing).output().unwrap();
    assert_eq!(io_out.status.code(), Some(3));
    assert!(io_out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&io_out.stderr).starts_with("toml-fmt:"));

    let parse_out = run_with_stdin(&[], "bad = [1, 2\n");
    assert_eq!(parse_out.status.code(), Some(3));
    assert!(parse_out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&parse_out.stderr).starts_with("toml-fmt:"));
}

#[test]
fn double_dash_terminates_options() {
    let dir = TempDir::new("double-dash");
    let content = "flag_like = true\n";
    let path = dir.write("-weird.toml", content);

    let out = Command::new(BIN)
        .current_dir(&dir.0)
        .args(["--", "-weird.toml"])
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), content);
    assert!(out.stderr.is_empty());
    assert_eq!(fs::read_to_string(&path).unwrap(), content);
}

#[test]
fn help_and_version_flags_work_in_short_and_long_forms() {
    for flag in ["-h", "--help"] {
        let out = Command::new(BIN).arg(flag).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "flag: {flag}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains("default: v1.1.0"), "{stdout}");
        assert!(stdout.contains("Examples:"), "{stdout}");
        assert!(out.stderr.is_empty());
    }

    for flag in ["-V", "--version"] {
        let out = Command::new(BIN).arg(flag).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "flag: {flag}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.contains(env!("CARGO_PKG_VERSION")),
            "expected version in {stdout:?}"
        );
        assert!(out.stderr.is_empty());
    }
}

#[test]
fn early_closed_stdout_exits_cleanly_without_panic() {
    let mut large = String::new();
    for i in 0..5000 {
        large.push_str(&format!("key_{i} = \"value_{i}\"\n"));
    }

    let mut child = Command::new(BIN)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    // Drop stdout immediately to trigger BrokenPipe / SIGPIPE on write.
    drop(child.stdout.take());
    child
        .stdin
        .take()
        .unwrap()
        .write_all(large.as_bytes())
        .unwrap();

    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(
        out.stderr.is_empty(),
        "unexpected stderr on BrokenPipe: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}
