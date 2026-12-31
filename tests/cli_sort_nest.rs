mod common;

use std::fs;

use common::{TempDir, assert_err_exit, assert_ok_stdout, cmd_isolated, run_stdin_isolated};

fn format_with_config(name: &str, config: &str, input: &str) -> std::process::Output {
    let dir = TempDir::new("toml-fmt-sort-nest", name);
    let xdg = TempDir::new("toml-fmt-sort-nest", &format!("{name}-xdg"));
    dir.write("toml-fmt.toml", config);
    run_stdin_isolated(xdg.path(), dir.path(), &[], input)
}

#[test]
fn nested_sort_keys_format_like_flat_keys() {
    let input = "b = 2\na = 1\n";
    let nested = format_with_config(
        "nested",
        "[sort]\nkeys = true\ntables = true\narrays = true\ninline_tables = true\nmethod = \"version_sort\"\n",
        input,
    );
    assert_ok_stdout(&nested, "a = 1\nb = 2\n");
    assert!(
        nested.stderr.is_empty(),
        "nested keys must not warn: {}",
        String::from_utf8_lossy(&nested.stderr)
    );

    let flat = format_with_config("flat", "sort_keys = true\n", input);
    assert_ok_stdout(&flat, "a = 1\nb = 2\n");
}

#[test]
fn default_sort_and_override_sort_accept_nested_keys() {
    let dir = TempDir::new("toml-fmt-sort-nest", "default-override");
    let xdg = TempDir::new("toml-fmt-sort-nest", "default-override-xdg");
    dir.write(
        "toml-fmt.toml",
        "[default.sort]\nkeys = true\n\n[override.\"plain.toml\".sort]\nkeys = false\n",
    );
    let sorted = dir.write("sorted.toml", "b = 2\na = 1\n");
    let plain = dir.write("plain.toml", "b = 2\na = 1\n");

    let sorted_out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&sorted)
        .output()
        .unwrap();
    assert_ok_stdout(&sorted_out, "a = 1\nb = 2\n");

    let plain_out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&plain)
        .output()
        .unwrap();
    assert_ok_stdout(&plain_out, "b = 2\na = 1\n");
}

#[test]
fn bare_sort_is_shorthand_and_mixing_default_still_fails() {
    let ok = format_with_config("bare-sort", "[sort]\nkeys = true\n", "b = 1\na = 2\n");
    assert_ok_stdout(&ok, "a = 2\nb = 1\n");

    let dir = TempDir::new("toml-fmt-sort-nest", "mix-default");
    let xdg = TempDir::new("toml-fmt-sort-nest", "mix-default-xdg");
    let cfg = dir.write(
        "toml-fmt.toml",
        "[default]\nindent_size = 2\n[sort]\nkeys = true\n",
    );
    let file = dir.write("sample.toml", "a = 1\n");
    let out = cmd_isolated(xdg.path())
        .arg("--config")
        .arg(&cfg)
        .arg(&file)
        .output()
        .unwrap();
    assert_err_exit(&out, 3, Some("[default]"));
}

#[test]
fn per_rule_method_overrides_table_method() {
    let dir = TempDir::new("toml-fmt-sort-nest", "rule-method");
    let xdg = TempDir::new("toml-fmt-sort-nest", "rule-method-xdg");
    dir.write(
        "toml-fmt.toml",
        "[sort]\nmethod = \"lexicographic\"\n\n[[sort.array_of_tables]]\npath = \"$.items\"\nby = \"name\"\nmethod = \"version_sort\"\n",
    );
    let input = "\
[[items]]
name = \"v10\"

[[items]]
name = \"v2\"
";
    let out = run_stdin_isolated(xdg.path(), dir.path(), &[], input);
    assert_ok_stdout(
        &out,
        "\
[[items]]
name = \"v2\"

[[items]]
name = \"v10\"
",
    );
}

