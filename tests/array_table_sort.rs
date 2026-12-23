use std::path::PathBuf;

use toml_fmt::config::parse_config_str;
use toml_fmt::{
    ArrayOfTablesRule, ArraySortBy, Config, FileContext, SortConfig, SortMethod, SortOrder, format,
};

fn fmt_with(input: &str, config: &Config) -> String {
    let out = format(input, config, &FileContext::default()).unwrap();
    let again = format(&out, config, &FileContext::default()).unwrap();
    assert_eq!(out, again, "formatting is not idempotent for:\n{input:?}");
    out
}

fn rule(path: &str) -> ArrayOfTablesRule {
    ArrayOfTablesRule {
        path: path.to_owned(),
        ..ArrayOfTablesRule::default()
    }
}

#[test]
fn array_of_tables_config_defaults_and_strict_parsing() {
    let cfg = Config::default();
    assert!(cfg.sort.array_of_tables.is_empty());

    let repo_root = std::env::current_dir().unwrap().join("repo");
    let config_path = repo_root.join(".config").join("toml-fmt.toml");
    let parsed = parse_config_str(
        r#"
[[sort.array_of_tables]]
files = ["Cargo.toml", "!target/**"]
path = "$.dependencies"

[[sort.array_of_tables]]
path = "$.services.*.routes[*].headers"
by = "name"
order = "descending"
method = "version_sort"
"#,
        Some(&config_path),
    )
    .unwrap();

    let rules = parsed.sort_array_of_tables.expect("expected rules");
    assert_eq!(rules.len(), 2);

    assert_eq!(
        rules[0],
        ArrayOfTablesRule {
            files: vec!["Cargo.toml".to_owned(), "!target/**".to_owned()],
            base_dir: Some(repo_root.clone()),
            path: "$.dependencies".to_owned(),
            by: ArraySortBy::FirstKey,
            order: SortOrder::Ascending,
            method: None,
        }
    );

    assert_eq!(
        rules[1],
        ArrayOfTablesRule {
            files: Vec::new(),
            base_dir: Some(repo_root),
            path: "$.services.*.routes[*].headers".to_owned(),
            by: ArraySortBy::Key("name".to_owned()),
            order: SortOrder::Descending,
            method: Some(SortMethod::VersionSort),
        }
    );

    // Inline table array syntax is also accepted
    let inline = parse_config_str(
        r#"
[sort]
array_of_tables = [{ path = "$['items']", method = "lexicographic" }]
"#,
        Some(&PathBuf::from("/proj/toml-fmt.toml")),
    )
    .unwrap();
    let inline_rules = inline.sort_array_of_tables.expect("expected rules");
    assert_eq!(inline_rules[0].base_dir, Some(PathBuf::from("/proj")));
    assert_eq!(inline_rules[0].method, Some(SortMethod::Lexicographic));

    let invalid_cases = [
        (
            "missing path",
            "[[sort.array_of_tables]]\nby = \"name\"\n",
            "path",
        ),
        (
            "invalid jsonpath missing dollar",
            "[[sort.array_of_tables]]\npath = \"items\"\n",
            "path",
        ),
        (
            "invalid jsonpath numeric index",
            "[[sort.array_of_tables]]\npath = \"$.items[0]\"\n",
            "path",
        ),
        (
            "invalid jsonpath recursive descent",
            "[[sort.array_of_tables]]\npath = \"$..items\"\n",
            "path",
        ),
        (
            "invalid order",
            "[[sort.array_of_tables]]\npath = \"$.items\"\norder = \"reverse\"\n",
            "order",
        ),
        (
            "invalid method",
            "[[sort.array_of_tables]]\npath = \"$.items\"\nmethod = \"natural\"\n",
            "method",
        ),
        (
            "empty by",
            "[[sort.array_of_tables]]\npath = \"$.items\"\nby = \"\"\n",
            "by",
        ),
        (
            "unknown rule key",
            "[[sort.array_of_tables]]\npath = \"$.items\"\nextra = true\n",
            "extra",
        ),
        (
            "unknown sort key",
            "[sort]\nunknown = true\n",
            "sort.unknown",
        ),
        (
            "non-array files",
            "[[sort.array_of_tables]]\nfiles = \"*.toml\"\npath = \"$.items\"\n",
            "files",
        ),
        (
            "non-string element in files",
            "[[sort.array_of_tables]]\nfiles = [123]\npath = \"$.items\"\n",
            "files",
        ),
        (
            "empty pattern in files",
            "[[sort.array_of_tables]]\nfiles = [\"\"]\npath = \"$.items\"\n",
            "files",
        ),
    ];

    for (name, input, expected_substr) in invalid_cases {
        let err = parse_config_str(input, None).expect_err(&format!("expected error for {name}"));
        assert!(
            err.to_string().contains(expected_substr),
            "expected '{expected_substr}' in error for {name}, got: {err}"
        );
    }
}

