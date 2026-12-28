mod common;

use std::fs;
use std::process::Command;

use common::run_with_stdin;
use common::{BIN, TempDir as SharedTempDir, assert_err_exit, assert_ok_stdout, cmd_isolated};

fn temp_dir(name: &str) -> SharedTempDir {
    SharedTempDir::new("toml-fmt-init-test", name)
}

fn make_xdg(home: &SharedTempDir) -> std::path::PathBuf {
    let xdg = home.path().join("xdg");
    fs::create_dir_all(&xdg).unwrap();
    xdg
}

#[test]
fn init_creates_default_config_and_refuses_to_overwrite_without_force() {
    let home = temp_dir("default");
    let xdg = make_xdg(&home);
    let target = home.path().join(".config/toml-fmt.toml");

    let first = cmd_isolated(&xdg)
        .current_dir(home.path())
        .args(["init"])
        .output()
        .unwrap();
    assert_eq!(
        first.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(first.stdout.is_empty());
    assert!(first.stderr.is_empty());

    let created = fs::read_to_string(&target).unwrap();
    assert!(created.lines().all(|line| {
        let trimmed = line.trim();
        trimmed.is_empty() || trimmed.starts_with('#')
    }));
    assert!(created.contains("# [quote]"));
    assert!(created.contains("# [[sort.array_of_tables]]"));

    fs::write(&target, "# existing custom\n").unwrap();
    let refused = cmd_isolated(&xdg)
        .current_dir(home.path())
        .args(["init"])
        .output()
        .unwrap();
    assert_err_exit(&refused, 3, Some("already exists"));
    assert_eq!(fs::read_to_string(&target).unwrap(), "# existing custom\n");

    let forced = cmd_isolated(&xdg)
        .current_dir(home.path())
        .args(["init", "--force"])
        .output()
        .unwrap();
    assert_eq!(
        forced.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&forced.stderr)
    );
    assert!(forced.stdout.is_empty());
    assert!(forced.stderr.is_empty());
    assert_eq!(fs::read_to_string(&target).unwrap(), created);
}

#[test]
fn init_supports_custom_output_creates_parent_dirs_and_stdout() {
    let home = temp_dir("output");
    let xdg = make_xdg(&home);
    let custom_rel = "custom/nested/config.toml";
    let custom = home.path().join(custom_rel);

    let out = cmd_isolated(&xdg)
        .current_dir(home.path())
        .args(["init", "-o", custom_rel])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stdout.is_empty());
    assert!(out.stderr.is_empty());
    let content = fs::read_to_string(&custom).unwrap();
    assert!(content.contains("# toml_version = \"v1.1.0\""));
    assert!(!home.path().join(".config/toml-fmt.toml").exists());

    let stdout_out = cmd_isolated(&xdg)
        .current_dir(home.path())
        .args(["init", "--output", "-"])
        .output()
        .unwrap();
    assert_ok_stdout(&stdout_out, &content);
    assert!(stdout_out.stderr.is_empty());
    assert!(!home.path().join(".config").exists());

    fs::write(&custom, "sentinel = true\n").unwrap();
    let refused = cmd_isolated(&xdg)
        .current_dir(home.path())
        .args(["init", "-o", custom_rel])
        .output()
        .unwrap();
    assert_err_exit(&refused, 3, Some("already exists"));
    assert_eq!(fs::read_to_string(&custom).unwrap(), "sentinel = true\n");

    let forced = cmd_isolated(&xdg)
        .current_dir(home.path())
        .args(["init", "--output", custom_rel, "--force"])
        .output()
        .unwrap();
    assert_eq!(
        forced.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&forced.stderr)
    );
    assert!(forced.stdout.is_empty());
    assert!(forced.stderr.is_empty());
    assert_eq!(fs::read_to_string(&custom).unwrap(), content);
}

#[test]
fn init_warns_when_root_config_would_be_shadowed() {
    let home = temp_dir("shadow");
    let xdg = make_xdg(&home);
    let root_config = home.path().join("toml-fmt.toml");
    fs::write(&root_config, "sort_keys = false\n").unwrap();

    let out = cmd_isolated(&xdg)
        .current_dir(home.path())
        .args(["init"])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stdout.is_empty());
    assert!(home.path().join(".config/toml-fmt.toml").is_file());
    assert_eq!(
        fs::read_to_string(&root_config).unwrap(),
        "sort_keys = false\n"
    );

    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.starts_with("toml-fmt:"));
    assert!(stderr.contains(".config/toml-fmt.toml"));
    assert!(stderr.contains("toml-fmt.toml"));
    assert!(stderr.contains("takes precedence"));
    assert_eq!(
        stderr.lines().count(),
        1,
        "expected one warning line, got: {stderr:?}"
    );
}

#[test]
fn init_rejects_formatting_mode_config_and_unknown_flags() {
    let home = temp_dir("reject");
    let xdg = make_xdg(&home);

    for args in [
        &["--sort-keys", "init"][..],
        &["--check", "init"][..],
        &["--diff", "init"][..],
        &["--in-place", "init"][..],
        &["-i", "init"][..],
        &["--config", "custom.toml", "init"][..],
        &["init", "--sort-keys"][..],
        &["init", "--check"][..],
        &["init", "--diff"][..],
        &["init", "--in-place"][..],
        &["init", "--config", "custom.toml"][..],
        &["init", "--unknown"][..],
        &["init", "extra"][..],
    ] {
        let out = cmd_isolated(&xdg)
            .current_dir(home.path())
            .args(args)
            .output()
            .unwrap();
        assert_err_exit(&out, 2, None);
    }
    assert!(!home.path().join(".config/toml-fmt.toml").exists());
}

#[test]
fn literal_file_named_init_can_still_be_formatted() {
    let dir = temp_dir("literal-init");
    let content = "name = \"literal\"\n";
    dir.write("init", content);

    for args in [&["./init"][..], &["--", "init"][..]] {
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
fn piped_empty_stdin_and_explicit_dash_still_format() {
    let empty = run_with_stdin(&[], "");
    assert_eq!(empty.status.code(), Some(0));
    assert!(empty.stdout.is_empty());
    assert!(empty.stderr.is_empty());

    let out = run_with_stdin(&["-"], "b = 2\na = 1\n");
    assert_ok_stdout(&out, "b = 2\na = 1\n");
    assert!(out.stderr.is_empty());
}
