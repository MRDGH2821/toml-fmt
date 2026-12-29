mod common;

use std::fs;

use common::{
    TempDir as SharedTempDir, assert_clean_ok, assert_err_exit, assert_ok_stdout, cmd_isolated,
    run_stdin_isolated,
};

struct TempDir(SharedTempDir);

impl TempDir {
    fn new(name: &str) -> Self {
        Self(SharedTempDir::new("toml-fmt-cli-config-test", name))
    }

    fn write(&self, rel: &str, content: &str) -> std::path::PathBuf {
        self.0.write(rel, content)
    }

    fn path(&self) -> &std::path::Path {
        self.0.path()
    }
}

#[test]
fn rejects_unknown_config_key_with_exit_3() {
    let dir = TempDir::new("unknown-key");
    let xdg = TempDir::new("unknown-key-xdg");
    let cfg = dir.write("toml-fmt.toml", "no_such_option = true\n");
    let file = dir.write("sample.toml", "a = 1\n");

    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg("--config")
        .arg(&cfg)
        .arg(&file)
        .output()
        .unwrap();

    assert_err_exit(&out, 3, Some("no_such_option"));
}

#[test]
fn rejects_invalid_config_value_with_exit_3() {
    let dir = TempDir::new("invalid-val");
    let xdg = TempDir::new("invalid-val-xdg");
    let file = dir.write("sample.toml", "a = 1\n");

    let cases = [
        ("toml_version = \"v2.0.0\"\n", "toml_version"),
        ("indent_style = \"spaces\"\n", "indent_style"),
        ("indent_width = 2\n", "indent_width"),
        ("line_width = 80\n", "line_width"),
        ("indent_size = 0\n", "indent_size"),
        ("indent_size = \"space\"\n", "indent_size"),
        ("tab_width = 0\n", "tab_width"),
        ("max_line_length = 0\n", "max_line_length"),
        ("max_line_length = \"none\"\n", "max_line_length"),
        (
            "trim_trailing_whitespace = \"yes\"\n",
            "trim_trailing_whitespace",
        ),
        ("respect_editorconfig = \"yes\"\n", "respect_editorconfig"),
        ("end_of_line = \"cr\"\n", "end_of_line"),
        ("table_blank_lines = -1\n", "table_blank_lines"),
        ("allowed_blank_lines = \"two\"\n", "allowed_blank_lines"),
        ("align_entries = \"yes\"\n", "align_entries"),
        ("sort_keys = \"yes\"\n", "sort_keys"),
        ("sort_tables = 1\n", "sort_tables"),
        ("sort_arrays = \"true\"\n", "sort_arrays"),
        ("sort_inline_tables = 0\n", "sort_inline_tables"),
        ("sort_method = \"natural\"\n", "sort_method"),
    ];

    for (content, key) in cases {
        let cfg = dir.write("bad.toml", content);
        let out = cmd_isolated(xdg.path())
            .arg("--config")
            .arg(&cfg)
            .arg(&file)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(3), "config: {content:?}");
        assert!(out.stdout.is_empty(), "config: {content:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.starts_with("toml-fmt:") && stderr.contains(key),
            "expected actionable error mentioning {key} for {content:?}, got: {stderr:?}"
        );
    }
}

#[test]
fn rejects_missing_explicit_config_with_exit_3() {
    let dir = TempDir::new("missing-cfg");
    let xdg = TempDir::new("missing-cfg-xdg");
    let missing = dir.path().join("nope.toml");
    let file = dir.write("sample.toml", "a = 1\n");

    let out = cmd_isolated(xdg.path())
        .arg("--config")
        .arg(&missing)
        .arg(&file)
        .output()
        .unwrap();

    assert_err_exit(&out, 3, None);
}