#[test]
fn sorts_by_first_key_before_sort_keys_runs() {
    let cfg = Config {
        sort_keys: true,
        sort: SortConfig {
            array_of_tables: vec![rule("$.deps")],
        },
        ..Config::default()
    };
    let input = "\
[[deps]]
z = \"b\"
a = \"x\"

[[deps]]
z = \"a\"
a = \"y\"
";
    // First key in source order is `z` ("b" vs "a"), NOT `a` ("x" vs "y") after sort_keys.
    let expected = "\
[[deps]]
a = \"y\"
z = \"a\"

[[deps]]
a = \"x\"
z = \"b\"
";
    let out = format(input, &cfg, &FileContext::default()).unwrap();
    assert_eq!(out, expected);
}

#[test]
fn sorts_ascending_descending_and_respects_method_override() {
    let input = "\
[[items]]
name = \"item10\"

[[items]]
name = \"item2\"

[[items]]
name = \"item1\"
";

    // Default inherits global sort_method (lexicographic) and ascending
    let lex_asc = Config {
        sort: SortConfig {
            array_of_tables: vec![rule("$.items")],
        },
        ..Config::default()
    };
    assert_eq!(
        fmt_with(input, &lex_asc),
        "\
[[items]]
name = \"item1\"

[[items]]
name = \"item10\"

[[items]]
name = \"item2\"
"
    );

    // Per-rule version_sort overrides global lexicographic
    let vs_asc = Config {
        sort_method: SortMethod::Lexicographic,
        sort: SortConfig {
            array_of_tables: vec![ArrayOfTablesRule {
                method: Some(SortMethod::VersionSort),
                ..rule("$.items")
            }],
        },
        ..Config::default()
    };
    assert_eq!(
        fmt_with(input, &vs_asc),
        "\
[[items]]
name = \"item1\"

[[items]]
name = \"item2\"

[[items]]
name = \"item10\"
"
    );

    // Per-rule version_sort descending
    let vs_desc = Config {
        sort: SortConfig {
            array_of_tables: vec![ArrayOfTablesRule {
                order: SortOrder::Descending,
                method: Some(SortMethod::VersionSort),
                ..rule("$.items")
            }],
        },
        ..Config::default()
    };
    assert_eq!(
        fmt_with(input, &vs_desc),
        "\
[[items]]
name = \"item10\"

[[items]]
name = \"item2\"

[[items]]
name = \"item1\"
"
    );

    // Per-rule lexicographic overrides global version_sort
    let lex_override = Config {
        sort_method: SortMethod::VersionSort,
        sort: SortConfig {
            array_of_tables: vec![ArrayOfTablesRule {
                method: Some(SortMethod::Lexicographic),
                ..rule("$.items")
            }],
        },
        ..Config::default()
    };
    assert_eq!(
        fmt_with(input, &lex_override),
        "\
[[items]]
name = \"item1\"

[[items]]
name = \"item10\"

[[items]]
name = \"item2\"
"
    );
}

