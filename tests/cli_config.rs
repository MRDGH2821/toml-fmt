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
            "toml-fmt-cli-config-test-{}-{}-{name}",
            std::process::id(),
            id
        ));
        let _ = fs::remove_dir_all(&path);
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

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn cmd_isolated(xdg: &Path) -> Command {
    let mut cmd = Command::new(BIN);
    cmd.env("XDG_CONFIG_HOME", xdg);
    cmd.env("HOME", xdg);
    cmd
}

fn run_stdin_isolated(xdg: &Path, cwd: &Path, args: &[&str], input: &str) -> std::process::Output {
    let mut child = cmd_isolated(xdg)
        .current_dir(cwd)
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
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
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

    assert_eq!(out.status.code(), Some(3));
    assert!(out.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.starts_with("toml-fmt:"),
        "expected toml-fmt: prefix, got: {stderr:?}"
    );
    assert!(
        stderr.contains("no_such_option"),
        "expected unknown key name in stderr, got: {stderr:?}"
    );
}

#[test]
fn rejects_invalid_config_value_with_exit_3() {
    let dir = TempDir::new("invalid-val");
    let xdg = TempDir::new("invalid-val-xdg");
    let file = dir.write("sample.toml", "a = 1\n");

    let cases = [
        ("toml_version = \"v2.0.0\"\n", "toml_version"),
        ("indent_style = \"spaces\"\n", "indent_style"),
        ("indent_width = 0\n", "indent_width"),
        ("line_width = 0\n", "line_width"),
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

    assert_eq!(out.status.code(), Some(3));
    assert!(out.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.starts_with("toml-fmt:"),
        "expected toml-fmt: prefix, got: {stderr:?}"
    );
}

#[test]
fn precedence_defaults_xdg_editorconfig_project_cli() {
    let root = TempDir::new("precedence");
    let xdg = TempDir::new("precedence-xdg");

    // Layer 2: XDG user config sets indent_width=6, table_blank_lines=2, end_of_line="crlf", insert_final_newline=false
    fs::create_dir_all(xdg.path().join("toml-fmt")).unwrap();
    fs::write(
        xdg.path().join("toml-fmt/config.toml"),
        "\
indent_width = 6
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

    // Layer 4: project config (.config/toml-fmt.toml) overrides indent_width=3
    root.write(
        "proj/.config/toml-fmt.toml",
        "\
indent_width = 3
",
    );

    let file = root.write("proj/sub/data.toml", "arr = [\n1,\n2,\n]\n[sec]\nx = 1\n");

    // Without CLI flags:
    // - indent_width = 3 (project config beats .editorconfig=4 beats XDG=6)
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
            "--indent-width",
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
    dir.write("toml-fmt.toml", "indent_width = 4\n");
    let file_a = dir.write("a.toml", input);

    let out_a = cmd_isolated(xdg.path()).arg(&file_a).output().unwrap();
    assert_eq!(out_a.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out_a.stdout),
        "arr = [\n    1,\n]\n"
    );

    // Child directory has both .config/toml-fmt.toml and toml-fmt.toml -> .config wins
    dir.write("sub/toml-fmt.toml", "indent_width = 6\n");
    dir.write("sub/.config/toml-fmt.toml", "indent_width = 3\n");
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
    dir.write("toml-fmt.toml", "indent_width = 6\n");
    let custom = dir.write("custom.toml", "indent_width = 4\n");
    let file = dir.write("data.toml", "arr = [\n1,\n]\n[s]\na = 1\n");

    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg("--config")
        .arg(&custom)
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    // table_blank_lines uses default 1 (not XDG's 3), indent_width uses custom 4 (not project's 6)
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
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "\
u8 = { x2 = 2, x10 = 1 }
u256 = [\"v00\", \"v0\", \"v1\"]

[t2]
z = 1

[t10]
a = 2
b = 1
"
    );
}