#[test]
fn precedence_defaults_xdg_editorconfig_project_cli() {
    let root = TempDir::new("precedence");
    let xdg = TempDir::new("precedence-xdg");

    // Layer 2: XDG user config sets indent_size=6, table_blank_lines=2, end_of_line="crlf", insert_final_newline=false
    fs::create_dir_all(xdg.path().join("toml-fmt")).unwrap();
    fs::write(
        xdg.path().join("toml-fmt/config.toml"),
        "\
indent_size = 6
table_blank_lines = 2
end_of_line = \"crlf\"
insert_final_newline = false
",
    )
    .unwrap();

    // Layer 3: .editorconfig overrides indent_size=4, end_of_line=lf, insert_final_newline=true
    root.write(
        ".editorconfig",
        "\
root = true

[*.toml]
indent_size = 4
end_of_line = lf
insert_final_newline = true
",
    );

    // Layer 4: project config (.config/toml-fmt.toml) overrides indent_size=3
    root.write(
        "proj/.config/toml-fmt.toml",
        "\
indent_size = 3
",
    );

    let file = root.write("proj/sub/data.toml", "arr = [\n1,\n2,\n]\n[sec]\nx = 1\n");

    // Without CLI flags:
    // - indent_size = 3 (project config beats .editorconfig=4 beats XDG=6)
    // - table_blank_lines = 2 (XDG)
    // - end_of_line = lf (.editorconfig beats XDG=crlf)
    // - insert_final_newline = true (.editorconfig beats XDG=false)
    let out = cmd_isolated(xdg.path())
        .current_dir(root.path())
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "arr = [\n   1,\n   2,\n]\n\n\n[sec]\nx = 1\n"
    );

    // Layer 5: CLI flags override project config and all lower layers
    let out_cli = cmd_isolated(xdg.path())
        .current_dir(root.path())
        .args([
            "--indent-size",
            "2",
            "--table-blank-lines",
            "0",
            "--insert-final-newline=false",
        ])
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(out_cli.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out_cli.stdout),
        "arr = [\n  1,\n  2,\n]\n[sec]\nx = 1"
    );
}

#[test]
fn discovers_root_toml_fmt_config_and_prefers_dot_config() {
    let dir = TempDir::new("config-dir");
    let xdg = TempDir::new("config-dir-xdg");
    let input = "arr = [\n1,\n]\n";

    // Only toml-fmt.toml in root
    dir.write("toml-fmt.toml", "indent_size = 4\n");
    let file_a = dir.write("a.toml", input);

    let out_a = cmd_isolated(xdg.path()).arg(&file_a).output().unwrap();
    assert_eq!(out_a.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out_a.stdout),
        "arr = [\n    1,\n]\n"
    );

    // Child directory has both .config/toml-fmt.toml and toml-fmt.toml -> .config wins
    dir.write("sub/toml-fmt.toml", "indent_size = 6\n");
    dir.write("sub/.config/toml-fmt.toml", "indent_size = 3\n");
    let file_b = dir.write("sub/b.toml", input);

    let out_b = cmd_isolated(xdg.path()).arg(&file_b).output().unwrap();
    assert_eq!(out_b.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out_b.stdout),
        "arr = [\n   1,\n]\n"
    );
}

#[test]
fn editorconfig_root_stops_search_and_cr_is_ignored() {
    let dir = TempDir::new("ec-root-cr");
    let xdg = TempDir::new("ec-root-cr-xdg");

    // Outer .editorconfig sets indent_size = 8
    dir.write(
        ".editorconfig",
        "\
root = true

[*.toml]
indent_size = 8
",
    );

    // Inner .editorconfig stops search and sets end_of_line = cr (ignored)
    dir.write(
        "inner/.editorconfig",
        "\
root = true

[*.toml]
end_of_line = cr
",
    );

    let file = dir.write("inner/test.toml", "arr = [\n1,\n]\n");

    let out = cmd_isolated(xdg.path()).arg(&file).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    // indent_size falls back to default 2 (blocked by inner root=true), end_of_line ignores cr -> LF
    assert_eq!(String::from_utf8_lossy(&out.stdout), "arr = [\n  1,\n]\n");
}

#[test]
fn editorconfig_tab_width_and_unset_and_trim_trailing_whitespace() {
    let dir = TempDir::new("ec-props");
    let xdg = TempDir::new("ec-props-xdg");

    dir.write(
        ".editorconfig",
        "\
root = true

[*]
indent_style = space
indent_size = 4
trim_trailing_whitespace = false
max_line_length = 20

[*.toml]
indent_size = tab
tab_width = 3
indent_style = tab
",
    );

    // Trailing spaces on comment line preserved because trim_trailing_whitespace = false
    // Long array wraps because max_line_length = 20; indent uses tab
    let input = "# note   \narr = [\"alpha\", \"beta\", \"gamma\"]\n";
    let file = dir.write("cfg.toml", input);

    let out = cmd_isolated(xdg.path()).arg(&file).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "# note   \narr = [\n\t\"alpha\",\n\t\"beta\",\n\t\"gamma\",\n]\n"
    );

    // Explicit trim_trailing_whitespace = true overrides default false
    dir.write(
        "trim/.editorconfig",
        "[*.toml]\ntrim_trailing_whitespace = true\n",
    );
    let trim_file = dir.write("trim/cfg.toml", "# note   \na = 1   \n");
    let trim_out = cmd_isolated(xdg.path()).arg(&trim_file).output().unwrap();
    assert_eq!(trim_out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&trim_out.stdout), "# note\na = 1\n");

    // Subdirectory clears max_line_length via unset
    dir.write(
        "wide/.editorconfig",
        "\
[*.toml]
max_line_length = unset
",
    );
    let wide = dir.write("wide/cfg.toml", input);
    let out_wide = cmd_isolated(xdg.path()).arg(&wide).output().unwrap();
    assert_eq!(out_wide.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out_wide.stdout),
        "# note   \narr = [\"alpha\", \"beta\", \"gamma\"]\n"
    );
}

