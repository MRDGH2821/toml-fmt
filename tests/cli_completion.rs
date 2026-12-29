mod common;

use std::fs;
use std::process::Command;

use common::{BIN, TempDir as SharedTempDir, assert_err_exit, assert_ok_stdout, cmd_isolated};

fn temp_dir(name: &str) -> SharedTempDir {
    SharedTempDir::new("toml-fmt-completion-test", name)
}

#[test]
fn completion_generates_self_contained_scripts_for_all_supported_shells() {
    for shell in [
        "bash",
        "zsh",
        "fish",
        "nu",
        "nushell",
        "powershell",
        "pwsh",
        "elvish",
    ] {
        let out = Command::new(BIN)
            .args(["completion", shell])
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "shell {shell} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            out.stderr.is_empty(),
            "unexpected stderr for {shell}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.contains("__complete_word__"),
            "missing __complete_word__ for {shell}:\n{stdout}"
        );
        assert!(
            stdout.contains("toml-fmt"),
            "missing binary name for {shell}:\n{stdout}"
        );
        assert!(
            !stdout.contains("usage complete-word"),
            "script for {shell} must not call external usage CLI:\n{stdout}"
        );
    }
}

#[test]
fn complete_word_completes_flags_and_value_enum_choices() {
    let flag_out = Command::new(BIN)
        .args([
            "__complete_word__",
            "--shell",
            "fish",
            "--line",
            "toml-fmt --sort-k",
        ])
        .output()
        .unwrap();
    assert_eq!(
        flag_out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&flag_out.stderr)
    );
    let flags = String::from_utf8_lossy(&flag_out.stdout);
    assert!(
        flags.contains("--sort-keys"),
        "expected --sort-keys in completion output, got: {flags:?}"
    );

    let enum_out = Command::new(BIN)
        .args([
            "__complete_word__",
            "--shell",
            "fish",
            "--line",
            "toml-fmt --toml-version ",
        ])
        .output()
        .unwrap();
    assert_eq!(
        enum_out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&enum_out.stderr)
    );
    let enums = String::from_utf8_lossy(&enum_out.stdout);
    assert!(
        enums.contains("v1.0.0") && enums.contains("v1.1.0"),
        "expected v1.0.0 and v1.1.0 in completion output, got: {enums:?}"
    );
}

#[cfg(unix)]
#[test]
fn completion_install_splits_streams_refuses_foreign_file_and_supports_force() {
    let home = temp_dir("install");
    let xdg = home.path().join("xdg");
    fs::create_dir_all(&xdg).unwrap();
    let target = xdg.join("fish/completions/toml-fmt.fish");

    let script_out = Command::new(BIN)
        .args(["completion", "fish"])
        .output()
        .unwrap();
    assert_eq!(script_out.status.code(), Some(0));
    let expected_script = String::from_utf8_lossy(&script_out.stdout).into_owned();

    // First install succeeds: empty stdout, status on stderr, file created.
    let installed = cmd_isolated(&xdg)
        .args(["completion", "fish", "--install"])
        .output()
        .unwrap();
    assert_eq!(
        installed.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&installed.stderr)
    );
    assert!(
        installed.stdout.is_empty(),
        "expected empty stdout on --install, got: {:?}",
        String::from_utf8_lossy(&installed.stdout)
    );
    let install_stderr = String::from_utf8_lossy(&installed.stderr);
    assert!(
        install_stderr.contains("installed"),
        "expected install status on stderr, got: {install_stderr:?}"
    );
    assert_eq!(fs::read_to_string(&target).unwrap(), expected_script);

    // Replace with a foreign file; --install without --force refuses with exit 3.
    fs::write(&target, "# custom user completion\n").unwrap();
    let refused = cmd_isolated(&xdg)
        .args(["completion", "fish", "--install"])
        .output()
        .unwrap();
    assert_err_exit(&refused, 3, None);
    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "# custom user completion\n"
    );

    // --install --force replaces the foreign file with exit 0.
    let forced = cmd_isolated(&xdg)
        .args(["completion", "fish", "--install", "--force"])
        .output()
        .unwrap();
    assert_eq!(
        forced.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&forced.stderr)
    );
    assert!(forced.stdout.is_empty());
    let forced_stderr = String::from_utf8_lossy(&forced.stderr);
    assert!(
        forced_stderr.contains("replaced"),
        "expected replaced status on stderr, got: {forced_stderr:?}"
    );
    assert_eq!(fs::read_to_string(&target).unwrap(), expected_script);
}

#[test]
fn completion_usage_errors_exit_2_with_prefixed_stderr() {
    for args in [
        &["completion", "unknown-shell"][..],
        &["completion", "fish", "--force"][..],
        &["--sort-keys", "completion", "zsh"][..],
        &["-i", "completion", "zsh"][..],
        &["--in-place", "completion", "zsh"][..],
        &["--check", "completion", "zsh"][..],
        &["--diff", "completion", "zsh"][..],
        &["--config", "toml-fmt.toml", "completion", "zsh"][..],
        &["completion", "zsh", "--sort-keys"][..],
        &["completion", "zsh", "--check"][..],
        &["completion", "zsh", "--diff"][..],
        &["completion", "zsh", "--in-place"][..],
        &["completion", "zsh", "--config", "toml-fmt.toml"][..],
    ] {
        let out = Command::new(BIN).args(args).output().unwrap();
        assert_err_exit(&out, 2, None);
    }
}

#[test]
fn literal_file_named_completion_can_still_be_formatted() {
    let dir = temp_dir("literal-completion");
    let content = "name = \"literal\"\n";
    dir.write("completion", content);

    for args in [&["./completion"][..], &["--", "completion"][..]] {
        let out = Command::new(BIN)
            .current_dir(dir.path())
            .args(args)
            .output()
            .unwrap();
        assert_ok_stdout(&out, content);
        assert!(out.stderr.is_empty());
    }
}

#[test]
fn duplicate_scalar_and_invalid_bool_flags_exit_2() {
    for args in [
        &["--indent-size", "2", "--indent-size", "4"][..],
        &["--toml-version", "v1.0.0", "--toml-version", "v1.1.0"][..],
        &["--sort-keys=maybe"][..],
    ] {
        let out = Command::new(BIN).args(args).output().unwrap();
        assert_err_exit(&out, 2, None);
    }
}

#[test]
fn expand_tables_preserves_quoted_commas() {
    let out = common::run_with_stdin(
        &[
            "--expand-table-depth",
            "0",
            "--collapse-table-depth",
            "0",
            "--expand-tables",
            "\"a,b\"",
        ],
        "\"a,b\".c = 1\n",
    );
    assert_ok_stdout(&out, "[\"a,b\"]\nc = 1\n");
    assert!(out.stderr.is_empty());
}