#[test]
fn cli_sort_flags_still_override_nested_config() {
    let dir = TempDir::new("toml-fmt-sort-nest", "cli-override");
    let xdg = TempDir::new("toml-fmt-sort-nest", "cli-override-xdg");
    dir.write("toml-fmt.toml", "[sort]\nkeys = false\n");
    let out = run_stdin_isolated(xdg.path(), dir.path(), &["--sort-keys"], "b = 2\na = 1\n");
    assert_ok_stdout(&out, "a = 1\nb = 2\n");
}

#[test]
fn flat_sort_keys_and_old_directive_names_warn_on_stderr() {
    let flat = format_with_config("warn-flat", "sort_keys = true\n", "b = 1\na = 2\n");
    assert_eq!(flat.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&flat.stderr);
    assert!(
        stderr.contains("sort_keys") && stderr.contains("sort.keys"),
        "expected deprecation warning, got: {stderr:?}"
    );

    let dir = TempDir::new("toml-fmt-sort-nest", "warn-directive");
    let xdg = TempDir::new("toml-fmt-sort-nest", "warn-directive-xdg");
    let out = run_stdin_isolated(
        xdg.path(),
        dir.path(),
        &["--sort-keys"],
        "# toml-fmt: disable-file = [\"sort_keys\"]\n\nb = 1\na = 2\n",
    );
    assert_ok_stdout(
        &out,
        "# toml-fmt: disable-file = [\"sort_keys\"]\n\nb = 1\na = 2\n",
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("sort_keys") && stderr.contains("sort.keys"),
        "expected directive deprecation warning, got: {stderr:?}"
    );

    let method = run_stdin_isolated(
        xdg.path(),
        dir.path(),
        &["--sort-keys"],
        "# toml-fmt: sort_method = \"lexicographic\"\n\nb = 1\na = 2\n",
    );
    assert_eq!(method.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&method.stderr);
    assert!(
        stderr.contains("sort_method") && stderr.contains("sort.method"),
        "expected sort_method deprecation warning, got: {stderr:?}"
    );
}

#[test]
fn mixing_flat_and_nested_sort_key_in_same_table_exits_3() {
    for config in [
        "sort_keys = true\n[sort]\nkeys = false\n",
        "[default]\nsort_keys = true\n[default.sort]\nkeys = false\n",
        "[override.\"a.toml\"]\nsort_method = \"lexicographic\"\n[override.\"a.toml\".sort]\nmethod = \"version_sort\"\n",
    ] {
        let dir = TempDir::new("toml-fmt-sort-nest", "mix-keys");
        let xdg = TempDir::new("toml-fmt-sort-nest", "mix-keys-xdg");
        let cfg = dir.write("toml-fmt.toml", config);
        let file = dir.write("a.toml", "a = 1\n");
        let out = cmd_isolated(xdg.path())
            .arg("--config")
            .arg(&cfg)
            .arg(&file)
            .output()
            .unwrap();
        assert_err_exit(&out, 3, None);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("sort"),
            "conflict should mention sort keys for {config:?}, got: {stderr:?}"
        );
    }
}

#[test]
fn mixing_old_and_new_directive_or_mask_names_exits_3() {
    let dir = TempDir::new("toml-fmt-sort-nest", "mix-directive");
    let xdg = TempDir::new("toml-fmt-sort-nest", "mix-directive-xdg");

    let mask = run_stdin_isolated(
        xdg.path(),
        dir.path(),
        &[],
        "# toml-fmt: disable-file = [\"sort_keys\"]\n# toml-fmt: disable-file = [\"sort.keys\"]\n\na = 1\n",
    );
    assert_err_exit(&mask, 3, Some("sort.keys"));

    let method = run_stdin_isolated(
        xdg.path(),
        dir.path(),
        &[],
        "# toml-fmt: sort_method = \"lexicographic\"\n\n# toml-fmt: sort.method = \"version_sort\"\n\na = 1\n",
    );
    assert_err_exit(&method, 3, Some("sort.method"));
}