#[test]
fn explicit_config_overrides_xdg_and_project_config() {
    let dir = TempDir::new("explicit-cfg");
    let xdg = TempDir::new("explicit-cfg-xdg");

    fs::create_dir_all(xdg.path().join("toml-fmt")).unwrap();
    fs::write(
        xdg.path().join("toml-fmt/config.toml"),
        "table_blank_lines = 3\n",
    )
    .unwrap();
    dir.write("toml-fmt.toml", "indent_size = 6\n");
    let custom = dir.write("custom.toml", "indent_size = 4\n");
    let file = dir.write("data.toml", "arr = [\n1,\n]\n[s]\na = 1\n");

    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg("--config")
        .arg(&custom)
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    // table_blank_lines uses default 1 (not XDG's 3), indent_size uses custom 4 (not project's 6)
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "arr = [\n    1,\n]\n\n[s]\na = 1\n"
    );
}

#[test]
fn cli_toml_version_from_config_is_not_masked_by_default() {
    let dir = TempDir::new("version-cfg");
    let xdg = TempDir::new("version-cfg-xdg");
    dir.write("toml-fmt.toml", "toml_version = \"v1.0.0\"\n");

    let out = run_stdin_isolated(xdg.path(), dir.path(), &[], "inline = { a = 1, }\n");
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.starts_with("toml-fmt:") && stderr.contains("v1.0.0"),
        "expected v1.0.0 error, got: {stderr:?}"
    );
}

