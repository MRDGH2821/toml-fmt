mod common;

use common::{assert_ok_stdout, fmt_with, run_with_stdin};
use toml_fmt::config::parse_config_str;
use toml_fmt::{CollapseConfig, Config, ExpandConfig, PartialConfig, TomlVersion};

fn depth_cfg(depth: usize) -> Config {
    Config {
        expand: ExpandConfig {
            table_depth: Some(depth),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(depth),
            ..CollapseConfig::default()
        },
        ..Config::default()
    }
}

#[test]
fn reshape_config_defaults_match_spec() {
    let cfg = Config::default();
    assert_eq!(cfg.expand.table_depth, None);
    assert!(cfg.expand.tables.is_empty());
    assert!(!cfg.expand.inline_tables);
    assert!(!cfg.expand.empty_inline_tables);
    assert!(cfg.expand.nested_inline_tables);
    assert!(!cfg.expand.explicit_inline_tables);
    assert_eq!(cfg.collapse.table_depth, None);
    assert!(cfg.collapse.tables.is_empty());
    assert!(!cfg.collapse.arrays_of_tables);
    assert!(cfg.collapse.empty_tables);
    assert!(!cfg.collapse.skip_on_max_line_length);
    assert!(!cfg.collapse.commented_only_tables);
}

#[test]
fn parses_and_merges_reshape_config_fields() {
    let parsed = parse_config_str(
        r#"
[expand]
table_depth = 0
inline_tables = true
empty_inline_tables = true
nested_inline_tables = false
explicit_inline_tables = true

[collapse]
table_depth = 2
arrays_of_tables = true
empty_tables = false
skip_on_max_line_length = true
commented_only_tables = true
"#,
        None,
    )
    .unwrap();

    let mut base = PartialConfig::default();
    base.merge_from(&parsed);
    let mut cfg = Config::default();
    base.apply_to(&mut cfg);

    assert_eq!(cfg.expand.table_depth, Some(0));
    assert!(cfg.expand.inline_tables);
    assert!(cfg.expand.empty_inline_tables);
    assert!(!cfg.expand.nested_inline_tables);
    assert!(cfg.expand.explicit_inline_tables);
    assert_eq!(cfg.collapse.table_depth, Some(2));
    assert!(cfg.collapse.arrays_of_tables);
    assert!(!cfg.collapse.empty_tables);
    assert!(cfg.collapse.skip_on_max_line_length);
    assert!(cfg.collapse.commented_only_tables);
}

#[test]
fn rejects_invalid_reshape_config_values() {
    let cases = [
        ("[expand]\ntable_depth = -1\n", "expand.table_depth"),
        ("[expand]\ntable_depth = \"2\"\n", "expand.table_depth"),
        ("[expand]\ntables = [\"a.b\"]\n", "expand.tables"),
        (
            "[expand]\ninline_tables = \"yes\"\n",
            "expand.inline_tables",
        ),
        (
            "[expand]\nempty_inline_tables = 1\n",
            "expand.empty_inline_tables",
        ),
        (
            "[expand]\nnested_inline_tables = []\n",
            "expand.nested_inline_tables",
        ),
        (
            "[expand]\nexplicit_inline_tables = \"true\"\n",
            "expand.explicit_inline_tables",
        ),
        (
            "[default.expand]\ntables = [\"a.b\"]\n",
            "default.expand.tables",
        ),
        ("[collapse]\ntable_depth = -1\n", "collapse.table_depth"),
        ("[collapse]\ntables = [\"a.b\"]\n", "collapse.tables"),
        (
            "[override.\"a.toml\".expand]\ntables = \"a.b\"\n",
            "override.\"a.toml\".expand.tables",
        ),
        (
            "[override.\"a.toml\".expand]\ntables = [1]\n",
            "override.\"a.toml\".expand.tables",
        ),
        (
            "[override.\"a.toml\".expand]\ntables = [\"\"]\n",
            "override.\"a.toml\".expand.tables",
        ),
        (
            "[override.\"a.toml\".expand]\ntables = [\"a..b\"]\n",
            "override.\"a.toml\".expand.tables",
        ),
        (
            "[override.\"a.toml\".collapse]\ntables = [\"a.\"]\n",
            "override.\"a.toml\".collapse.tables",
        ),
        (
            "[collapse]\narrays_of_tables = \"yes\"\n",
            "collapse.arrays_of_tables",
        ),
        ("[collapse]\nempty_tables = 1\n", "collapse.empty_tables"),
        (
            "[collapse]\nskip_on_max_line_length = \"true\"\n",
            "collapse.skip_on_max_line_length",
        ),
        (
            "[collapse]\ncommented_only_tables = []\n",
            "collapse.commented_only_tables",
        ),
        (
            "[expand]\ntable_depth = 2\n[collapse]\ntable_depth = 1\n",
            "expand.table_depth",
        ),
    ];

    for (input, key) in cases {
        let err = parse_config_str(input, None)
            .expect_err(&format!("expected error for config: {input:?}"));
        assert!(
            err.to_string().contains(key),
            "expected error mentioning {key} for {input:?}, got: {err}"
        );
    }
}