#[test]
fn explicit_key_with_missing_key_fallback_and_non_scalar_trailing() {
    let cfg = Config {
        sort: SortConfig {
            array_of_tables: vec![ArrayOfTablesRule {
                by: ArraySortBy::Key("name".to_owned()),
                ..rule("$.items")
            }],
        },
        ..Config::default()
    };

    let input = "\
[[items]]
name = \"zeta\"

[[items]]

[[items]]
tags = [\"b\", \"a\"]
name = \"alpha\"

[[items]]
name = [\"not\", \"scalar\"]

[[items]]
z = \"last-fallback\"
b = \"beta\"

[[items]]
name = { nested = true }

[[items]]
name = \"gamma\"

[[items]]
z = \"second-fallback\"
a = \"aardvark\"
";
    // Note:
    // - Missing `name` on { z="last-fallback", b="beta" } falls back to alphabetically first key `b` = "beta".
    // - Missing `name` on { z="second-fallback", a="aardvark" } falls back to alphabetically first key `a` = "aardvark".
    // - Explicit `name = ["not", "scalar"]`, `name = { nested = true }`, and empty table stay at the end in source order.
    let expected = "\
[[items]]
z = \"second-fallback\"
a = \"aardvark\"

[[items]]
tags = [\"b\", \"a\"]
name = \"alpha\"

[[items]]
z = \"last-fallback\"
b = \"beta\"

[[items]]
name = \"gamma\"

[[items]]
name = \"zeta\"

[[items]]

[[items]]
name = [\"not\", \"scalar\"]

[[items]]
name = { nested = true }
";
    assert_eq!(fmt_with(input, &cfg), expected);

    // Non-scalars and empty tables stay at the end even when descending!
    let desc_cfg = Config {
        sort: SortConfig {
            array_of_tables: vec![ArrayOfTablesRule {
                by: ArraySortBy::Key("name".to_owned()),
                order: SortOrder::Descending,
                ..rule("$.items")
            }],
        },
        ..Config::default()
    };
    let desc_expected = "\
[[items]]
name = \"zeta\"

[[items]]
name = \"gamma\"

[[items]]
z = \"last-fallback\"
b = \"beta\"

[[items]]
tags = [\"b\", \"a\"]
name = \"alpha\"

[[items]]
z = \"second-fallback\"
a = \"aardvark\"

[[items]]

[[items]]
name = [\"not\", \"scalar\"]

[[items]]
name = { nested = true }
";
    assert_eq!(fmt_with(input, &desc_cfg), desc_expected);
}

#[test]
fn typed_comparisons_and_cross_type_scalar_ties() {
    let int_cfg = Config {
        sort: SortConfig {
            array_of_tables: vec![rule("$.n")],
        },
        ..Config::default()
    };
    let ints = "\
[[n]]
v = 10

[[n]]
v = -2

[[n]]
v = 2
";
    assert_eq!(
        fmt_with(ints, &int_cfg),
        "[[n]]\nv = -2\n\n[[n]]\nv = 2\n\n[[n]]\nv = 10\n"
    );

    let float_cfg = Config {
        sort: SortConfig {
            array_of_tables: vec![rule("$.f")],
        },
        ..Config::default()
    };
    let floats = "\
[[f]]
v = 3.5

[[f]]
v = 1.2

[[f]]
v = 2.0
";
    assert_eq!(
        fmt_with(floats, &float_cfg),
        "[[f]]\nv = 1.2\n\n[[f]]\nv = 2.0\n\n[[f]]\nv = 3.5\n"
    );

    let bool_cfg = Config {
        sort: SortConfig {
            array_of_tables: vec![rule("$.b")],
        },
        ..Config::default()
    };
    assert_eq!(
        fmt_with("[[b]]\nv = true\n\n[[b]]\nv = false\n", &bool_cfg),
        "[[b]]\nv = false\n\n[[b]]\nv = true\n"
    );

    let date_cfg = Config {
        sort: SortConfig {
            array_of_tables: vec![rule("$.d")],
        },
        ..Config::default()
    };
    assert_eq!(
        fmt_with(
            "[[d]]\nv = 2026-01-02\n\n[[d]]\nv = 2025-12-31\n\n[[d]]\nv = 2026-01-01\n",
            &date_cfg
        ),
        "[[d]]\nv = 2025-12-31\n\n[[d]]\nv = 2026-01-01\n\n[[d]]\nv = 2026-01-02\n"
    );

    // Cross-type scalar values follow a deterministic, strictly transitive kind order:
    // Boolean < Number (Integer/Float numerically) < Datetime < String.
    let mixed_lex = Config {
        sort: SortConfig {
            array_of_tables: vec![ArrayOfTablesRule {
                method: Some(SortMethod::Lexicographic),
                ..rule("$.m")
            }],
        },
        ..Config::default()
    };
    let mixed_vs = Config {
        sort: SortConfig {
            array_of_tables: vec![ArrayOfTablesRule {
                method: Some(SortMethod::VersionSort),
                ..rule("$.m")
            }],
        },
        ..Config::default()
    };
    let mixed_input = "\
[[m]]
v = true

[[m]]
v = \"item10\"

[[m]]
v = 2

[[m]]
v = \"item2\"
";
    assert_eq!(
        fmt_with(mixed_input, &mixed_lex),
        "[[m]]\nv = true\n\n[[m]]\nv = 2\n\n[[m]]\nv = \"item10\"\n\n[[m]]\nv = \"item2\"\n"
    );
    // Within strings, version_sort still orders "item2" before "item10".
    assert_eq!(
        fmt_with(mixed_input, &mixed_vs),
        "[[m]]\nv = true\n\n[[m]]\nv = 2\n\n[[m]]\nv = \"item2\"\n\n[[m]]\nv = \"item10\"\n"
    );
}

#[test]
fn sorts_array_of_tables_before_collapse_arrays_of_tables() {
    let cfg = Config {
        table_depth: Some(1),
        collapse_arrays_of_tables: true,
        line_width: 100,
        sort: SortConfig {
            array_of_tables: vec![ArrayOfTablesRule {
                by: ArraySortBy::Key("name".to_owned()),
                ..rule("$.a.items")
            }],
        },
        ..Config::default()
    };
    let input = "\
[a]
x = 1

[[a.items]]
name = \"zeta\"

[[a.items]]
name = \"alpha\"
";
    assert_eq!(
        fmt_with(input, &cfg),
        "\
[a]
x = 1
items = [{ name = \"alpha\" }, { name = \"zeta\" }]
"
    );
}

#[test]
fn jsonpath_targeting_nested_arrays_and_first_rule_wins() {
    let cfg = Config {
        sort: SortConfig {
            array_of_tables: vec![
                // First rule wins for $.services.api.routes (descending)
                ArrayOfTablesRule {
                    order: SortOrder::Descending,
                    ..rule("$.services.api.routes")
                },
                // Fallback wildcard rule for other services (ascending)
                rule("$.services.*.routes"),
                // Quoted key with dot
                rule("$['dotted.key']"),
                // Nested array-of-tables inside an array-of-tables
                rule("$.groups[*].members"),
                // Sort groups themselves as well
                rule("$.groups"),
            ],
        },
        ..Config::default()
    };

    let input = "\
[[services.api.routes]]
path = \"/a\"

[[services.api.routes]]
path = \"/z\"

[[services.web.routes]]
path = \"/z\"

[[services.web.routes]]
path = \"/a\"

[[\"dotted.key\"]]
id = \"b\"

[[\"dotted.key\"]]
id = \"a\"

[[groups]]
name = \"beta\"

[[groups.members]]
name = \"zoe\"

[[groups.members]]
name = \"amy\"

[[groups]]
name = \"alpha\"

[[groups.members]]
name = \"max\"

[[groups.members]]
name = \"ben\"

[[untouched]]
name = \"b\"

[[untouched]]
name = \"a\"
";
    let expected = "\
[[services.api.routes]]
path = \"/z\"

[[services.api.routes]]
path = \"/a\"

[[services.web.routes]]
path = \"/a\"

[[services.web.routes]]
path = \"/z\"

[[\"dotted.key\"]]
id = \"a\"

[[\"dotted.key\"]]
id = \"b\"

[[groups]]
name = \"alpha\"

[[groups.members]]
name = \"ben\"

[[groups.members]]
name = \"max\"

[[groups]]
name = \"beta\"

[[groups.members]]
name = \"amy\"

[[groups.members]]
name = \"zoe\"

[[untouched]]
name = \"b\"

[[untouched]]
name = \"a\"
";
    assert_eq!(fmt_with(input, &cfg), expected);

    // `$` alone matches no array of tables
    let root_only = Config {
        sort: SortConfig {
            array_of_tables: vec![rule("$")],
        },
        ..Config::default()
    };
    assert_eq!(
        fmt_with("[[u]]\nx = \"b\"\n\n[[u]]\nx = \"a\"\n", &root_only),
        "[[u]]\nx = \"b\"\n\n[[u]]\nx = \"a\"\n"
    );
}

#[test]
fn comment_attachment_moves_direct_comments_and_keeps_section_comments_put() {
    let cfg = Config {
        sort: SortConfig {
            array_of_tables: vec![rule("$.servers")],
        },
        ..Config::default()
    };

    let input = "\
# Section comment for servers

# Block B comment
[[servers]]
name = \"b\" # inline b

# Block A line 1
# Block A line 2
[[servers]]
name = \"a\" # inline a
";
    let expected = "\
# Section comment for servers

# Block A line 1
# Block A line 2
[[servers]]
name = \"a\" # inline a

# Block B comment
[[servers]]
name = \"b\" # inline b
";
    assert_eq!(fmt_with(input, &cfg), expected);

    // Section comment separated by blank line with NO comment directly on block B
    let input_no_b_comment = "\
title = \"demo\"

# Section header

[[servers]]
name = \"b\"

# Block A only
[[servers]]
name = \"a\"
";
    let expected_no_b_comment = "\
title = \"demo\"

# Section header

# Block A only
[[servers]]
name = \"a\"

[[servers]]
name = \"b\"
";
    assert_eq!(fmt_with(input_no_b_comment, &cfg), expected_no_b_comment);
}

#[test]
fn first_key_non_scalar_stays_at_end_in_source_order() {
    let cfg = Config {
        sort: SortConfig {
            array_of_tables: vec![rule("$.items")],
        },
        ..Config::default()
    };

    let input = "\
[[items]]
tags = [\"first\"]
name = \"alpha\"

[[items]]
name = \"beta\"

[[items]]
meta = { x = 1 }
name = \"gamma\"

[[items]]
name = \"aardvark\"
";
    let expected = "\
[[items]]
name = \"aardvark\"

[[items]]
name = \"beta\"

[[items]]
tags = [\"first\"]
name = \"alpha\"

[[items]]
meta = { x = 1 }
name = \"gamma\"
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn sorts_dotted_first_key_and_composes_with_sort_tables() {
    let cfg = Config {
        sort_tables: true,
        sort: SortConfig {
            array_of_tables: vec![rule("$.items")],
        },
        ..Config::default()
    };

    let input = "\
[z]
k = 1

[[items]]
meta.name = \"beta\"

[[items]]
meta.name = \"alpha\"

[a]
k = 2
";
    let expected = "\
[a]
k = 2

[[items]]
meta.name = \"alpha\"

[[items]]
meta.name = \"beta\"

[z]
k = 1
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn cli_files_glob_matching_negation_precedence_and_errors() {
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
                "toml-fmt-aot-sort-test-{}-{}-{name}",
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

    let run = |xdg: &Path, cwd: &Path, args: &[&str]| {
        let mut cmd = Command::new(BIN);
        cmd.env("XDG_CONFIG_HOME", xdg)
            .env("HOME", xdg)
            .current_dir(cwd)
            .args(args);
        cmd.output().unwrap()
    };

    let dir = TempDir::new("globs");
    let xdg = TempDir::new("globs-xdg");

    dir.write(
        ".config/toml-fmt.toml",
        r#"
# Rule 1: special.toml descends
[[sort.array_of_tables]]
files = ["special.toml"]
path = "$.items"
order = "descending"

# Rule 2: packages/**/manifest.toml ascends (except excluded.toml / packages/skip/**)
[[sort.array_of_tables]]
files = ["**/manifest.toml", "!packages/skip/**", "!skip.toml"]
path = "$.items"
order = "ascending"
method = "version_sort"

# Rule 3: basename pattern without `/`
[[sort.array_of_tables]]
files = ["base.toml", "!base.toml"]
path = "$.items"
"#,
    );

    let sample = "\
[[items]]
name = \"item10\"

[[items]]
name = \"item2\"

[[items]]
name = \"item1\"
";
    let special = dir.write("special.toml", sample);
    let root_manifest = dir.write("manifest.toml", sample);
    let nested_manifest = dir.write("packages/app/manifest.toml", sample);
    let skipped_dir = dir.write("packages/skip/manifest.toml", sample);
    let skipped_base = dir.write("base.toml", sample);

    // special.toml hits Rule 1 (descending, default lexicographic -> item2, item10, item1)
    let out = run(xdg.path(), dir.path(), &[special.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "[[items]]\nname = \"item2\"\n\n[[items]]\nname = \"item10\"\n\n[[items]]\nname = \"item1\"\n"
    );

    // root manifest.toml hits Rule 2 (`**/manifest.toml` matches zero dirs, version_sort asc)
    let out = run(xdg.path(), dir.path(), &[root_manifest.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "[[items]]\nname = \"item1\"\n\n[[items]]\nname = \"item2\"\n\n[[items]]\nname = \"item10\"\n"
    );

    // packages/app/manifest.toml hits Rule 2
    let out = run(xdg.path(), dir.path(), &[nested_manifest.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "[[items]]\nname = \"item1\"\n\n[[items]]\nname = \"item2\"\n\n[[items]]\nname = \"item10\"\n"
    );

    // packages/skip/manifest.toml excluded by !packages/skip/**
    let out = run(xdg.path(), dir.path(), &[skipped_dir.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), sample);

    // base.toml negated by !base.toml
    let out = run(xdg.path(), dir.path(), &[skipped_base.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), sample);

    // Stdin does NOT match rules with non-empty `files`
    let mut child = Command::new(BIN)
        .env("XDG_CONFIG_HOME", xdg.path())
        .env("HOME", xdg.path())
        .current_dir(dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(sample.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), sample);

    // Invalid rule config exits 3 with `toml-fmt:` prefix
    let bad_cfg = dir.write(
        "bad.toml",
        "[[sort.array_of_tables]]\npath = \"not-a-jsonpath\"\n",
    );
    let out = run(
        xdg.path(),
        dir.path(),
        &[
            "--config",
            bad_cfg.to_str().unwrap(),
            special.to_str().unwrap(),
        ],
    );
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.starts_with("toml-fmt:"), "got stderr: {stderr:?}");
}