#[test]
fn cli_sorting_flags_override_config_file() {
    let dir = TempDir::new("sorting-cli");
    let xdg = TempDir::new("sorting-cli-xdg");
    dir.write(
        "toml-fmt.toml",
        "sort_keys = false\nsort_tables = false\nsort_arrays = false\nsort_inline_tables = false\nsort_method = \"lexicographic\"\n",
    );

    let input = "\
u256 = [\"v1\", \"v00\", \"v0\"]
u8 = { x10 = 1, x2 = 2 }

[t10]
b = 1
a = 2

[t2]
z = 1
";
    let out = run_stdin_isolated(
        xdg.path(),
        dir.path(),
        &[
            "--sort-keys",
            "--sort-tables",
            "--sort-arrays",
            "--sort-inline-tables",
            "--sort-method",
            "version_sort",
        ],
        input,
    );
    assert_ok_stdout(
        &out,
        "\
u8 = { x2 = 2, x10 = 1 }
u256 = [\"v00\", \"v0\", \"v1\"]

[t2]
z = 1

[t10]
a = 2
b = 1
",
    );
}

#[test]
fn rejects_obsolete_cli_flags_and_invalid_new_flag_values_with_exit_2() {
    let dir = TempDir::new("obsolete-cli");
    let xdg = TempDir::new("obsolete-cli-xdg");
    let file = dir.write("a.toml", "a = 1\n");

    for args in [
        &["--indent-width", "2"][..],
        &["--line-width", "80"][..],
        &["--table-depth", "1"][..],
        &["--skip-collapse-on-line-width"][..],
        &["--expand-table-depth", "2", "--collapse-table-depth", "1"][..],
        &["--indent-size", "0"][..],
        &["--indent-size", "space"][..],
        &["--tab-width", "0"][..],
        &["--max-line-length", "0"][..],
        &["--max-line-length", "none"][..],
    ] {
        let out = cmd_isolated(xdg.path())
            .args(args)
            .arg(&file)
            .output()
            .unwrap();
        assert_err_exit(&out, 2, None);
    }
}

#[test]
fn trim_trailing_whitespace_from_config_and_cli_preserves_multiline_strings() {
    let dir = TempDir::new("trim-ws");
    let xdg = TempDir::new("trim-ws-xdg");
    let input = "# note   \na = 1   \ns = \"\"\"\nkeep   \n\"\"\"\n";
    let file = dir.write("a.toml", input);

    dir.write("toml-fmt.toml", "trim_trailing_whitespace = true\n");
    let out_cfg = cmd_isolated(xdg.path()).arg(&file).output().unwrap();
    assert_ok_stdout(&out_cfg, "# note\na = 1\ns = \"\"\"\nkeep   \n\"\"\"\n");

    // CLI =false overrides config true
    let out_off = cmd_isolated(xdg.path())
        .arg("--trim-trailing-whitespace=false")
        .arg(&file)
        .output()
        .unwrap();
    assert_ok_stdout(&out_off, input);

    // CLI bare flag enables trimming when config is absent
    let plain = dir.write("sub/b.toml", input);
    dir.write("sub/toml-fmt.toml", "trim_trailing_whitespace = false\n");
    let out_on = cmd_isolated(xdg.path())
        .arg("--trim-trailing-whitespace")
        .arg(&plain)
        .output()
        .unwrap();
    assert_ok_stdout(&out_on, "# note\na = 1\ns = \"\"\"\nkeep   \n\"\"\"\n");
}

#[test]
fn respect_editorconfig_precedence_matrix() {
    let root = TempDir::new("respect-ec");
    let xdg = TempDir::new("respect-ec-xdg");
    fs::create_dir_all(xdg.path().join("toml-fmt")).unwrap();

    // .editorconfig sets indent_size = 6 and trim_trailing_whitespace = true (unset in configs)
    root.write(
        ".editorconfig",
        "\
root = true

[*.toml]
indent_size = 6
trim_trailing_whitespace = true
",
    );
    let input = "arr = [\n1,\n]   \n";

    // 1. Default (true): .editorconfig applies.
    let f1 = root.write("case1/a.toml", input);
    let out1 = cmd_isolated(xdg.path()).arg(&f1).output().unwrap();
    assert_ok_stdout(&out1, "arr = [\n      1,\n]\n");

    // 2. XDG false + project omitted -> stays false (discards .editorconfig).
    fs::write(
        xdg.path().join("toml-fmt/config.toml"),
        "respect_editorconfig = false\n",
    )
    .unwrap();
    let out2 = cmd_isolated(xdg.path()).arg(&f1).output().unwrap();
    assert_ok_stdout(&out2, "arr = [\n  1,\n]   \n");

    // 3. XDG false + project true -> re-enables .editorconfig.
    root.write("case3/toml-fmt.toml", "respect_editorconfig = true\n");
    let f3 = root.write("case3/a.toml", input);
    let out3 = cmd_isolated(xdg.path()).arg(&f3).output().unwrap();
    assert_ok_stdout(&out3, "arr = [\n      1,\n]\n");

    // 4. Project false blocks even unset .editorconfig keys (trim_trailing_whitespace).
    fs::remove_file(xdg.path().join("toml-fmt/config.toml")).unwrap();
    root.write("case4/toml-fmt.toml", "respect_editorconfig = false\n");
    let f4 = root.write("case4/a.toml", input);
    let out4 = cmd_isolated(xdg.path()).arg(&f4).output().unwrap();
    assert_ok_stdout(&out4, "arr = [\n  1,\n]   \n");

    // 5. CLI --respect-editorconfig=true overrides project false.
    let out5 = cmd_isolated(xdg.path())
        .arg("--respect-editorconfig=true")
        .arg(&f4)
        .output()
        .unwrap();
    assert_ok_stdout(&out5, "arr = [\n      1,\n]\n");

    // 6. CLI --respect-editorconfig=false overrides default true.
    let out6 = cmd_isolated(xdg.path())
        .arg("--respect-editorconfig=false")
        .arg(&f1)
        .output()
        .unwrap();
    assert_ok_stdout(&out6, "arr = [\n  1,\n]   \n");

    // 7. Explicit --config skips XDG and project, uses custom.toml respect_editorconfig.
    fs::write(
        xdg.path().join("toml-fmt/config.toml"),
        "respect_editorconfig = false\n",
    )
    .unwrap();
    let custom_on = root.write("custom_on.toml", "respect_editorconfig = true\n");
    let custom_off = root.write("custom_off.toml", "respect_editorconfig = false\n");
    let out7_on = cmd_isolated(xdg.path())
        .arg("--config")
        .arg(&custom_on)
        .arg(&f4)
        .output()
        .unwrap();
    assert_ok_stdout(&out7_on, "arr = [\n      1,\n]\n");

    let out7_off = cmd_isolated(xdg.path())
        .arg("--config")
        .arg(&custom_off)
        .arg(&f1)
        .output()
        .unwrap();
    assert_ok_stdout(&out7_off, "arr = [\n  1,\n]   \n");

    // CLI overrides explicit --config.
    let out7_cli = cmd_isolated(xdg.path())
        .arg("--config")
        .arg(&custom_off)
        .arg("--respect-editorconfig=true")
        .arg(&f1)
        .output()
        .unwrap();
    assert_ok_stdout(&out7_cli, "arr = [\n      1,\n]\n");
}

#[test]
fn cli_indent_size_tab_and_max_line_length_off() {
    let dir = TempDir::new("tab-off");
    let xdg = TempDir::new("tab-off-xdg");
    let file = dir.write(
        "a.toml",
        "arr = [\"alpha\", \"beta\", \"gamma\", \"delta\", \"epsilon\", \"zeta\", \"eta\", \"theta\", \"iota\"]\n",
    );

    // --max-line-length=off keeps long array on one line.
    let out_off = cmd_isolated(xdg.path())
        .args(["--max-line-length", "off"])
        .arg(&file)
        .output()
        .unwrap();
    assert_ok_stdout(
        &out_off,
        "arr = [\"alpha\", \"beta\", \"gamma\", \"delta\", \"epsilon\", \"zeta\", \"eta\", \"theta\", \"iota\"]\n",
    );

    // --indent-size=tab with --tab-width=4 uses 4 spaces when indent_style=space.
    let arr_file = dir.write("b.toml", "arr = [\n1,\n]\n");
    let out_tab_w = cmd_isolated(xdg.path())
        .args(["--indent-size", "tab", "--tab-width", "4"])
        .arg(&arr_file)
        .output()
        .unwrap();
    assert_ok_stdout(&out_tab_w, "arr = [\n    1,\n]\n");

    // --indent-size=tab without --tab-width falls back to 2.
    let out_tab_default = cmd_isolated(xdg.path())
        .args(["--indent-size", "tab"])
        .arg(&arr_file)
        .output()
        .unwrap();
    assert_ok_stdout(&out_tab_default, "arr = [\n  1,\n]\n");
}

#[test]
fn overrides_merge_in_source_order_and_scope_respect_editorconfig() {
    let dir = TempDir::new("ov-order-ec");
    let xdg = TempDir::new("ov-order-ec-xdg");

    dir.write(
        ".editorconfig",
        "root = true\n\n[*.toml]\nindent_size = 6\ntrim_trailing_whitespace = true\n",
    );
    // Document order: `*.toml` -> `special.toml` -> `*.toml` is impossible (duplicate key),
    // so test `"z.toml"` / `"*.toml"` / `"packages/**/*.toml"` in non-alphabetical order:
    // `"z*"` (listed first) < `"*"` (listed second) < `"z.toml"` (listed third)
    dir.write(
        ".config/toml-fmt.toml",
        r#"
[default]
indent_size = 2

[override."z*"]
indent_size = 5

[override."*.toml"]
indent_size = 3

[override."special.toml"]
respect_editorconfig = false
indent_size = 4
"#,
    );

    let input = "arr = [\n1,\n]   \n";
    let z_file = dir.write("z.toml", input);
    let plain = dir.write("a.toml", input);
    let special = dir.write("special.toml", input);

    // z.toml matches "z*" (indent 5) then "*.toml" (indent 3) -> later override wins (3)
    // even though "*.toml" sorts alphabetically before "z*"!
    // trim_trailing_whitespace comes from .editorconfig (respect_editorconfig defaults to true).
    let out_z = cmd_isolated(xdg.path()).arg(&z_file).output().unwrap();
    assert_ok_stdout(&out_z, "arr = [\n   1,\n]\n");

    // a.toml matches only "*.toml" -> indent 3, trim_trailing_whitespace from .editorconfig.
    let out_a = cmd_isolated(xdg.path()).arg(&plain).output().unwrap();
    assert_ok_stdout(&out_a, "arr = [\n   1,\n]\n");

    // special.toml matches "*.toml" then "special.toml" (respect_editorconfig = false) ->
    // discards .editorconfig's trim_trailing_whitespace = true!
    let out_special = cmd_isolated(xdg.path()).arg(&special).output().unwrap();
    assert_ok_stdout(&out_special, "arr = [\n    1,\n]   \n");

    // Stdin never matches [override."..."] -> uses [default] (indent 2) + .editorconfig (trim).
    let out_stdin = run_stdin_isolated(xdg.path(), dir.path(), &[], input);
    assert_ok_stdout(&out_stdin, "arr = [\n  1,\n]\n");
}

#[test]
fn override_expand_collapse_tables_concatenate_with_provenance_tie_breaking() {
    let dir = TempDir::new("ov-provenance");
    let xdg = TempDir::new("ov-provenance-xdg");

    // XDG layer:
    // - override "*.toml": expand ["a.b"] (rank 1), collapse ["same"] (rank 1)
    fs::create_dir_all(xdg.path().join("toml-fmt")).unwrap();
    fs::write(
        xdg.path().join("toml-fmt/config.toml"),
        r#"
[override."*.toml".expand]
tables = ["a.b"]

[override."*.toml".collapse]
tables = ["same"]
"#,
    )
    .unwrap();

    // Project layer:
    // - override "*.toml": collapse ["a"] (rank 2, shallower than XDG's "a.b"!), expand ["same"] (rank 2, exact tie with XDG's "same"!)
    // - override "both.toml": expand ["tie"], collapse ["tie"] (rank 3, same block -> collapse wins!)
    dir.write(
        ".config/toml-fmt.toml",
        r#"
[override."*.toml".expand]
tables = ["same"]

[override."*.toml".collapse]
tables = ["a"]

[override."both.toml".expand]
tables = ["tie"]

[override."both.toml".collapse]
tables = ["tie"]
"#,
    );

    let input = "\
same.z = 3

[a]
k = 1

[a.b]
x = 1

[a.c]
y = 2

[tie]
w = 4
";
    let file = dir.write("both.toml", input);
    let out = cmd_isolated(xdg.path()).arg(&file).output().unwrap();
    assert_ok_stdout(
        &out,
        "\
tie.w = 4

[same]
z = 3

[a]
k = 1
c.y = 2

[a.b]
x = 1
",
    );
}

#[test]
fn cross_layer_depth_inversion_exits_3_and_mixed_layout_exits_3() {
    let dir = TempDir::new("depth-inv");
    let xdg = TempDir::new("depth-inv-xdg");
    let file = dir.write("a.toml", "a = 1\n");

    // XDG sets expand.table_depth = 2, project sets collapse.table_depth = 1 -> exit 3
    fs::create_dir_all(xdg.path().join("toml-fmt")).unwrap();
    fs::write(
        xdg.path().join("toml-fmt/config.toml"),
        "[expand]\ntable_depth = 2\n",
    )
    .unwrap();
    dir.write(".config/toml-fmt.toml", "[collapse]\ntable_depth = 1\n");
    let out_cross = cmd_isolated(xdg.path()).arg(&file).output().unwrap();
    assert_err_exit(&out_cross, 3, Some("expand.table_depth"));

    // Config sets collapse.table_depth = 1, CLI sets --expand-table-depth 2 -> exit 3
    fs::remove_file(xdg.path().join("toml-fmt/config.toml")).unwrap();
    let out_cli_cfg = cmd_isolated(xdg.path())
        .args(["--expand-table-depth", "2"])
        .arg(&file)
        .output()
        .unwrap();
    assert_err_exit(&out_cli_cfg, 3, Some("expand.table_depth"));

    // Mixed [default] and bare top-level key -> exit 3
    let mixed = dir.write("mixed.toml", "indent_size = 2\n[default]\ntab_width = 4\n");
    let out_mixed = cmd_isolated(xdg.path())
        .arg("--config")
        .arg(&mixed)
        .arg(&file)
        .output()
        .unwrap();
    assert_err_exit(&out_mixed, 3, Some("[default]"));

    // Obsolete config key -> exit 3
    let obs = dir.write("obs.toml", "table_depth = 1\n");
    let out_obs = cmd_isolated(xdg.path())
        .arg("--config")
        .arg(&obs)
        .arg(&file)
        .output()
        .unwrap();
    assert_err_exit(&out_obs, 3, Some("table_depth"));

    // Empty [override.""] key -> exit 3
    let empty_ov = dir.write("empty-ov.toml", "[override.\"\"]\nindent_size = 4\n");
    let out_empty = cmd_isolated(xdg.path())
        .arg("--config")
        .arg(&empty_ov)
        .arg(&file)
        .output()
        .unwrap();
    assert_err_exit(&out_empty, 3, Some("override"));

    // files is not a valid key inside [override."..."] -> exit 3
    let ov_files = dir.write(
        "ov-files.toml",
        "[override.\"a.toml\"]\nfiles = [\"a.toml\"]\n",
    );
    let out_files = cmd_isolated(xdg.path())
        .arg("--config")
        .arg(&ov_files)
        .arg(&file)
        .output()
        .unwrap();
    assert_err_exit(&out_files, 3, Some("files"));
}

#[test]
fn rejects_invalid_ignore_files_with_exit_3() {
    let dir = TempDir::new("ignore-invalid");
    let xdg = TempDir::new("ignore-invalid-xdg");
    let file = dir.write("sample.toml", "a = 1\n");

    let cases = [
        ("ignore_files = \"*.toml\"\n", "ignore_files"),
        ("ignore_files = [1]\n", "ignore_files"),
        ("ignore_files = [\"\"]\n", "ignore_files"),
        ("ignore_files = [\"!\"]\n", "ignore_files"),
        ("[default]\nignore_files = \"*.toml\"\n", "ignore_files"),
        ("[default]\nignore_files = [\"\"]\n", "ignore_files"),
        (
            "[override.\"sample.toml\"]\nignore_files = [\"\"]\n",
            "ignore_files",
        ),
        (
            "[override.\"sample.toml\"]\nignore_files = [1]\n",
            "ignore_files",
        ),
    ];

    for (content, key) in cases {
        let cfg = dir.write("bad.toml", content);
        let out = cmd_isolated(xdg.path())
            .arg("--config")
            .arg(&cfg)
            .arg(&file)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(3), "config: {content:?}");
        assert!(out.stdout.is_empty(), "config: {content:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.starts_with("toml-fmt:") && stderr.contains(key),
            "expected actionable error mentioning {key} for {content:?}, got: {stderr:?}"
        );
    }
}