#[test]
fn expand_only_collapse_only_and_preserve_band_modes() {
    let input = "\
a.x = 1
b.c.y = 2

[p]
k = 1

[p.q]
m = 2

[p.q.r]
n = 3
";

    // Expand-only (expand.table_depth = 1, collapse.table_depth = None):
    // expands depth 1 (`a.x`, `b.c.y` -> `[a]`, `[b]`), never collapses `[p.q]` or `[p.q.r]`.
    let expand_only = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        ..Config::default()
    };
    let eo_out = fmt_with(input, &expand_only);
    assert!(eo_out.contains("[a]\nx = 1"), "got:\n{eo_out}");
    assert!(eo_out.contains("[b]\nc.y = 2"), "got:\n{eo_out}");
    assert!(eo_out.contains("[p.q]\nm = 2"), "got:\n{eo_out}");
    assert!(eo_out.contains("[p.q.r]\nn = 3"), "got:\n{eo_out}");

    // Collapse-only (expand.table_depth = None, collapse.table_depth = 1):
    // leaves root dotted keys `a.x` and `b.c.y` untouched, collapses `[p.q]` and `[p.q.r]` into `[p]`.
    let collapse_only = Config {
        collapse: CollapseConfig {
            table_depth: Some(1),
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let co_out = fmt_with(input, &collapse_only);
    assert!(co_out.contains("a.x = 1"), "got:\n{co_out}");
    assert!(co_out.contains("b.c.y = 2"), "got:\n{co_out}");
    assert!(
        co_out.contains("[p]\nk = 1\nq.m = 2\nq.r.n = 3"),
        "got:\n{co_out}"
    );

    // Preserve-band (expand.table_depth = 1, collapse.table_depth = 2):
    // expands depth 1 (`a.x` -> `[a]`, `b.c.y` -> `[b] c.y`),
    // preserves depth 2 (`[p.q]` stays header, `c.y` inside `[b]` stays dotted),
    // collapses depth 3+ (`[p.q.r]` -> `r.n = 3` inside `[p.q]`).
    let band = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(2),
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let band_out = fmt_with(input, &band);
    assert!(band_out.contains("[a]\nx = 1"), "got:\n{band_out}");
    assert!(band_out.contains("[b]\nc.y = 2"), "got:\n{band_out}");
    assert!(
        band_out.contains("[p.q]\nm = 2\nr.n = 3"),
        "got:\n{band_out}"
    );
}

#[test]
fn unset_table_depth_preserves_source_shape() {
    let input = "\
a.b.c = 1

[x]
k = 1
sub.v = 2

[x.y.z]
deep = true
";
    assert_eq!(fmt_with(input, &Config::default()), input);
}

#[test]
fn collapses_tables_deeper_than_table_depth_into_dotted_keys() {
    let cfg = depth_cfg(1);
    let input = "\
[server]
host = \"localhost\"

[server.tls]
enabled = true
cert = \"cert.pem\"
";
    let expected = "\
[server]
host = \"localhost\"
tls.enabled = true
tls.cert = \"cert.pem\"
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn collapses_all_tables_to_root_when_table_depth_is_zero() {
    let cfg = depth_cfg(0);
    let input = "\
[a]
x = 1

[a.b]
y = 2
";
    let expected = "\
a.x = 1
a.b.y = 2
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn collapses_deep_hierarchy_deepest_first_into_nearest_ancestor_within_depth() {
    let cfg = depth_cfg(1);
    let input = "\
[a]
top = true

[a.b.c]
leaf = 1
other = 2
";
    let expected = "\
[a]
top = true
b.c.leaf = 1
b.c.other = 2
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn migrates_header_comments_onto_first_collapsed_dotted_key() {
    let cfg = depth_cfg(1);
    let input = "\
[a]
x = 1

# Database settings
# Production pool
[a.db]
# Localhost for dev
host = \"localhost\"
port = 5432
";
    let expected = "\
[a]
x = 1
# Database settings
# Production pool
# Localhost for dev
db.host = \"localhost\"
db.port = 5432
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn migrates_header_comment_when_collapsing_through_empty_intermediate_table() {
    let cfg = depth_cfg(1);
    let input = "\
[a]
x = 1

# Outer comment
[a.b]

# Inner comment
[a.b.c]
leaf = 42
";
    let expected = "\
[a]
x = 1
# Outer comment
# Inner comment
b.c.leaf = 42
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn expands_dotted_keys_within_table_depth_into_headers() {
    let input = "a.b.c.x = 1\na.b.c.y = 2\n";

    let d1 = depth_cfg(1);
    assert_eq!(fmt_with(input, &d1), "[a]\nb.c.x = 1\nb.c.y = 2\n");

    let d2 = depth_cfg(2);
    assert_eq!(fmt_with(input, &d2), "[a.b]\nc.x = 1\nc.y = 2\n");

    let d3 = depth_cfg(3);
    assert_eq!(fmt_with(input, &d3), "[a.b.c]\nx = 1\ny = 2\n");
}

#[test]
fn expands_dotted_keys_inside_existing_table_keeping_direct_keys() {
    let cfg = depth_cfg(2);
    let input = "\
[a]
direct = 1
# Sub comment
b.x = 2
b.y = 3
";
    let expected = "\
[a]
direct = 1

# Sub comment
[a.b]
x = 2
y = 3
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn expands_dotted_keys_without_emitting_empty_parent_header() {
    let cfg = depth_cfg(2);
    let input = "\
[a]
b.x = 1
b.y = 2
";
    let expected = "\
[a.b]
x = 1
y = 2
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn table_expansion_leaves_inline_tables_inline_by_default() {
    let cfg = depth_cfg(3);
    let input = "a.inline = { x = 1, y = 2 }\n";
    let expected = "\
[a]
inline = { x = 1, y = 2 }
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

fn inline_expand_cfg(depth: usize) -> Config {
    Config {
        expand: ExpandConfig {
            table_depth: Some(depth),
            inline_tables: true,
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(depth),
            ..CollapseConfig::default()
        },
        ..Config::default()
    }
}

#[test]
fn expands_and_collapses_simultaneously_to_target_depth() {
    let cfg = depth_cfg(1);
    let input = "\
a.x = 1

[b.c]
y = 2
";
    let expected = "\
[a]
x = 1

[b]
c.y = 2
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn expand_and_collapse_tables_nearest_ancestor_and_tie_win() {
    let expand_cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            tables: vec!["a.b".to_owned()],
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let input = "\
[a]
k = 1

[a.b]
x = 1

[a.b.c]
y = 2

[a.other]
z = 3
";
    let expected = "\
[a]
k = 1
other.z = 3

[a.b]
x = 1

[a.b.c]
y = 2
";
    assert_eq!(fmt_with(input, &expand_cfg), expected);

    // Nearest ancestor wins: collapse.tables = ["a.b"] beats expand.tables = ["a"]
    let nested_cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            tables: vec!["a".to_owned()],
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            tables: vec!["a.b".to_owned()],
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let nested_input = "\
[a]
k = 1

[a.b]
x = 1

[a.b.c]
y = 2
";
    let nested_expected = "\
[a]
k = 1
b.x = 1
b.c.y = 2
";
    assert_eq!(fmt_with(nested_input, &nested_cfg), nested_expected);

    // Same-depth tie: collapse.tables wins over expand.tables
    let tie_cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(2),
            tables: vec!["a.b".to_owned()],
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(2),
            tables: vec!["a.b".to_owned()],
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let tie_input = "\
[a]
k = 1

[a.b]
x = 1
";
    assert_eq!(fmt_with(tie_input, &tie_cfg), "[a]\nk = 1\nb.x = 1\n");
}

#[test]
fn overrides_parse_quoted_toml_key_paths_distinguishing_dots() {
    let cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            tables: vec!["a.\"b.c\"".to_owned()],
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let input = "\
[a]
top = 1

[a.\"b.c\"]
quoted = true

[a.b.c]
dotted = true
";
    let expected = "\
[a]
top = 1
b.c.dotted = true

[a.\"b.c\"]
quoted = true
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn overrides_work_without_table_depth_leaving_other_tables_unchanged() {
    let cfg = Config {
        collapse: CollapseConfig {
            tables: vec!["a.b".to_owned()],
            ..CollapseConfig::default()
        },
        expand: ExpandConfig {
            tables: vec!["x.y".to_owned()],
            ..ExpandConfig::default()
        },
        ..Config::default()
    };
    let input = "\
x.y.k = 1

[a]
top = 1

[a.b]
v = 2

[keep.sub]
stay = true
";
    let expected = "\
[x.y]
k = 1

[a]
top = 1
b.v = 2

[keep.sub]
stay = true
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn expand_override_reaches_nested_dotted_key_when_parent_collapses() {
    let cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(0),
            tables: vec!["a.b".to_owned()],
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(0),
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let input = "a.b.x = 1\n";
    assert_eq!(fmt_with(input, &cfg), "[a.b]\nx = 1\n");

    let mixed_input = "a.z = 0\na.b.x = 1\n";
    let mixed_out = fmt_with(mixed_input, &cfg);
    assert!(
        mixed_out.contains("[a.b]\nx = 1"),
        "expected expanded [a.b], got:\n{mixed_out}"
    );
    assert!(
        mixed_out.contains("z = 0"),
        "expected z = 0 preserved, got:\n{mixed_out}"
    );
}

#[test]
fn empty_parent_with_child_tables_is_never_collapsed() {
    let cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(0),
            tables: vec!["a.b".to_owned()],
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(0),
            empty_tables: true,
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let input = "\
[a]

[a.b]
x = 1
";
    let out = fmt_with(input, &cfg);
    assert!(
        !out.contains("a = {}"),
        "empty parent collapsed into {{}}:\n{out}"
    );
    assert!(out.contains("[a.b]\nx = 1"), "child lost:\n{out}");
}

#[test]
fn repeated_parent_headers_are_always_skipped() {
    let cfg = depth_cfg(1);
    let input = "\
[[items]]
name = \"one\"

[items.meta]
k = \"v\"

[[items]]
name = \"two\"

[items.meta]
k = \"w\"
";
    let expected = "\
[[items]]
name = \"one\"

[items.meta]
k = \"v\"

[[items]]
name = \"two\"

[items.meta]
k = \"w\"
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn collapse_empty_tables_option_controls_empty_leaf_tables() {
    let input = "\
[a]
x = 1

# Empty section
[a.empty]
";
    let on = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            empty_tables: true,
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    assert_eq!(
        fmt_with(input, &on),
        "[a]\nx = 1\n# Empty section\nempty = {}\n"
    );

    let off = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            empty_tables: false,
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    assert_eq!(fmt_with(input, &off), input);
}

#[test]
fn collapse_arrays_of_tables_option_and_v1_0_0_compat() {
    let input = "\
[a]
x = 1

# Items list
[[a.items]]
name = \"one\"
val = 1

[[a.items]]
name = \"two\"
val = 2
";
    let off = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            arrays_of_tables: false,
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    assert_eq!(fmt_with(input, &off), input);

    let on = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            arrays_of_tables: true,
            ..CollapseConfig::default()
        },
        max_line_length: toml_fmt::MaxLineLength::Columns(80),
        ..Config::default()
    };
    let out = fmt_with(input, &on);
    assert_eq!(
        out,
        "\
[a]
x = 1
# Items list
items = [{ name = \"one\", val = 1 }, { name = \"two\", val = 2 }]
"
    );

    // TOML v1.0.0: never emit multiline inline tables or trailing commas in inline tables
    let v100 = Config {
        toml_version: TomlVersion::V1_0_0,
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            arrays_of_tables: true,
            ..CollapseConfig::default()
        },
        max_line_length: toml_fmt::MaxLineLength::Columns(24),
        ..Config::default()
    };
    let v100_out = fmt_with(input, &v100);
    assert!(
        !v100_out.contains(", }"),
        "trailing comma in v1.0.0:\n{v100_out}"
    );
    assert!(
        !v100_out.contains(",}"),
        "trailing comma in v1.0.0:\n{v100_out}"
    );
    assert!(
        !v100_out.contains("{\n"),
        "multiline inline table in v1.0.0:\n{v100_out}"
    );
}

#[test]
fn skip_collapse_on_line_width_skips_tables_exceeding_limit() {
    let input = "\
[server]
host = \"localhost\"

[server.tls]
certificate_path = \"/etc/ssl/certs/very/long/path.pem\"

[server.short]
ok = true
";
    let skip_cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            skip_on_max_line_length: true,
            ..CollapseConfig::default()
        },
        max_line_length: toml_fmt::MaxLineLength::Columns(40),
        ..Config::default()
    };
    let expected = "\
[server]
host = \"localhost\"
short.ok = true

[server.tls]
certificate_path = \"/etc/ssl/certs/very/long/path.pem\"
";
    assert_eq!(fmt_with(input, &skip_cfg), expected);

    let force_cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            skip_on_max_line_length: false,
            ..CollapseConfig::default()
        },
        max_line_length: toml_fmt::MaxLineLength::Columns(40),
        ..Config::default()
    };
    let forced = fmt_with(input, &force_cfg);
    assert!(
        forced.contains("tls.certificate_path = \"/etc/ssl/certs/very/long/path.pem\""),
        "expected collapse when collapse.skip_on_max_line_length = false, got:\n{forced}"
    );

    // max_line_length = "off" disables collapse.skip_on_max_line_length
    let off_cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            skip_on_max_line_length: true,
            ..CollapseConfig::default()
        },
        max_line_length: toml_fmt::MaxLineLength::Off,
        ..Config::default()
    };
    let off_out = fmt_with(input, &off_cfg);
    assert!(
        off_out.contains("tls.certificate_path = \"/etc/ssl/certs/very/long/path.pem\""),
        "expected collapse when max_line_length = \"off\", got:\n{off_out}"
    );
}

#[test]
fn collapse_commented_only_tables_option() {
    let input = "\
[a]
x = 1

[a.optional]
# enabled = true
# retries = 3

[a.next]
y = 2
";
    let default_cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            commented_only_tables: false,
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let kept = fmt_with(input, &default_cfg);
    assert!(
        kept.contains("[a.optional]\n# enabled = true\n# retries = 3"),
        "expected commented-only [a.optional] preserved:\n{kept}"
    );
    assert!(
        kept.contains("next.y = 2"),
        "expected normal [a.next] collapsed:\n{kept}"
    );

    let collapse_cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            commented_only_tables: true,
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let out = fmt_with(input, &collapse_cfg);
    assert!(
        out.contains("optional = {}"),
        "expected optional = {{}}:\n{out}"
    );
    assert!(
        out.contains("# enabled = true") && out.contains("# retries = 3"),
        "expected comments preserved:\n{out}"
    );

    // Also test commented-only table at EOF
    let eof_input = "\
[a]
x = 1

[a.future]
# flag = false
";
    assert_eq!(fmt_with(eof_input, &default_cfg), eof_input);
    let eof_out = fmt_with(eof_input, &collapse_cfg);
    assert!(
        eof_out.contains("future = {}"),
        "expected future = {{}}:\n{eof_out}"
    );
    assert!(
        eof_out.contains("# flag = false"),
        "expected comment preserved:\n{eof_out}"
    );
}

#[test]
fn commented_only_body_comment_is_not_stolen_by_following_collapsed_header() {
    let input = "\
[a]
x = 1

[a.optional]
# enabled = true

# Header for next
[a.next]
y = 2
";
    let cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            commented_only_tables: false,
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let out = fmt_with(input, &cfg);
    assert!(
        out.contains("[a.optional]\n# enabled = true"),
        "body comment should stay under [a.optional]:\n{out}"
    );
    assert!(
        out.contains("# Header for next\nnext.y = 2"),
        "next header comment should migrate onto next.y:\n{out}"
    );
}

#[test]
fn cli_table_reshape_flags_and_overrides_work_end_to_end() {
    // --table-depth and --expand-tables / --collapse-tables (including quoted comma key)
    let input = "\
[a]
k = 1

[a.b]
x = 1

[a.\"c,d\"]
y = 2

[a.e]
z = 3
";
    let out = run_with_stdin(
        &[
            "--expand-table-depth",
            "1",
            "--collapse-table-depth",
            "1",
            "--expand-tables",
            "a.b,a.\"c,d\"",
        ],
        input,
    );
    assert_ok_stdout(
        &out,
        "\
[a]
k = 1
e.z = 3

[a.b]
x = 1

[a.\"c,d\"]
y = 2
",
    );

    // Edge-case CLI flags
    let edge_input = "\
[a]
x = 1

[a.empty]

[[a.items]]
name = \"one\"
";
    let edge_out = run_with_stdin(
        &[
            "--expand-table-depth",
            "1",
            "--collapse-table-depth",
            "1",
            "--collapse-empty-tables=false",
            "--collapse-arrays-of-tables",
        ],
        edge_input,
    );
    assert_eq!(
        edge_out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&edge_out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&edge_out.stdout),
        "\
[a]
x = 1
items = [{ name = \"one\" }]

[a.empty]
"
    );

    // Invalid key path exits 2 with toml-fmt: prefix
    let bad = run_with_stdin(&["--expand-tables", "a..b"], "a = 1\n");
    assert_eq!(bad.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&bad.stderr).starts_with("toml-fmt:"));
}

#[test]
fn collapse_arrays_of_tables_preserves_comments_between_elements() {
    let input = "\
[a]
x = 1

# First
[[a.items]]
name = \"one\"

# Second
[[a.items]]
name = \"two\"
";
    let cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            arrays_of_tables: true,
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let out = fmt_with(input, &cfg);
    assert!(
        out.contains("# First") && out.contains("# Second"),
        "expected both element comments preserved:\n{out}"
    );
    assert!(
        out.contains("name = \"one\"") && out.contains("name = \"two\""),
        "expected both elements preserved:\n{out}"
    );
}

#[test]
fn cli_nearest_ancestor_tie_breaking_and_table_depth_precedence() {
    // --collapse-tables a --expand-tables a.b must keep [a.b] expanded (deeper match wins).
    let input = "\
[a]
k = 1

[a.b]
x = 1

[a.c]
y = 2
";
    let out = run_with_stdin(&["--collapse-tables", "a", "--expand-tables", "a.b"], input);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "\
[a]
k = 1
c.y = 2

[a.b]
x = 1
"
    );

    // Same-depth tie on CLI still favors --collapse-tables.
    let tie_out = run_with_stdin(
        &["--collapse-tables", "a.b", "--expand-tables", "a.b"],
        "[a]\nk = 1\n\n[a.b]\nx = 1\n",
    );
    assert_eq!(tie_out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&tie_out.stdout),
        "[a]\nk = 1\nb.x = 1\n"
    );

    // Explicit CLI --expand-table-depth / --collapse-table-depth override directive lists.
    let dir_override_input = "\
# toml-fmt: collapse.tables = [\"a.b\"], expand.tables = [\"a.c\"]

[a]
k = 1

[a.b]
x = 1

[a.c]
y = 2
";
    let d2_out = run_with_stdin(
        &["--expand-table-depth", "2", "--collapse-table-depth", "2"],
        dir_override_input,
    );
    assert_eq!(d2_out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&d2_out.stdout), dir_override_input);

    let d1_out = run_with_stdin(
        &["--expand-table-depth", "1", "--collapse-table-depth", "1"],
        dir_override_input,
    );
    assert_eq!(d1_out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&d1_out.stdout),
        "\
# toml-fmt: collapse.tables = [\"a.b\"], expand.tables = [\"a.c\"]

[a]
k = 1
b.x = 1
c.y = 2
"
    );

    // Explicit CLI --collapse-tables / --expand-tables override directive depth.
    let list_beats_depth = "\
# toml-fmt: expand.table_depth = 1, collapse.table_depth = 1

[a]
k = 1

[a.b]
x = 1

[a.c]
y = 2
";
    let list_out = run_with_stdin(&["--expand-tables", "a.b"], list_beats_depth);
    assert_eq!(list_out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&list_out.stdout),
        "\
# toml-fmt: expand.table_depth = 1, collapse.table_depth = 1

[a]
k = 1
c.y = 2

[a.b]
x = 1
"
    );
}

#[test]
fn skip_collapse_on_line_width_measures_full_collapsed_prefix_and_quote_removal() {
    // Full dotted key relative to target ancestor `[root]` is `alpha.beta.gamma.k = "v"` (22 chars).
    // Measuring only `gamma.k = "v"` (13 chars) would wrongly collapse `[root.alpha.beta.gamma]`.
    let input = "\
[root]
top = 1

[root.alpha.beta.gamma]
k = \"v\"
";
    let cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            skip_on_max_line_length: true,
            ..CollapseConfig::default()
        },
        max_line_length: toml_fmt::MaxLineLength::Columns(20),
        ..Config::default()
    };
    let out = fmt_with(input, &cfg);
    assert_eq!(out, input);

    // Combined with quote.keys = "remove": unquoting `"longkey"` to `longkey` happens BEFORE
    // reshape measures width, so run 1 already collapses and equals run 2.
    let quote_input = "\
[a]
x = 1

[a.\"sub\"]
\"longkey\" = \"123456\"
";
    // `sub.longkey = "123456"` is 22 chars; quoted `"sub"."longkey" = "123456"` is 26 chars.
    let quote_cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            skip_on_max_line_length: true,
            ..CollapseConfig::default()
        },
        max_line_length: toml_fmt::MaxLineLength::Columns(23),
        quote: toml_fmt::QuoteConfig {
            keys: toml_fmt::KeyQuote::Remove,
            style: toml_fmt::QuoteStyle::Preserve,
        },
        ..Config::default()
    };
    let quote_out = fmt_with(quote_input, &quote_cfg);
    assert_eq!(
        quote_out,
        "\
[a]
x = 1
sub.longkey = \"123456\"
"
    );
}

#[test]
fn disabled_entry_blocks_collapse_of_containing_table() {
    let cfg = depth_cfg(0);
    let input = "\
[a]
k = 1
# toml-fmt: disable = [\"collapse.table_depth\"]
raw  =  2

[b]
k = 3
";
    let expected = "\
b.k = 3

[a]
k = 1
# toml-fmt: disable = [\"collapse.table_depth\"]
raw  =  2
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn disabled_entry_blocks_dotted_expansion() {
    let cfg = depth_cfg(2);
    let input = "\
a.b = 1
# toml-fmt: disable = [\"expand.table_depth\"]
a.c  =  2
";
    assert_eq!(fmt_with(input, &cfg), input);
}

#[test]
fn document_disabled_collapse_arrays_of_tables_is_not_collapsed() {
    let cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(0),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(0),
            arrays_of_tables: true,
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let input = "\
# toml-fmt: disable-file = [\"collapse.arrays_of_tables\"]

[[items]]
name = \"b\"

[[items]]
name = \"a\"
";
    assert_eq!(fmt_with(input, &cfg), input);
}

#[test]
fn disabled_aot_element_blocks_group_collapse() {
    let cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(0),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(0),
            arrays_of_tables: true,
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let input = "\
[[items]]
name = \"b\"
# toml-fmt: disable = [\"collapse.arrays_of_tables\"]
[[items]]
name = \"a\"
";
    let expected = "\
[[items]]
name = \"b\"

# toml-fmt: disable = [\"collapse.arrays_of_tables\"]
[[items]]
name = \"a\"
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn document_disabled_table_depth_ignores_cli_table_depth() {
    let cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(0),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(0),
            ..CollapseConfig::default()
        },
        cli_overrides: PartialConfig {
            expand_table_depth: Some(0),
            collapse_table_depth: Some(0),
            ..PartialConfig::default()
        },
        ..Config::default()
    };
    let input = "\
# toml-fmt: disable-file = [\"collapse.table_depth\"]

[a.b]
x = 1
";
    assert_eq!(fmt_with(input, &cfg), input);
}

#[test]
fn document_disabled_explicit_table_lists_ignore_cli_and_config() {
    let collapse_cfg = Config {
        collapse: CollapseConfig {
            tables: vec!["a.b".to_owned()],
            ..CollapseConfig::default()
        },
        cli_overrides: PartialConfig {
            collapse_tables: Some(vec!["a.b".to_owned()]),
            ..PartialConfig::default()
        },
        ..Config::default()
    };
    let collapse_input = "\
# toml-fmt: disable-file = [\"collapse.tables\"]

[a.b]
x = 1
";
    assert_eq!(fmt_with(collapse_input, &collapse_cfg), collapse_input);

    let expand_cfg = Config {
        expand: ExpandConfig {
            tables: vec!["a.b".to_owned()],
            ..ExpandConfig::default()
        },
        cli_overrides: PartialConfig {
            expand_tables: Some(vec!["a.b".to_owned()]),
            ..PartialConfig::default()
        },
        ..Config::default()
    };
    let expand_input = "\
# toml-fmt: disable-file = [\"expand.tables\"]

a.b = 1
";
    assert_eq!(fmt_with(expand_input, &expand_cfg), expand_input);
}

#[test]
fn rust_toml_inline_table_expands_only_when_opted_in() {
    let input = "\
[tools]
rust = { components = [\"clippy\", \"rustfmt\"], mr_boxington = true, version = \"1.101.0\" }
";
    let default_off = depth_cfg(2);
    assert_eq!(
        fmt_with(input, &default_off),
        "\
[tools]
rust = {
  components = [\"clippy\", \"rustfmt\"],
  mr_boxington = true,
  version = \"1.101.0\",
}
"
    );

    let enabled = inline_expand_cfg(2);
    assert_eq!(
        fmt_with(input, &enabled),
        "\
[tools.rust]
components = [\"clippy\", \"rustfmt\"]
mr_boxington = true
version = \"1.101.0\"
"
    );
}

#[test]
fn empty_inline_tables_expand_only_when_enabled() {
    let input = "\
[tools]
keep = 1
empty = {}
";
    let without_empty = inline_expand_cfg(2);
    assert_eq!(
        fmt_with(input, &without_empty),
        "\
[tools]
keep = 1
empty = {}
"
    );

    let mut with_empty = inline_expand_cfg(2);
    with_empty.expand.empty_inline_tables = true;
    assert_eq!(
        fmt_with(input, &with_empty),
        "\
[tools]
keep = 1

[tools.empty]
"
    );

    // `pkg.empty` is deeper than both depths, so the empty table stays `{}`.
    let nested_empty = "pkg = { empty = {} }\n";
    let shallow = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            inline_tables: true,
            empty_inline_tables: true,
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            empty_tables: true,
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    assert_eq!(
        fmt_with(nested_empty, &shallow),
        "\
[pkg]
empty = {}
"
    );

    // A descendant `expand.tables` path makes `tools.empty` eligible, but the
    // empty header is deeper than `collapse.table_depth`. `collapse.empty_tables`
    // folds that header back to `{}`.
    let descendant = Config {
        expand: ExpandConfig {
            tables: vec!["tools.empty.child".to_owned()],
            inline_tables: true,
            empty_inline_tables: true,
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            empty_tables: true,
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    assert_eq!(fmt_with(input, &descendant), input);

    let mut keep_header = descendant.clone();
    keep_header.collapse.empty_tables = false;
    assert_eq!(
        fmt_with(input, &keep_header),
        "\
[tools]
keep = 1

[tools.empty]
"
    );

    // An exact `expand.tables` match wins over collapse depth, so the empty
    // header stays even when `collapse.empty_tables` is true.
    let listed = Config {
        expand: ExpandConfig {
            tables: vec!["tools.empty".to_owned()],
            inline_tables: true,
            empty_inline_tables: true,
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            empty_tables: true,
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    assert_eq!(
        fmt_with(input, &listed),
        "\
[tools]
keep = 1

[tools.empty]
"
    );
}

#[test]
fn nested_inline_tables_recurse_only_when_enabled() {
    let input = "a = { b = { c = 1 } }\n";
    let nested = inline_expand_cfg(3);
    assert_eq!(
        fmt_with(input, &nested),
        "\
[a]

[a.b]
c = 1
"
    );

    let mut outer_only = inline_expand_cfg(3);
    outer_only.expand.nested_inline_tables = false;
    assert_eq!(
        fmt_with(input, &outer_only),
        "\
[a]
b = { c = 1 }
"
    );

    let header_child = "\
[tools]
rust = { version = \"1.101.0\" }
";
    let mut nested_off = inline_expand_cfg(2);
    nested_off.expand.nested_inline_tables = false;
    assert_eq!(fmt_with(header_child, &nested_off), header_child);
}

#[test]
fn explicit_expand_tables_need_explicit_inline_tables_when_inline_expansion_is_off() {
    let input = "\
[tools]
rust = { version = \"1.101.0\" }
node = { version = \"20\" }
";
    let listed = Config {
        expand: ExpandConfig {
            tables: vec!["tools.rust".to_owned()],
            ..ExpandConfig::default()
        },
        ..Config::default()
    };
    assert_eq!(fmt_with(input, &listed), input);

    let mut explicit = listed.clone();
    explicit.expand.explicit_inline_tables = true;
    assert_eq!(
        fmt_with(input, &explicit),
        "\
[tools]
node = { version = \"20\" }

[tools.rust]
version = \"1.101.0\"
"
    );
}

#[test]
fn inline_tables_inside_arrays_stay_inline_and_expanded_headers_follow_direct_keys() {
    let cfg = inline_expand_cfg(2);
    let array_input = "items = [{ a = 1 }]\n";
    assert_eq!(fmt_with(array_input, &cfg), array_input);

    let keyed = "\
[tools]
nodejs = \"20\"
rust = { version = \"1.101.0\" }
python = \"3.12\"
";
    assert_eq!(
        fmt_with(keyed, &cfg),
        "\
[tools]
nodejs = \"20\"
python = \"3.12\"

[tools.rust]
version = \"1.101.0\"
"
    );

    let commented = "\
[tools]
# rust toolchain
rust = { version = \"1.101.0\" }
";
    assert_eq!(
        fmt_with(commented, &cfg),
        "\
# rust toolchain
[tools.rust]
version = \"1.101.0\"
"
    );
}

#[test]
fn cli_inline_table_flags_expand_and_can_disable_nesting() {
    let input = "\
[tools]
rust = { version = \"1.101.0\" }
";
    let out = run_with_stdin(
        &[
            "--expand-table-depth",
            "2",
            "--collapse-table-depth",
            "2",
            "--expand-inline-tables",
        ],
        input,
    );
    assert_ok_stdout(
        &out,
        "\
[tools.rust]
version = \"1.101.0\"
",
    );

    let nested = run_with_stdin(
        &[
            "--expand-table-depth",
            "3",
            "--collapse-table-depth",
            "3",
            "--expand-inline-tables",
            "--expand-nested-inline-tables=false",
        ],
        "a = { b = { c = 1 } }\n",
    );
    assert_ok_stdout(&nested, "[a]\nb = { c = 1 }\n");
}

#[test]
fn override_expand_accepts_inline_table_booleans() {
    let dir = common::TempDir::new("toml-fmt-inline-override", "case");
    let xdg = common::TempDir::new("toml-fmt-inline-override", "xdg");
    dir.write(
        "toml-fmt.toml",
        "\
[expand]
table_depth = 2

[collapse]
table_depth = 2

[override.\"rust.toml\".expand]
inline_tables = true
",
    );
    let file = dir.write("rust.toml", "[tools]\nrust = { version = \"1.101.0\" }\n");
    let out = common::run_isolated(xdg.path(), dir.path(), &[file.to_str().unwrap()]);
    assert_ok_stdout(
        &out,
        "\
[tools.rust]
version = \"1.101.0\"
",
    );
}

#[test]
fn cli_expand_tables_expands_nested_inline_table_ancestor_without_depth() {
    let dir = common::TempDir::new("toml-fmt-cli-expand-desc", "case");
    let xdg = common::TempDir::new("toml-fmt-cli-expand-desc", "xdg");
    let input = "a = { b = { c = 1 } }\n";
    let out = common::run_stdin_isolated(
        xdg.path(),
        dir.path(),
        &["--expand-inline-tables", "--expand-tables", "a.b"],
        input,
    );
    assert_ok_stdout(
        &out,
        "\
[a]

[a.b]
c = 1
",
    );
}
