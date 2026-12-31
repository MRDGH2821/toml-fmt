mod common;

use std::fs;
use std::io::Write;
use std::process::Stdio;

use common::{
    TempDir as SharedTempDir, assert_err_exit, assert_ok_stdout, cmd_isolated, run_args,
    run_with_stdin,
};

fn temp_dir(name: &str) -> SharedTempDir {
    SharedTempDir::new("toml-fmt-cli-test", name)
}

#[test]
fn formats_stdin_with_no_args_and_with_dash() {
    let input = "# comment\ninline = {\n  a = 1,\n}\n";

    for args in [&[][..], &["-"][..]] {
        let out = run_with_stdin(args, input);
        assert_ok_stdout(&out, input);
        assert!(out.stderr.is_empty());
    }
}

#[test]
fn cli_flags_do_not_format_disabled_document() {
    let input = "# toml-fmt: disable-file = [\"all\"]\n\n\"z\"  =  \"hello\"\narr = [\"alpha\", \"beta\", \"gamma\"]\n\n\n[a.b]\nx  =  1\n";
    let out = run_with_stdin(
        &[
            "--sort-keys",
            "--sort-tables",
            "--quote-keys",
            "remove",
            "--quote-style",
            "single",
            "--indent-size",
            "4",
            "--max-line-length",
            "20",
            "--expand-table-depth",
            "0",
            "--collapse-table-depth",
            "0",
            "--array-trailing-comma=false",
        ],
        input,
    );
    assert_ok_stdout(&out, input);
    assert!(out.stderr.is_empty());
}

#[test]
fn cli_flag_does_not_override_matching_disabled_option() {
    let input = "# toml-fmt: disable-file = [\"sort.keys\"]\n\nz = 1\na = 2\n";
    let out = run_with_stdin(&["--sort-keys"], input);
    assert_ok_stdout(&out, input);
    assert!(out.stderr.is_empty());
}

fn assert_stdout_unchanged_file(out: &std::process::Output, path: &std::path::Path, content: &str) {
    assert_ok_stdout(out, content);
    assert!(out.stderr.is_empty());
    assert_eq!(fs::read_to_string(path).unwrap(), content);
}

#[test]
fn formats_file_to_stdout_without_modifying_disk() {
    let dir = temp_dir("file-stdout");
    let xdg = temp_dir("file-stdout-xdg");
    let content = "# keep me\n[pkg]\nname = \"toml-fmt\"\n";
    let path = dir.write("sample.toml", content);

    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&path)
        .output()
        .unwrap();
    assert_stdout_unchanged_file(&out, &path, content);
}

#[test]
fn formats_multiple_files_in_order() {
    let dir = temp_dir("multi-file");
    let xdg = temp_dir("multi-file-xdg");
    let first = "a = 1\n";
    let second = "b = 2\n";
    let p1 = dir.write("first.toml", first);
    let p2 = dir.write("second.toml", second);

    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args([&p1, &p2])
        .output()
        .unwrap();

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
fn toml_version_v1_0_0_accepts_multiline_array_inside_inline_table() {
    let input = "x = { a = [\n  1\n] }\n";
    let out = run_with_stdin(&["--toml-version", "v1.0.0"], input);

    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stderr.is_empty());
    let formatted = String::from_utf8(out.stdout).unwrap();
    assert!(formatted.contains("1"));
    let second = run_with_stdin(&["--toml-version", "v1.0.0"], &formatted);
    assert_eq!(
        second.status.code(),
        Some(0),
        "output must remain valid v1.0.0; stderr: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(String::from_utf8(second.stdout).unwrap(), formatted);
}

#[test]
fn toml_version_v1_0_0_formats_nav_sample_and_rejects_multiline_braces() {
    let nav = "nav = [\n  { Home = \"index.md\" },\n  { Tutorials = [\n    { \"Create Your First Project\" = \"tutorials/first-project.md\" },\n    { \"Use the Agent Plugin\" = \"tutorials/using-agent-plugin.md\" }\n  ] }\n]\n";
    let out = run_with_stdin(&["--toml-version", "v1.0.0"], nav);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let formatted = String::from_utf8(out.stdout).unwrap();
    let second = run_with_stdin(&["--toml-version", "v1.0.0"], &formatted);
    assert_eq!(second.status.code(), Some(0));
    assert_eq!(String::from_utf8(second.stdout).unwrap(), formatted);

    let bad = run_with_stdin(
        &["--toml-version", "v1.0.0"],
        "x = { a = [\n  1\n],\n  b = 2 }\n",
    );
    assert_eq!(bad.status.code(), Some(3));
    assert!(
        String::from_utf8_lossy(&bad.stderr)
            .contains("multiline inline tables are not allowed in TOML v1.0.0")
    );
}

#[test]
fn cli_usage_errors_exit_2_with_prefixed_stderr() {
    for args in [&["--unknown-flag"][..], &["--toml-version", "v9.9.9"][..]] {
        let out = run_args(args);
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
    let dir = temp_dir("errors");
    let xdg = temp_dir("errors-xdg");
    let missing = dir.0.join("does-not-exist.toml");

    let io_out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&missing)
        .output()
        .unwrap();
    assert_err_exit(&io_out, 3, None);

    let parse_out = run_with_stdin(&[], "bad = [1, 2\n");
    assert_err_exit(&parse_out, 3, None);
}

#[test]
fn double_dash_terminates_options() {
    let dir = temp_dir("double-dash");
    let xdg = temp_dir("double-dash-xdg");
    let content = "flag_like = true\n";
    let path = dir.write("-weird.toml", content);

    let out = cmd_isolated(xdg.path())
        .current_dir(&dir.0)
        .args(["--", "-weird.toml"])
        .output()
        .unwrap();

    assert_stdout_unchanged_file(&out, &path, content);
}

#[test]
fn help_and_version_flags_work_in_short_and_long_forms() {
    for (flag, needles) in [
        ("-h", &["default: v1.1.0", "Examples:"][..]),
        ("--help", &["default: v1.1.0", "Examples:"][..]),
        ("-V", &[env!("CARGO_PKG_VERSION")][..]),
        ("--version", &[env!("CARGO_PKG_VERSION")][..]),
    ] {
        let out = run_args([flag]);
        assert_eq!(out.status.code(), Some(0), "flag: {flag}");
        assert!(out.stderr.is_empty());
        let stdout = String::from_utf8_lossy(&out.stdout);
        let normalized = stdout.split_whitespace().collect::<Vec<_>>().join(" ");
        for needle in needles {
            assert!(
                normalized.contains(needle),
                "missing {needle:?} for {flag}:\n{stdout}"
            );
        }
    }
}

#[test]
fn early_closed_stdout_exits_cleanly_without_panic() {
    let mut large = String::new();
    for i in 0..5000 {
        large.push_str(&format!("key_{i} = \"value_{i}\"\n"));
    }

    let dir = temp_dir("broken-pipe");
    let xdg = temp_dir("broken-pipe-xdg");
    let mut child = common::cmd_isolated(&xdg.0)
        .current_dir(&dir.0)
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