#[test]
fn ignore_files_skips_matching_files_in_default_shorthand_and_overrides() {
    let dir = TempDir::new("ignore-default-ov");
    let xdg = TempDir::new("ignore-default-ov-xdg");
    let dirty = "a = 1";

    dir.write("toml-fmt.toml", "ignore_files = [\"*.gen.toml\"]\n");
    let skipped = dir.write("skip.gen.toml", dirty);
    let kept = dir.write("keep.toml", dirty);

    let out_skip = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&skipped)
        .output()
        .unwrap();
    assert_clean_ok(&out_skip);
    assert_eq!(fs::read_to_string(&skipped).unwrap(), dirty);

    let out_keep = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&kept)
        .output()
        .unwrap();
    assert_ok_stdout(&out_keep, "a = 1\n");

    dir.write(
        ".config/toml-fmt.toml",
        r#"
[default]
ignore_files = ["generated/*.toml"]

[override."keep.gen.toml"]
ignore_files = ["!keep.gen.toml"]
"#,
    );
    fs::remove_file(dir.path().join("toml-fmt.toml")).unwrap();

    let generated = dir.write("generated/out.toml", dirty);
    let keep_gen = dir.write("keep.gen.toml", dirty);
    let other_gen = dir.write("other.gen.toml", dirty);

    let out_generated = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&generated)
        .output()
        .unwrap();
    assert_clean_ok(&out_generated);

    // Default ignore does not list *.gen.toml here, so other.gen.toml is formatted.
    let out_other = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&other_gen)
        .output()
        .unwrap();
    assert_ok_stdout(&out_other, "a = 1\n");

    // keep.gen.toml is not ignored by default patterns in this second config.
    let out_keep_gen = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&keep_gen)
        .output()
        .unwrap();
    assert_ok_stdout(&out_keep_gen, "a = 1\n");
}

