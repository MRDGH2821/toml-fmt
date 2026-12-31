mod common;

use std::fs;

use common::{
    TempDir, assert_err_exit, assert_ok_stdout, cmd_isolated, run_isolated, run_stdin_isolated,
};

fn schema_config() -> &'static str {
    "[sort]\nkeys = true\ntables = true\ninline_tables = true\ntable_keys_order = \"schema\"\n"
}

fn format_named(name: &str, file: &str, input: &str, extra: &[&str]) -> std::process::Output {
    let dir = TempDir::new("toml-fmt-schema", name);
    let xdg = TempDir::new("toml-fmt-schema", &format!("{name}-xdg"));
    dir.write("toml-fmt.toml", schema_config());
    let path = dir.write(file, input);
    let mut args = extra.to_vec();
    let path_str = path.to_str().unwrap().to_owned();
    args.push(&path_str);
    run_isolated(xdg.path(), dir.path(), &args)
}

#[test]
fn pyproject_project_keys_follow_schema_order() {
    let input = "\
[project]
dependencies = [\"zensical==0.1.8\"]
name = \"mise-pypi-tool-environment\"
requires-python = \">=3.11\"
version = \"0.0.0\"
";
    let out = format_named("project", "pyproject.toml", input, &[]);
    assert_ok_stdout(
        &out,
        "\
[project]
name = \"mise-pypi-tool-environment\"
version = \"0.0.0\"
requires-python = \">=3.11\"
dependencies = [\"zensical==0.1.8\"]
",
    );
}

#[test]
fn unknown_schema_keys_keep_source_order() {
    let input = "\
[project]
zzz_unknown = 1
name = \"demo\"
aaa_unknown = 2
version = \"0.1.0\"
";
    let out = format_named("unknown", "pyproject.toml", input, &[]);
    assert_ok_stdout(
        &out,
        "\
[project]
name = \"demo\"
version = \"0.1.0\"
zzz_unknown = 1
aaa_unknown = 2
",
    );
}

#[test]
fn pyproject_map_and_group_tables_match_embedded_strategies() {
    let input = "\
[dependency-groups]
dev = [\"pytest\"]

[tool.ruff]
line-length = 100

[project]
name = \"demo\"

[project.urls]
Zebra = \"z\"
Home = \"h\"

[project.scripts]
zeta = \"z:main\"
alpha = \"a:main\"

[project.optional-dependencies]
zeta = [\"z\"]
alpha = [\"a\"]
";
    let out = format_named("maps", "pyproject.toml", input, &[]);
    assert_ok_stdout(
        &out,
        "\
[project]
name = \"demo\"

[project.urls]
Home = \"h\"
Zebra = \"z\"

[project.scripts]
alpha = \"a:main\"
zeta = \"z:main\"

[project.optional-dependencies]
alpha = [\"a\"]
zeta = [\"z\"]

[dependency-groups]
dev = [\"pytest\"]

[tool.ruff]
line-length = 100
",
    );
}

#[test]
fn cargo_tables_match_embedded_strategies() {
    let input = "\
[workspace]
members = [\"a\"]

[dependencies]
zeta = \"1\"
alpha = \"1\"

[features]
zeta = []
alpha = []

[lints.rust]
unexpected_cfgs = \"warn\"
unsafe_code = \"forbid\"

[package]
version = \"0.1.0\"
name = \"demo\"
edition = \"2021\"

[profile.release]
lto = true
opt-level = 3
";
    let out = format_named("cargo", "Cargo.toml", input, &[]);
    assert_ok_stdout(
        &out,
        "\
[package]
name = \"demo\"
version = \"0.1.0\"
edition = \"2021\"

[features]
alpha = []
zeta = []

[dependencies]
alpha = \"1\"
zeta = \"1\"

[lints.rust]
unexpected_cfgs = \"warn\"
unsafe_code = \"forbid\"

[workspace]
members = [\"a\"]

[profile.release]
opt-level = 3
lto = true
",
    );
}

#[test]
fn inline_table_keys_follow_schema_order() {
    let input = "\
[project]
authors = [{ email = \"a@example.com\", name = \"Ada\" }]
name = \"demo\"
";
    let out = format_named("inline", "pyproject.toml", input, &[]);
    assert_ok_stdout(
        &out,
        "\
[project]
name = \"demo\"
authors = [{ name = \"Ada\", email = \"a@example.com\" }]
",
    );
}

#[test]
fn explicit_ascending_overrides_schema() {
    let input = "\
[project]
name = \"demo\"
dependencies = [\"x\"]
";
    let dir = TempDir::new("toml-fmt-schema", "asc");
    let xdg = TempDir::new("toml-fmt-schema", "asc-xdg");
    dir.write(
        "toml-fmt.toml",
        "[sort]\nkeys = true\ntable_keys_order = \"ascending\"\n",
    );
    let path = dir.write("pyproject.toml", input);
    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&path)
        .output()
        .unwrap();
    assert_ok_stdout(
        &out,
        "\
[project]
dependencies = [\"x\"]
name = \"demo\"
",
    );
}

#[test]
fn other_basename_and_stdin_fall_back_to_sort_method() {
    let input = "\
[project]
name = \"demo\"
dependencies = [\"x\"]
";
    let named = format_named("other", "plain.toml", input, &[]);
    assert_ok_stdout(
        &named,
        "\
[project]
dependencies = [\"x\"]
name = \"demo\"
",
    );

    let dir = TempDir::new("toml-fmt-schema", "stdin");
    let xdg = TempDir::new("toml-fmt-schema", "stdin-xdg");
    dir.write("toml-fmt.toml", schema_config());
    let stdin = run_stdin_isolated(xdg.path(), dir.path(), &[], input);
    assert_ok_stdout(
        &stdin,
        "\
[project]
dependencies = [\"x\"]
name = \"demo\"
",
    );
}

#[test]
fn unset_order_stays_ascending_and_schema_alone_does_not_sort() {
    let input = "\
[project]
name = \"demo\"
dependencies = [\"x\"]
";
    let dir = TempDir::new("toml-fmt-schema", "defaults");
    let xdg = TempDir::new("toml-fmt-schema", "defaults-xdg");
    dir.write("toml-fmt.toml", "[sort]\nkeys = true\n");
    let path = dir.write("pyproject.toml", input);
    let sorted = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&path)
        .output()
        .unwrap();
    assert_ok_stdout(
        &sorted,
        "\
[project]
dependencies = [\"x\"]
name = \"demo\"
",
    );

    dir.write("toml-fmt.toml", "[sort]\ntable_keys_order = \"schema\"\n");
    let unsorted = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&path)
        .output()
        .unwrap();
    assert_ok_stdout(&unsorted, input);
}

#[test]
fn schema_output_is_idempotent() {
    let input = "\
[project]
dependencies = [\"x\"]
name = \"demo\"
";
    let first = format_named("idem", "pyproject.toml", input, &[]);
    assert_eq!(first.status.code(), Some(0));
    let once = String::from_utf8(first.stdout).unwrap();
    let second = format_named("idem2", "pyproject.toml", &once, &[]);
    assert_ok_stdout(&second, &once);
}

#[test]
fn schema_directive_orders_project_keys() {
    let dir = TempDir::new("toml-fmt-schema", "old-schema-dir");
    let xdg = TempDir::new("toml-fmt-schema", "old-schema-dir-xdg");
    let path = dir.write(
        "pyproject.toml",
        "# toml-fmt: table_keys_order = \"schema\"\n\n[project]\ndependencies = [\"x\"]\nname = \"demo\"\n",
    );
    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&path)
        .output()
        .unwrap();
    assert_ok_stdout(
        &out,
        "# toml-fmt: table_keys_order = \"schema\"\n\n[project]\nname = \"demo\"\ndependencies = [\"x\"]\n",
    );
}

#[test]
fn descending_config_overrides_schema_table_sections() {
    let dir = TempDir::new("toml-fmt-schema", "desc-tables");
    let xdg = TempDir::new("toml-fmt-schema", "desc-tables-xdg");
    dir.write(
        "toml-fmt.toml",
        "[sort]\ntables = true\ntable_keys_order = \"descending\"\n",
    );
    let path = dir.write(
        "pyproject.toml",
        "[tool.ruff]\nline-length = 1\n\n[project]\nname = \"demo\"\n\n[build-system]\nrequires = []\n",
    );
    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&path)
        .output()
        .unwrap();
    assert_ok_stdout(
        &out,
        "[tool.ruff]\nline-length = 1\n\n[project]\nname = \"demo\"\n\n[build-system]\nrequires = []\n",
    );
}

#[test]
fn document_schema_directives_enable_key_sorting() {
    let dir = TempDir::new("toml-fmt-schema", "doc-dir");
    let xdg = TempDir::new("toml-fmt-schema", "doc-dir-xdg");
    let dotted = "\
# toml-fmt: sort.table_keys_order = \"schema\"

[project]
dependencies = [\"x\"]
name = \"demo\"
";
    let nested = "\
# toml-fmt: sort = { table_keys_order = \"schema\" }

[project]
dependencies = [\"x\"]
name = \"demo\"
";
    let expected = "\
# toml-fmt: sort.table_keys_order = \"schema\"

[project]
name = \"demo\"
dependencies = [\"x\"]
";
    let dotted_path = dir.write("pyproject.toml", dotted);
    let dotted_out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&dotted_path)
        .output()
        .unwrap();
    assert_ok_stdout(&dotted_out, expected);

    let nested_file = dir.write("pyproject.toml", nested);
    let nested_out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .arg(&nested_file)
        .output()
        .unwrap();
    assert_ok_stdout(
        &nested_out,
        "\
# toml-fmt: sort = { table_keys_order = \"schema\" }

[project]
name = \"demo\"
dependencies = [\"x\"]
",
    );
}

#[test]
fn old_table_keys_order_warns_and_mix_exits_3() {
    let dir = TempDir::new("toml-fmt-schema", "old-name");
    let xdg = TempDir::new("toml-fmt-schema", "old-name-xdg");
    let old = run_stdin_isolated(
        xdg.path(),
        dir.path(),
        &[],
        "# toml-fmt: table_keys_order = \"ascending\"\n\nb = 1\na = 2\n",
    );
    assert_eq!(old.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&old.stderr).contains("table_keys_order"),
        "{}",
        String::from_utf8_lossy(&old.stderr)
    );

    let mixed = run_stdin_isolated(
        xdg.path(),
        dir.path(),
        &[],
        "# toml-fmt: table_keys_order = \"ascending\"\n# toml-fmt: sort.table_keys_order = \"descending\"\n\na = 1\n",
    );
    assert_err_exit(&mixed, 3, Some("sort.table_keys_order"));
}

#[test]
fn disable_table_keys_order_keeps_ascending() {
    let dir = TempDir::new("toml-fmt-schema", "mask");
    let xdg = TempDir::new("toml-fmt-schema", "mask-xdg");
    dir.write("toml-fmt.toml", schema_config());
    let path = dir.write(
        "pyproject.toml",
        "\
# toml-fmt: disable-file = [\"sort.table_keys_order\"]

[project]
name = \"demo\"
dependencies = [\"x\"]
",
    );
    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["--sort-table-keys-order=schema"])
        .arg(&path)
        .output()
        .unwrap();
    assert_ok_stdout(
        &out,
        "\
# toml-fmt: disable-file = [\"sort.table_keys_order\"]

[project]
dependencies = [\"x\"]
name = \"demo\"
",
    );
}

#[test]
fn cli_ascending_overrides_schema() {
    let input = "\
[project]
name = \"demo\"
dependencies = [\"x\"]
";
    let out = format_named(
        "cli-asc",
        "pyproject.toml",
        input,
        &["--sort-table-keys-order=ascending"],
    );
    assert_ok_stdout(
        &out,
        "\
[project]
dependencies = [\"x\"]
name = \"demo\"
",
    );
}

#[test]
fn cli_array_tables_order_overrides_rule() {
    let dir = TempDir::new("toml-fmt-schema", "aot");
    let xdg = TempDir::new("toml-fmt-schema", "aot-xdg");
    dir.write(
        "toml-fmt.toml",
        "[[sort.array_of_tables]]\npath = \"$.items\"\nby = \"name\"\n",
    );
    let path = dir.write(
        "plain.toml",
        "\
[[items]]
name = \"a\"

[[items]]
name = \"b\"
",
    );
    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["--sort-array-tables-order=descending"])
        .arg(&path)
        .output()
        .unwrap();
    assert_ok_stdout(
        &out,
        "\
[[items]]
name = \"b\"

[[items]]
name = \"a\"
",
    );
}

#[test]
fn cli_descending_overrides_schema_table_sections() {
    let dir = TempDir::new("toml-fmt-schema", "cli-desc-tables");
    let xdg = TempDir::new("toml-fmt-schema", "cli-desc-tables-xdg");
    dir.write(
        "toml-fmt.toml",
        "[sort]\ntables = true\ntable_keys_order = \"schema\"\n",
    );
    let path = dir.write(
        "pyproject.toml",
        "\
[tool.ruff]
line-length = 1

[project]
name = \"demo\"

[build-system]
requires = []
",
    );
    let out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["--sort-table-keys-order=descending"])
        .arg(&path)
        .output()
        .unwrap();
    assert_ok_stdout(
        &out,
        "\
[tool.ruff]
line-length = 1

[project]
name = \"demo\"

[build-system]
requires = []
",
    );
}

#[test]
fn migrate_leaves_nested_sort_order_directives() {
    let dir = TempDir::new("toml-fmt-schema", "migrate-nested");
    let xdg = TempDir::new("toml-fmt-schema", "migrate-nested-xdg");
    let input = "\
# toml-fmt: sort = { table_keys_order = \"schema\", array_tables_order = \"descending\" }

name = \"demo\"
";
    let path = dir.write("pyproject.toml", input);
    let written = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["migrate", "--write", "pyproject.toml"])
        .output()
        .unwrap();
    assert_eq!(
        written.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&written.stderr)
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), input);
}

#[test]
fn migrate_rewrites_directives_and_rejects_stdin() {
    let dir = TempDir::new("toml-fmt-schema", "migrate-path");
    let xdg = TempDir::new("toml-fmt-schema", "migrate-path-xdg");
    let path = dir.write(
        "pyproject.toml",
        "# toml-fmt: table_keys_order = \"ascending\"\n# toml-fmt: sort_keys = true\n\nname = \"demo\"\n",
    );
    let dry = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["migrate", "pyproject.toml"])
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
    assert!(dry_text.contains("table_keys_order"), "{dry_text}");
    assert!(
        fs::read_to_string(&path)
            .unwrap()
            .contains("table_keys_order")
    );

    let written = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["migrate", "--write", "pyproject.toml"])
        .output()
        .unwrap();
    assert_eq!(
        written.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&written.stderr)
    );
    let migrated = fs::read_to_string(&path).unwrap();
    assert!(migrated.contains("sort.table_keys_order"), "{migrated}");
    assert!(migrated.contains("sort.keys"), "{migrated}");
    assert!(
        !migrated.contains("toml-fmt: table_keys_order"),
        "{migrated}"
    );
    assert!(!migrated.contains("toml-fmt: sort_keys"), "{migrated}");

    let stdin = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["migrate", "-"])
        .output()
        .unwrap();
    assert_err_exit(&stdin, 2, Some("stdin"));
}