#[test]
fn nested_directive_and_mask_names_work_without_warning() {
    let dir = TempDir::new("toml-fmt-sort-nest", "new-names");
    let xdg = TempDir::new("toml-fmt-sort-nest", "new-names-xdg");
    let input = "# toml-fmt: disable-file = [\"sort.keys\"]\n\nb = 1\na = 2\n";
    let out = run_stdin_isolated(xdg.path(), dir.path(), &["--sort-keys"], input);
    assert_ok_stdout(&out, input);
    assert!(
        out.stderr.is_empty(),
        "new mask names must not warn: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let method = run_stdin_isolated(
        xdg.path(),
        dir.path(),
        &["--sort-keys"],
        "# toml-fmt: sort.method = \"lexicographic\"\n\nb = 1\na = 2\n",
    );
    assert_ok_stdout(
        &method,
        "# toml-fmt: sort.method = \"lexicographic\"\n\na = 2\nb = 1\n",
    );
    assert!(method.stderr.is_empty());
}

#[test]
fn migrate_dry_run_write_and_conflict() {
    let dir = TempDir::new("toml-fmt-sort-nest", "migrate");
    let xdg = TempDir::new("toml-fmt-sort-nest", "migrate-xdg");
    let cfg = dir.write(
        ".config/toml-fmt.toml",
        "sort_keys = true\nsort_method = \"version_sort\"\n\n[[sort.array_of_tables]]\npath = \"$.deps\"\n",
    );
    let input = dir.write(
        "sample.toml",
        "# toml-fmt: sort_method = \"lexicographic\"\n\na = 1\n",
    );

    let dry = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["migrate"])
        .output()
        .unwrap();
    assert_eq!(
        dry.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&dry.stderr)
    );
    let dry_text = format!(
        "{}{}",
        String::from_utf8_lossy(&dry.stdout),
        String::from_utf8_lossy(&dry.stderr)
    );
    assert!(
        dry_text.contains("sort_keys"),
        "dry-run should name changes: {dry_text}"
    );
    assert_eq!(
        fs::read_to_string(&cfg).unwrap(),
        "sort_keys = true\nsort_method = \"version_sort\"\n\n[[sort.array_of_tables]]\npath = \"$.deps\"\n"
    );
    assert!(fs::read_to_string(&input).unwrap().contains("sort_method"));

    let written = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["migrate", "--write"])
        .output()
        .unwrap();
    assert_eq!(
        written.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&written.stderr)
    );
    let migrated = fs::read_to_string(&cfg).unwrap();
    assert!(migrated.contains("[sort]"), "{migrated}");
    assert!(migrated.contains("keys = true"), "{migrated}");
    assert!(migrated.contains("method = \"version_sort\""), "{migrated}");
    assert!(!migrated.contains("sort_keys"), "{migrated}");
    assert!(migrated.contains("array_of_tables") || migrated.contains("path = \"$.deps\""));
    assert!(
        fs::read_to_string(&input)
            .unwrap()
            .contains("# toml-fmt: sort_method"),
        "migrate must not rewrite formatted inputs"
    );

    let conflict_dir = TempDir::new("toml-fmt-sort-nest", "migrate-conflict");
    let conflict_xdg = TempDir::new("toml-fmt-sort-nest", "migrate-conflict-xdg");
    let conflict_cfg = conflict_dir.write(
        "toml-fmt.toml",
        "sort_keys = true\n\n[sort]\nkeys = false\n",
    );
    let conflict = cmd_isolated(conflict_xdg.path())
        .current_dir(conflict_dir.path())
        .args(["migrate", "--write"])
        .output()
        .unwrap();
    assert_err_exit(&conflict, 3, Some("sort_keys"));
    assert_eq!(
        fs::read_to_string(&conflict_cfg).unwrap(),
        "sort_keys = true\n\n[sort]\nkeys = false\n"
    );
}