#[test]
fn ignore_files_negation_unignores_within_list_overrides_and_layers() {
    let dir = TempDir::new("ignore-negate");
    let xdg = TempDir::new("ignore-negate-xdg");
    let dirty = "a = 1";

    dir.write(
        "toml-fmt.toml",
        "ignore_files = [\"*.gen.toml\", \"!keep.gen.toml\"]\n",
    );
    let keep_gen = dir.write("keep.gen.toml", dirty);
    let skip_gen = dir.write("skip.gen.toml", dirty);

    let out_keep = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&keep_gen)
        .output()
        .unwrap();
    assert_ok_stdout(&out_keep, "a = 1\n");

    let out_skip = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&skip_gen)
        .output()
        .unwrap();
    assert_clean_ok(&out_skip);

    dir.write(
        "toml-fmt.toml",
        r#"
[default]
ignore_files = ["*.gen.toml"]

[override."keep.gen.toml"]
ignore_files = ["!keep.gen.toml"]
"#,
    );
    let out_keep_ov = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&keep_gen)
        .output()
        .unwrap();
    assert_ok_stdout(&out_keep_ov, "a = 1\n");

    let out_skip_ov = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&skip_gen)
        .output()
        .unwrap();
    assert_clean_ok(&out_skip_ov);

    fs::create_dir_all(xdg.path().join("toml-fmt")).unwrap();
    fs::write(
        xdg.path().join("toml-fmt/config.toml"),
        "ignore_files = [\"*.gen.toml\"]\n",
    )
    .unwrap();
    dir.write("toml-fmt.toml", "ignore_files = [\"!keep.gen.toml\"]\n");

    let out_keep_layer = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&keep_gen)
        .output()
        .unwrap();
    assert_ok_stdout(&out_keep_layer, "a = 1\n");

    let out_skip_layer = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&skip_gen)
        .output()
        .unwrap();
    assert_clean_ok(&out_skip_layer);
}

#[test]
fn ignore_files_respects_config_base_dir_and_zero_dir_globs() {
    let dir = TempDir::new("ignore-basedir");
    let xdg = TempDir::new("ignore-basedir-xdg");
    let dirty = "a = 1";

    dir.write(
        ".config/toml-fmt.toml",
        "ignore_files = [\"vendor/**/*.toml\", \"**/skip.toml\"]\n",
    );
    let vendor = dir.write("vendor/pkg.toml", dirty);
    let nested_skip = dir.write("nested/skip.toml", dirty);
    let root_skip = dir.write("skip.toml", dirty);
    let keep = dir.write("keep.toml", dirty);

    for path in [&vendor, &nested_skip, &root_skip] {
        let out = cmd_isolated(xdg.path())
            .current_dir(dir.path())
            .arg(path)
            .output()
            .unwrap();
        assert_clean_ok(&out);
    }

    let out_keep = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&keep)
        .output()
        .unwrap();
    assert_ok_stdout(&out_keep, "a = 1\n");
}

#[test]
fn ignore_files_skips_walk_explicit_check_diff_and_in_place() {
    let dir = TempDir::new("ignore-modes");
    let xdg = TempDir::new("ignore-modes-xdg");
    dir.write("toml-fmt.toml", "ignore_files = [\"*.gen.toml\"]\n");
    let skipped = dir.write("skip.gen.toml", "a = 1");
    let kept = dir.write("keep.toml", "b = 2");

    let walk = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(".")
        .output()
        .unwrap();
    assert_eq!(walk.status.code(), Some(0));
    let walk_stdout = String::from_utf8_lossy(&walk.stdout);
    assert!(
        walk_stdout.contains("b = 2\n"),
        "expected kept file in walk stdout, got: {walk_stdout:?}"
    );
    assert!(
        !walk_stdout.contains("a = 1"),
        "ignored file must not appear in stdout, got: {walk_stdout:?}"
    );

    let explicit = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&skipped)
        .output()
        .unwrap();
    assert_clean_ok(&explicit);

    let check = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["--check"])
        .arg(&skipped)
        .output()
        .unwrap();
    assert_clean_ok(&check);

    let diff = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["--diff"])
        .arg(&skipped)
        .output()
        .unwrap();
    assert_clean_ok(&diff);

    let in_place = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["-i"])
        .arg(&skipped)
        .output()
        .unwrap();
    assert_clean_ok(&in_place);
    assert_eq!(fs::read_to_string(&skipped).unwrap(), "a = 1");
    assert_eq!(fs::read_to_string(&kept).unwrap(), "b = 2");

    let walk_check = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["--check", "."])
        .output()
        .unwrap();
    assert_eq!(walk_check.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&walk_check.stderr);
    assert!(stderr.contains("keep.toml"), "got: {stderr:?}");
    assert!(!stderr.contains("skip.gen.toml"), "got: {stderr:?}");
}

#[test]
fn ignore_files_never_matches_stdin() {
    let dir = TempDir::new("ignore-stdin");
    let xdg = TempDir::new("ignore-stdin-xdg");
    dir.write("toml-fmt.toml", "ignore_files = [\"*.toml\", \"*\"]\n");

    let out = run_stdin_isolated(xdg.path(), dir.path(), &[], "a = 1");
    assert_ok_stdout(&out, "a = 1\n");
}

#[test]
fn explicit_config_ignore_files_skips_xdg_and_project_layers() {
    let dir = TempDir::new("ignore-explicit");
    let xdg = TempDir::new("ignore-explicit-xdg");
    fs::create_dir_all(xdg.path().join("toml-fmt")).unwrap();
    fs::write(
        xdg.path().join("toml-fmt/config.toml"),
        "ignore_files = [\"*.toml\"]\n",
    )
    .unwrap();
    dir.write("toml-fmt.toml", "ignore_files = [\"*.toml\"]\n");
    let cfg = dir.write("explicit.toml", "ignore_files = []\n");
    let file = dir.write("sample.toml", "a = 1");

    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg("--config")
        .arg(&cfg)
        .arg(&file)
        .output()
        .unwrap();
    assert_ok_stdout(&out, "a = 1\n");
}
