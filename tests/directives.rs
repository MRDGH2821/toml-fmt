mod common;

use std::fs;

use common::{
    TempDir as SharedTempDir, aot_name_sort_config, cmd_isolated, depth_cfg, run_stdin_isolated,
};
use toml_fmt::{
    ArrayOfTablesRule, ArraySortBy, CollapseConfig, Config, ExpandConfig, FileContext, KeyQuote,
    PartialConfig, QuoteConfig, QuoteStyle, SortConfig, SortMethod, SortOrder, TomlVersion, format,
};

fn temp_dir(name: &str) -> SharedTempDir {
    SharedTempDir::new("toml-fmt-directives-test", name)
}

fn assert_idempotent(input: &str, config: &Config) -> String {
    let once = format(input, config, &FileContext::default()).unwrap();
    let twice = format(&once, config, &FileContext::default()).unwrap();
    assert_eq!(once, twice, "formatting was not idempotent for:\n{input}");
    once
}

fn sort_and_quote_config(style: QuoteStyle, sort_arrays: bool) -> Config {
    Config {
        sort_keys: true,
        sort_arrays,
        quote: QuoteConfig {
            keys: KeyQuote::Remove,
            style,
        },
        cli_overrides: PartialConfig {
            sort_keys: Some(true),
            sort_arrays: sort_arrays.then_some(true),
            quote_keys: Some(KeyQuote::Remove),
            quote_style: (style == QuoteStyle::Single).then_some(QuoteStyle::Single),
            ..PartialConfig::default()
        },
        ..Config::default()
    }
}

#[test]
fn rejects_invalid_directives_with_exit_3() {
    let dir = temp_dir("invalid");
    let xdg = temp_dir("invalid-xdg");

    let cases = [
        ("# toml-fmt:\na = 1\n", "empty"),
        ("# toml-fmt: unknown_key = true\n\na = 1\n", "unknown_key"),
        (
            "# toml-fmt: expand.table_depth = -1\n\na = 1\n",
            "expand.table_depth",
        ),
        (
            "# toml-fmt: expand.table_depth = \"two\"\n\na = 1\n",
            "expand.table_depth",
        ),
        (
            "# toml-fmt: collapse.table_depth = -1\n\na = 1\n",
            "collapse.table_depth",
        ),
        (
            "# toml-fmt: expand.table_depth = 2, collapse.table_depth = 1\n\na = 1\n",
            "expand.table_depth",
        ),
        (
            "# toml-fmt: expand.unknown = 1\n\na = 1\n",
            "expand.unknown",
        ),
        (
            "# toml-fmt: collapse.unknown = 1\n\na = 1\n",
            "collapse.unknown",
        ),
        (
            "# toml-fmt: collapse.empty_tables = \"yes\"\n\na = 1\n",
            "collapse.empty_tables",
        ),
        ("# toml-fmt: table_depth = 1\n\na = 1\n", "table_depth"),
        (
            "# toml-fmt: expand_tables = [\"a.b\"]\n\na = 1\n",
            "expand_tables",
        ),
        (
            "# toml-fmt: collapse_tables = [\"a.b\"]\n\na = 1\n",
            "collapse_tables",
        ),
        (
            "# toml-fmt: sort_method = \"natural\"\n\na = 1\n",
            "sort_method",
        ),
        ("# toml-fmt: method = \"natural\"\n\na = 1\n", "method"),
        (
            "# toml-fmt: array_tables_order = \"up\"\n\na = 1\n",
            "array_tables_order",
        ),
        (
            "# toml-fmt: table_keys_order = \"down\"\n\na = 1\n",
            "table_keys_order",
        ),
        (
            "# toml-fmt: quote.keys = \"always\"\n\na = 1\n",
            "quote.keys",
        ),
        (
            "# toml-fmt: quote.style = \"backtick\"\n\na = 1\n",
            "quote.style",
        ),
        ("# toml-fmt: quote.other = \"x\"\n\na = 1\n", "quote.other"),
        (
            "# toml-fmt: disable-file = \"yes\"\n\na = 1\n",
            "disable-file",
        ),
        ("# toml-fmt: disable-file = true\n\na = 1\n", "disable-file"),
        (
            "# toml-fmt: disable-file = [\"toml_version\"]\n\na = 1\n",
            "toml_version",
        ),
        ("# toml-fmt: disable-file = [\"bogus\"]\n\na = 1\n", "bogus"),
        (
            "a = 1\n# toml-fmt: disable-file = [\"sort_keys\"]\nb = 2\n",
            "disable-file",
        ),
        (
            "a = 1\n\n# toml-fmt: disable-file = [\"all\"]\n",
            "disable-file",
        ),
        ("# toml-fmt: disable = \"yes\"\na = 1\n", "disable"),
        ("# toml-fmt: disable = true\na = 1\n", "disable"),
        (
            "# toml-fmt: disable = [\"sort_keys\"]\n\na = 1\n",
            "disable-file",
        ),
        (
            "a = 1\n\n# toml-fmt: disable = [\"sort_keys\"]\n\nb = 2\n",
            "disable-file",
        ),
        (
            "a = 1\n# toml-fmt: disable = [\"sort_keys\"]\n",
            "disable-file",
        ),
        ("# toml-fmt: disable = [\"all\"]\n", "disable-file"),
        (
            "# toml-fmt: disable = [\"end_of_line\"]\na = 1\n",
            "end_of_line",
        ),
        (
            "# toml-fmt: disable = [\"insert_final_newline\"]\na = 1\n",
            "insert_final_newline",
        ),
        (
            "# toml-fmt: disable = [\"trim_trailing_whitespace\"]\na = 1\n",
            "trim_trailing_whitespace",
        ),
        (
            "# toml-fmt: disable-next-node = [\"sort_keys\"]\na = 1\n",
            "unknown directive key 'disable-next-node'",
        ),
        (
            "# toml-fmt: disable-next-node = [\"all\"]\n\na = 1\n",
            "unknown directive key 'disable-next-node'",
        ),
        (
            "# toml-fmt: expand.tables = \"a.b\"\n\na = 1\n",
            "expand.tables",
        ),
        (
            "# toml-fmt: collapse.tables = [\"a..b\"]\n\na = 1\n",
            "collapse.tables",
        ),
        ("# toml-fmt: bogus = 1\na = 1\n", "bogus"),
        ("# toml-fmt: expand.table_depth = \na = 1\n", "invalid"),
    ];

    for (input, expected) in cases {
        let err = format(input, &Config::default(), &FileContext::default())
            .expect_err(&format!("expected error for {input:?}"));
        assert!(
            err.to_string().contains(expected),
            "expected {expected:?} in error for {input:?}, got: {err}"
        );

        let out = run_stdin_isolated(xdg.path(), dir.path(), &[], input);
        assert_eq!(out.status.code(), Some(3), "input: {input:?}");
        assert!(out.stdout.is_empty(), "input: {input:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.starts_with("toml-fmt:") && stderr.contains(expected),
            "expected toml-fmt: error containing {expected:?} for {input:?}, got: {stderr:?}"
        );
    }
}

#[test]
fn ignores_directive_like_text_inside_strings() {
    let input = "\
doc = '''
# toml-fmt: unknown_key = true
# toml-fmt: bogus = 1
'''
inline = \"# toml-fmt: not_a_directive = 1\"
";
    let output = assert_idempotent(input, &Config::default());
    assert_eq!(output, input);
}

#[test]
fn doc_directive_controls_reshape_and_quote_and_sort() {
    let input = "\
# toml-fmt: expand.table_depth = 1, collapse.table_depth = 1, expand.tables = [\"a.keep\"]
# toml-fmt: quote.keys = \"remove\", quote.style = \"single\"
# toml-fmt: table_keys_order = \"descending\", method = \"version_sort\"

\"u2\" = \"hello\"
\"u10\" = \"world\"

[a.drop]
z = 1
y = 2

[a.keep]
k = \"val\"
";
    let cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(3),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(3),
            ..CollapseConfig::default()
        },
        quote: QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Double,
        },
        sort_method: SortMethod::Lexicographic,
        ..Config::default()
    };
    let output = assert_idempotent(input, &cfg);
    assert_eq!(
        output,
        "\
# toml-fmt: expand.table_depth = 1, collapse.table_depth = 1, expand.tables = [\"a.keep\"]
# toml-fmt: quote.keys = \"remove\", quote.style = \"single\"
# toml-fmt: table_keys_order = \"descending\", method = \"version_sort\"

u10 = 'world'
u2 = 'hello'

[a]
drop.z = 1
drop.y = 2

[a.keep]
k = 'val'
"
    );

    // Inline table syntax `expand = { table_depth = 1 }` also works.
    let inline_input = "# toml-fmt: expand = { table_depth = 1 }, collapse = { table_depth = 1 }\n\n[a.b]\nx = 1\n";
    let inline_out = assert_idempotent(inline_input, &Config::default());
    assert_eq!(
        inline_out,
        "# toml-fmt: expand = { table_depth = 1 }, collapse = { table_depth = 1 }\n\n[a]\nb.x = 1\n"
    );

    // Inversion across doc directive and config returns an error.
    let inv_cfg = Config {
        collapse: CollapseConfig {
            table_depth: Some(1),
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let inv_err = format(
        "# toml-fmt: expand.table_depth = 2\n\na = 1\n",
        &inv_cfg,
        &FileContext::default(),
    )
    .unwrap_err();
    assert!(inv_err.to_string().contains("expand.table_depth"));
}

#[test]
fn doc_directive_collapse_tables_overrides_config_expand() {
    let input = "\
# toml-fmt: collapse.tables = [\"a.b\"]

[a.b]
x = 1
";
    let cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(3),
            tables: vec!["a.b".to_owned()],
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(3),
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    let output = assert_idempotent(input, &cfg);
    assert_eq!(
        output,
        "\
# toml-fmt: collapse.tables = [\"a.b\"]

[a]
b.x = 1
"
    );
}

#[test]
fn doc_directive_array_tables_order_sorts_with_and_without_rule() {
    // Without any [[sort.array_of_tables]] rule, defaults to first_key.
    let no_rule = "\
# toml-fmt: array_tables_order = \"descending\", sort_method = \"version_sort\"

[[items]]
name = \"v2\"

[[items]]
name = \"v10\"

[[items]]
name = \"v1\"
";
    let out_no_rule = assert_idempotent(no_rule, &Config::default());
    assert_eq!(
        out_no_rule,
        "\
# toml-fmt: array_tables_order = \"descending\", sort_method = \"version_sort\"

[[items]]
name = \"v10\"

[[items]]
name = \"v2\"

[[items]]
name = \"v1\"
"
    );

    // With an existing rule specifying `by = "id"` and `order = "ascending"`,
    // doc directive overrides order to descending while keeping `by = "id"`.
    let with_rule = "\
# toml-fmt: array_tables_order = \"descending\"

[[items]]
name = \"z\"
id = 1

[[items]]
name = \"a\"
id = 2
";
    let cfg = Config {
        sort: SortConfig {
            array_of_tables: vec![ArrayOfTablesRule {
                path: "$.items".to_owned(),
                by: ArraySortBy::Key("id".to_owned()),
                order: SortOrder::Ascending,
                ..ArrayOfTablesRule::default()
            }],
        },
        ..Config::default()
    };
    let out_with_rule = assert_idempotent(with_rule, &cfg);
    assert_eq!(
        out_with_rule,
        "\
# toml-fmt: array_tables_order = \"descending\"

[[items]]
name = \"a\"
id = 2

[[items]]
name = \"z\"
id = 1
"
    );
}

#[test]
fn doc_directive_disabled_preserves_file_verbatim() {
    let input = "# toml-fmt: disable-file = [\"all\"]\n\n\"z\"  =  \"hello\"\narr = [3,   1,2]\n[a.b.c]\nx=1\n";
    let cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            ..CollapseConfig::default()
        },
        sort_keys: true,
        sort_arrays: true,
        quote: QuoteConfig {
            keys: KeyQuote::Remove,
            style: QuoteStyle::Single,
        },
        align_entries: true,
        ..Config::default()
    };
    let output = assert_idempotent(input, &cfg);
    assert_eq!(output, input);

    let no_blank = "# toml-fmt: disable-file = [\"all\"]\n\"z\"  =  \"hello\"\narr = [3,   1,2]\n[a.b.c]\nx=1\n";
    assert_eq!(assert_idempotent(no_blank, &cfg), no_blank);
}

#[test]
fn inline_directive_scopes_table_keys_order_and_method() {
    let input = "\
# toml-fmt: table_keys_order = \"ascending\", sort_method = \"version_sort\"
[sorted]
k10 = 1
k2 = 2
k1 = 3

[untouched]
z = 1
a = 2
";
    let output = assert_idempotent(input, &Config::default());
    assert_eq!(
        output,
        "\
# toml-fmt: table_keys_order = \"ascending\", sort_method = \"version_sort\"
[sorted]
k1 = 3
k2 = 2
k10 = 1

[untouched]
z = 1
a = 2
"
    );
}

#[test]
fn inline_directive_controls_table_reshape_and_is_idempotent() {
    let input = "\
# toml-fmt: expand.table_depth = 2, collapse.table_depth = 2
[a.b]
x = 1

[a.other]
y = 2
";
    let cfg = depth_cfg(1);
    let output = assert_idempotent(input, &cfg);
    assert_eq!(
        output,
        "\
[a]
other.y = 2

# toml-fmt: expand.table_depth = 2, collapse.table_depth = 2
[a.b]
x = 1
"
    );

    let expand_input = "\
# toml-fmt: expand.tables = [\"x.y\"]
x.y.z = 1
";
    let expand_cfg = depth_cfg(0);
    let expand_out = assert_idempotent(expand_input, &expand_cfg);
    assert_eq!(
        expand_out,
        "\
# toml-fmt: expand.tables = [\"x.y\"]
[x.y]
z = 1
"
    );

    let collapse_input = "\
# toml-fmt: collapse.tables = [\"p.q\"]
[p.q]
val = 1
";
    let collapse_cfg = depth_cfg(3);
    let collapse_out = assert_idempotent(collapse_input, &collapse_cfg);
    assert_eq!(
        collapse_out,
        "\
[p]
# toml-fmt: collapse.tables = [\"p.q\"]
q.val = 1
"
    );
}

#[test]
fn inline_directive_controls_quoting_per_table_and_per_entry() {
    let input = "\
# toml-fmt: quote.keys = \"remove\", quote.style = \"single\"
[clean]
\"alpha\" = \"hello\"

[default]
\"beta\" = \"world\"
# toml-fmt: quote.keys = \"remove\", quote.style = \"single\"
\"gamma\" = \"ok\"
";
    let output = assert_idempotent(input, &Config::default());
    assert_eq!(
        output,
        "\
# toml-fmt: quote.keys = \"remove\", quote.style = \"single\"
[clean]
alpha = 'hello'

[default]
\"beta\" = \"world\"
# toml-fmt: quote.keys = \"remove\", quote.style = \"single\"
gamma = 'ok'
"
    );
}

#[test]
fn inline_directive_on_array_of_tables_stays_stationary_and_overrides_rule() {
    let input = "\
# note b
# toml-fmt: array_tables_order = \"ascending\", method = \"version_sort\"
[[items]]
name = \"v10\"

# note a
[[items]]
name = \"v2\"
";
    let cfg = Config {
        sort: SortConfig {
            array_of_tables: vec![ArrayOfTablesRule {
                path: "$.items".to_owned(),
                by: ArraySortBy::Key("name".to_owned()),
                order: SortOrder::Descending,
                method: Some(SortMethod::Lexicographic),
            }],
        },
        ..Config::default()
    };
    let output = assert_idempotent(input, &cfg);
    assert_eq!(
        output,
        "\
# toml-fmt: array_tables_order = \"ascending\", method = \"version_sort\"
# note a
[[items]]
name = \"v2\"

# note b
[[items]]
name = \"v10\"
"
    );

    // disable on the first [[...]] element keeps that element fixed.
    let disabled_input = "\
# toml-fmt: disable = [\"array_tables_order\"]
[[items]]
name = \"z\"

[[items]]
name = \"a\"
";
    let disabled_out = assert_idempotent(disabled_input, &cfg);
    assert_eq!(disabled_out, disabled_input);
}

#[test]
fn inline_directive_disabled_skips_entry_array_and_table_formatting() {
    let input = "\
# toml-fmt: disable = [\"all\"]
\"raw\" = [3,   1,2]
\"clean\" = [3, 1, 2]

# toml-fmt: disable = [\"all\"]
[keep]
\"z\"  =  \"double\"
\"a\" = 1

[format_me]
\"z\" = \"double\"
\"a\" = 1
";
    let cfg = Config {
        sort_keys: true,
        sort_arrays: true,
        quote: QuoteConfig {
            keys: KeyQuote::Remove,
            style: QuoteStyle::Single,
        },
        ..Config::default()
    };
    let output = assert_idempotent(input, &cfg);
    assert_eq!(
        output,
        "\
# toml-fmt: disable = [\"all\"]
\"raw\" = [3,   1,2]
clean = [1, 2, 3]

# toml-fmt: disable = [\"all\"]
[keep]
\"z\"  =  \"double\"
\"a\" = 1

[format_me]
a = 1
z = 'double'
"
    );
}

#[test]
fn inline_directive_on_dotted_key_works() {
    let input = "\
# toml-fmt: quote.style = \"single\"
a.b.c = \"hello\"
other = \"world\"
";
    let output = assert_idempotent(input, &Config::default());
    assert_eq!(
        output,
        "\
# toml-fmt: quote.style = \"single\"
a.b.c = 'hello'
other = \"world\"
"
    );
}

#[test]
fn full_six_layer_precedence_defaults_xdg_editorconfig_project_directive_cli() {
    let root = temp_dir("six-layers");
    let xdg = temp_dir("six-layers-xdg");

    // Layer 2 (XDG): table_blank_lines=2, indent_size=6, end_of_line=crlf, expand/collapse table_depth=3
    fs::create_dir_all(xdg.path().join("toml-fmt")).unwrap();
    fs::write(
        xdg.path().join("toml-fmt/config.toml"),
        "\
table_blank_lines = 2
indent_size = 6
end_of_line = \"crlf\"

[expand]
table_depth = 3

[collapse]
table_depth = 3
",
    )
    .unwrap();

    // Layer 3 (.editorconfig): indent_size=4, end_of_line=lf
    root.write(
        ".editorconfig",
        "\
root = true

[*.toml]
indent_size = 4
end_of_line = lf
",
    );

    // Layer 4 (project config): indent_size=3, quote.keys="remove", quote.style="double",
    // sort_keys=true, sort_method="lexicographic", expand/collapse table_depth=2
    root.write(
        "proj/.config/toml-fmt.toml",
        "\
indent_size = 3
sort_keys = true
sort_method = \"lexicographic\"

[expand]
table_depth = 2

[collapse]
table_depth = 2

[quote]
keys = \"remove\"
style = \"double\"
",
    );

    // Layer 5 (Comment Directive): overrides quote.style="single", sort_method="version_sort", collapse.table_depth=1, expand.table_depth=1
    let file = root.write(
        "proj/sub/data.toml",
        "\
# toml-fmt: quote.style = \"single\", sort_method = \"version_sort\", expand.table_depth = 1, collapse.table_depth = 1

\"k10\" = \"ten\"
\"k2\" = \"two\"
arr = [
1,
2,
]

[a.b]
x = \"deep\"
",
    );

    // Without CLI flags: layers 1..=5 apply.
    let out_dir = cmd_isolated(xdg.path())
        .current_dir(root.path())
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(
        out_dir.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out_dir.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out_dir.stdout),
        "# toml-fmt: quote.style = \"single\", sort_method = \"version_sort\", expand.table_depth = 1, collapse.table_depth = 1\n\narr = [\n   1,\n   2,\n]\nk2 = 'two'\nk10 = 'ten'\n\n\n[a]\nb.x = 'deep'\n"
    );

    // Layer 6 (CLI flags): explicit flags — including ones matching defaults
    // (`--sort-method lexicographic` and `--quote-keys preserve`) — MUST override directives.
    let out_cli = cmd_isolated(xdg.path())
        .current_dir(root.path())
        .args([
            "--sort-method",
            "lexicographic",
            "--quote-keys",
            "preserve",
            "--quote-style",
            "double",
            "--expand-table-depth",
            "2",
            "--collapse-table-depth",
            "2",
        ])
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(
        out_cli.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out_cli.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out_cli.stdout),
        "# toml-fmt: quote.style = \"single\", sort_method = \"version_sort\", expand.table_depth = 1, collapse.table_depth = 1\n\narr = [\n   1,\n   2,\n]\n\"k10\" = \"ten\"\n\"k2\" = \"two\"\n\n\n[a.b]\nx = \"deep\"\n"
    );

    // Explicit CLI flag matching default (`--quote-style preserve`) beats directive `single`.
    let out_preserve = cmd_isolated(xdg.path())
        .current_dir(root.path())
        .args(["--quote-style", "preserve"])
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(out_preserve.status.code(), Some(0));
    let stdout_preserve = String::from_utf8_lossy(&out_preserve.stdout);
    assert!(
        stdout_preserve.contains("k2 = \"two\"") && stdout_preserve.contains("x = \"deep\""),
        "expected --quote-style preserve to override directive single, got:\n{stdout_preserve}"
    );
}

#[test]
fn cli_flags_do_not_override_doc_disabled_directive() {
    let input = "# toml-fmt: disable-file = [\"all\"]\n\n\"z\" = \"hello\"\n\"a\" = 1\n";
    let cfg = sort_and_quote_config(QuoteStyle::Preserve, false);
    let output = assert_idempotent(input, &cfg);
    assert_eq!(output, input);
}

#[test]
fn disabled_scope_ignores_config_and_cli_value_settings() {
    let input = "# toml-fmt: disable-file = [\"all\"]\n\n\"z\"  =  \"hello\"\narr = [\"alpha\", \"beta\", \"gamma\"]\n\n\n[a.b]\nx  =  1\n";
    let cfg = Config {
        indent_style: toml_fmt::IndentStyle::Tab,
        indent_size: toml_fmt::IndentSize::Spaces(4),
        max_line_length: toml_fmt::MaxLineLength::Columns(20),
        array_trailing_comma: false,
        table_blank_lines: 3,
        allowed_blank_lines: 0,
        align_entries: true,
        align_comments: true,
        sort_keys: true,
        sort_tables: true,
        sort_arrays: true,
        sort_inline_tables: true,
        expand: ExpandConfig {
            table_depth: Some(0),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(0),
            arrays_of_tables: true,
            ..CollapseConfig::default()
        },
        quote: QuoteConfig {
            keys: KeyQuote::Remove,
            style: QuoteStyle::Single,
        },
        cli_overrides: PartialConfig {
            indent_style: Some(toml_fmt::IndentStyle::Tab),
            indent_size: Some(toml_fmt::IndentSize::Spaces(4)),
            max_line_length: Some(toml_fmt::MaxLineLength::Columns(20)),
            array_trailing_comma: Some(false),
            table_blank_lines: Some(3),
            allowed_blank_lines: Some(0),
            align_entries: Some(true),
            align_comments: Some(true),
            sort_keys: Some(true),
            sort_tables: Some(true),
            sort_arrays: Some(true),
            sort_inline_tables: Some(true),
            expand_table_depth: Some(1),
            collapse_table_depth: Some(1),
            quote_keys: Some(KeyQuote::Remove),
            quote_style: Some(QuoteStyle::Single),
            ..PartialConfig::default()
        },
        ..Config::default()
    };
    let output = assert_idempotent(input, &cfg);
    assert_eq!(output, input);
}

#[test]
fn disabled_entry_stays_fixed_while_siblings_sort() {
    let input = "\
z = 1
# toml-fmt: disable = [\"all\"]
\"raw\"  =  2
a = 3
";
    let cfg = sort_and_quote_config(QuoteStyle::Preserve, false);
    let output = assert_idempotent(input, &cfg);
    assert_eq!(
        output,
        "\
a = 3
# toml-fmt: disable = [\"all\"]
\"raw\"  =  2
z = 1
"
    );
}

#[test]
fn disabled_entry_breaks_alignment_groups() {
    let input = "\
a = 1
longer = 2
# toml-fmt: disable = [\"all\"]
\"raw\"  =  2
x = 3
yy = 4
";
    let cfg = Config {
        align_entries: true,
        ..Config::default()
    };
    assert_eq!(
        assert_idempotent(input, &cfg),
        "\
a      = 1
longer = 2
# toml-fmt: disable = [\"all\"]
\"raw\"  =  2
x  = 3
yy = 4
"
    );
}

#[test]
fn disabled_table_ignores_cli_and_enabled_sibling_formats() {
    let input = "\
# toml-fmt: disable = [\"all\"]
[keep]
\"z\"  =  \"double\"
\"a\"=1


[format_me]
\"z\"  =  \"double\"
\"a\" = 1
";
    let mut cfg = sort_and_quote_config(QuoteStyle::Single, false);
    cfg.align_entries = true;
    cfg.cli_overrides.align_entries = Some(true);
    assert_eq!(
        assert_idempotent(input, &cfg),
        "\
# toml-fmt: disable = [\"all\"]
[keep]
\"z\"  =  \"double\"
\"a\"=1

[format_me]
a = 1
z = 'double'
"
    );
}

#[test]
fn empty_next_node_mask_does_not_reenable_disabled_table() {
    let input = "\
# toml-fmt: disable = [\"all\"]
[raw]
# toml-fmt: disable = []
b  =  2
a = 1
";
    let cfg = Config {
        sort_keys: true,
        quote: QuoteConfig {
            keys: KeyQuote::Remove,
            style: QuoteStyle::Single,
        },
        ..Config::default()
    };
    assert_eq!(assert_idempotent(input, &cfg), input);
}

#[test]
fn doc_disabled_still_validates_v1_0_and_directives() {
    let v1 = Config {
        toml_version: TomlVersion::V1_0_0,
        ..Config::default()
    };
    let err = format(
        "# toml-fmt: disable-file = [\"all\"]\n\ns = \"\\e\"\n",
        &v1,
        &FileContext::default(),
    )
    .unwrap_err();
    assert!(
        err.to_string()
            .contains("escape sequence \\e is not allowed in TOML v1.0.0"),
        "unexpected error: {err}"
    );

    let err = format(
        "# toml-fmt: disable-file = [\"all\"]\n\n# toml-fmt: bogus = 1\na = 1\n",
        &Config::default(),
        &FileContext::default(),
    )
    .unwrap_err();
    assert!(
        err.to_string().contains("unknown directive key 'bogus'"),
        "unexpected error: {err}"
    );
}

#[test]
fn inline_directive_does_not_leak_between_array_of_tables_elements() {
    let input = "\
[[items]]
# toml-fmt: quote.style = \"single\"
name = \"first\"

[[items]]
name = \"second\"
";
    let output = assert_idempotent(input, &Config::default());
    assert_eq!(
        output,
        "\
[[items]]
# toml-fmt: quote.style = \"single\"
name = 'first'

[[items]]
name = \"second\"
"
    );
}

#[test]
fn stacked_inline_directives_merge_and_preserve_comments() {
    let input = "\
# Section header comment
# toml-fmt: table_keys_order = \"descending\"
# toml-fmt: sort_method = \"version_sort\"
# toml-fmt: quote.style = \"single\"
[deps]
pkg2 = \"a\"
pkg10 = \"b\"
pkg1 = \"c\"
";
    let output = assert_idempotent(input, &Config::default());
    assert_eq!(
        output,
        "\
# Section header comment
# toml-fmt: table_keys_order = \"descending\"
# toml-fmt: sort_method = \"version_sort\"
# toml-fmt: quote.style = \"single\"
[deps]
pkg10 = 'b'
pkg2 = 'a'
pkg1 = 'c'
"
    );
}

#[test]
fn inline_directive_inside_inline_table_and_array() {
    let input = "\
# toml-fmt: table_keys_order = \"descending\"
inline = { a = 1, c = 3, b = 2 }

# toml-fmt: disable = [\"all\"]
unsorted = [3, 1, 2]

sorted = [3, 1, 2]
";
    let cfg = Config {
        sort_arrays: true,
        ..Config::default()
    };
    let output = assert_idempotent(input, &cfg);
    assert_eq!(
        output,
        "\
# toml-fmt: table_keys_order = \"descending\"
inline = { c = 3, b = 2, a = 1 }

# toml-fmt: disable = [\"all\"]
unsorted = [3, 1, 2]

sorted = [1, 2, 3]
"
    );
}

#[test]
fn directive_nearest_ancestor_collapse_and_expand() {
    let input = "\
# toml-fmt: collapse.tables = [\"a\"], expand.tables = [\"a.b\"]

[a]
k = 1

[a.b]
x = 1

[a.c]
y = 2
";
    let output = assert_idempotent(input, &Config::default());
    assert_eq!(
        output,
        "\
# toml-fmt: collapse.tables = [\"a\"], expand.tables = [\"a.b\"]

[a]
k = 1
c.y = 2

[a.b]
x = 1
"
    );
}

#[test]
fn doc_disabled_does_not_run_unrelated_formatting_passes_on_cli_flag() {
    let input = "# toml-fmt: disable-file = [\"all\"]\n\n\"z\"  =  \"hello\"   \n\n\n\n[a]\nx = 1\n[b]\ny = 2\n";
    let cfg = Config {
        max_line_length: toml_fmt::MaxLineLength::Columns(40),
        table_blank_lines: 1,
        allowed_blank_lines: 2,
        align_entries: true,
        trim_trailing_whitespace: true,
        insert_final_newline: true,
        cli_overrides: PartialConfig {
            max_line_length: Some(toml_fmt::MaxLineLength::Columns(40)),
            ..PartialConfig::default()
        },
        ..Config::default()
    };
    let output = assert_idempotent(input, &cfg);
    assert_eq!(output, input);

    // Node-level disable ignores CLI flags too.
    let tbl_input = "\
# toml-fmt: disable = [\"all\"]
[keep]
a  =  1
longer = 2


b = 3
";
    let tbl_align_cfg = Config {
        align_entries: true,
        cli_overrides: PartialConfig {
            align_entries: Some(true),
            ..PartialConfig::default()
        },
        ..Config::default()
    };
    let tbl_out = assert_idempotent(tbl_input, &tbl_align_cfg);
    assert_eq!(tbl_out, tbl_input);

    // Missing final newline preserved when doc is disabled and CLI did not pass --insert-final-newline.
    let no_nl_input = "# toml-fmt: disable-file = [\"all\"]\n\na = 1";
    let no_nl_out = assert_idempotent(no_nl_input, &cfg);
    assert_eq!(no_nl_out, no_nl_input);

    // CRLF preserved when doc is disabled and CLI did not pass --end-of-line.
    let crlf_input = "# toml-fmt: disable-file = [\"all\"]\r\n\r\na = 1\r\n";
    let crlf_cfg = Config {
        end_of_line: toml_fmt::EndOfLine::Lf,
        cli_overrides: PartialConfig {
            max_line_length: Some(toml_fmt::MaxLineLength::Columns(40)),
            ..PartialConfig::default()
        },
        ..Config::default()
    };
    let crlf_out = assert_idempotent(crlf_input, &crlf_cfg);
    assert_eq!(crlf_out, crlf_input);
}

#[test]
fn directive_on_second_aot_element_does_not_bleed_onto_first_or_group() {
    let input = "\
[[items]]
name = \"z\"

# toml-fmt: quote.style = \"single\"
[[items]]
name = \"a\"
";
    let cfg = aot_name_sort_config();
    // Without reordering, check element 0 stays double-quoted and element 1 becomes single-quoted.
    let no_sort_out = assert_idempotent(input, &Config::default());
    assert_eq!(
        no_sort_out,
        "\
[[items]]
name = \"z\"

# toml-fmt: quote.style = \"single\"
[[items]]
name = 'a'
"
    );

    // A `disable` directive on element 1 must NOT disable sorting the whole [[items]] group.
    let disable_second = "\
[[items]]
name = \"z\"

# toml-fmt: disable = [\"all\"]
[[items]]
name = \"a\"

[[items]]
name = \"c\"
";
    let sorted_out = assert_idempotent(disable_second, &cfg);
    assert_eq!(
        sorted_out,
        "\
[[items]]
name = \"c\"

# toml-fmt: disable = [\"all\"]
[[items]]
name = \"a\"

[[items]]
name = \"z\"
"
    );
}

#[test]
fn leading_directive_without_blank_line_scopes_only_to_first_node() {
    let input = "\
# toml-fmt: quote.style = \"single\"
a = \"first\"
b = \"second\"
";
    let output = assert_idempotent(input, &Config::default());
    assert_eq!(
        output,
        "\
# toml-fmt: quote.style = \"single\"
a = 'first'
b = \"second\"
"
    );
}

#[test]
fn schema_header_stays_anchored_across_sort_keys_sort_tables_and_reshape() {
    let sort_keys_input = "\
#:schema https://json.schemastore.org/cargo.json

z = 2
a = 1
";
    let sort_keys_cfg = Config {
        sort_keys: true,
        ..Config::default()
    };
    assert_eq!(
        assert_idempotent(sort_keys_input, &sort_keys_cfg),
        "\
#:schema https://json.schemastore.org/cargo.json

a = 1
z = 2
"
    );

    let sort_tables_input = "\
#:schema https://json.schemastore.org/pyproject.json

[zeta]
x = 1

[alpha]
y = 2
";
    let sort_tables_cfg = Config {
        sort_tables: true,
        ..Config::default()
    };
    let sort_tables_out = assert_idempotent(sort_tables_input, &sort_tables_cfg);
    assert!(
        sort_tables_out.starts_with("#:schema https://json.schemastore.org/pyproject.json\n"),
        "expected #:schema anchored above sorted tables:\n{sort_tables_out}"
    );
    assert!(
        sort_tables_out.find("[alpha]").unwrap() < sort_tables_out.find("[zeta]").unwrap(),
        "expected [alpha] before [zeta]:\n{sort_tables_out}"
    );

    let reshape_input = "\
#:schema https://example.com/schema.json

[a.b]
x = 1
";
    let reshape_cfg = depth_cfg(1);
    let reshape_out = assert_idempotent(reshape_input, &reshape_cfg);
    assert!(
        reshape_out.starts_with("#:schema https://example.com/schema.json\n"),
        "expected #:schema anchored during collapse:\n{reshape_out}"
    );
}

#[test]
fn colon_toml_fmt_header_is_preserved_not_parsed_as_directive() {
    let input = "\
#:toml-fmt table_depth = 1

[a.b]
x = 1
";
    let output = assert_idempotent(input, &Config::default());
    assert_eq!(output, input);
}

#[test]
fn partial_document_option_mask_formats_enabled_options() {
    let input = "\
# toml-fmt: disable-file = [\"sort_keys\", \"quote.style\"]

\"z\" = \"x\"
\"a\" = 1
arr = [\"b\", \"a\"]
";
    let cfg = sort_and_quote_config(QuoteStyle::Single, true);
    let expected = "\
# toml-fmt: disable-file = [\"sort_keys\", \"quote.style\"]

z = \"x\"
a = 1
arr = [\"a\", \"b\"]
";
    assert_eq!(assert_idempotent(input, &cfg), expected);
}

#[test]
fn partial_document_value_layout_options_preserve_source() {
    let input = "\
# toml-fmt: disable-file = [\"indent_style\", \"max_line_length\", \"array_trailing_comma\"]

arr = [
  \"alpha\",
  \"beta\",
]
long = [\"alpha\", \"beta\", \"gamma\", \"delta\"]
";
    let cfg = Config {
        indent_style: toml_fmt::IndentStyle::Tab,
        indent_size: toml_fmt::IndentSize::Spaces(4),
        max_line_length: toml_fmt::MaxLineLength::Columns(10),
        array_trailing_comma: true,
        ..Config::default()
    };
    assert_eq!(assert_idempotent(input, &cfg), input);

    let width_input = "\
# toml-fmt: disable-file = [\"indent_size\"]

arr = [
    \"a\",
]
";
    let width_cfg = Config {
        indent_size: toml_fmt::IndentSize::Spaces(2),
        ..Config::default()
    };
    assert_eq!(assert_idempotent(width_input, &width_cfg), width_input);

    let tab_width_input = "\
# toml-fmt: disable-file = [\"tab_width\"]

arr = [
    \"a\",
]
";
    let tab_width_cfg = Config {
        tab_width: 2,
        ..Config::default()
    };
    assert_eq!(
        assert_idempotent(tab_width_input, &tab_width_cfg),
        tab_width_input
    );

    let comma_input = "\
# toml-fmt: disable-file = [\"array_trailing_comma\"]

arr = [\"alpha\", \"beta\", \"gamma\"]
";
    let comma_cfg = Config {
        max_line_length: toml_fmt::MaxLineLength::Columns(15),
        ..Config::default()
    };
    let comma_expected = "\
# toml-fmt: disable-file = [\"array_trailing_comma\"]

arr = [
  \"alpha\",
  \"beta\",
  \"gamma\"
]
";
    assert_eq!(assert_idempotent(comma_input, &comma_cfg), comma_expected);
}

#[test]
fn partial_document_file_end_options_preserve_source() {
    let input = "# toml-fmt: disable-file = [\"end_of_line\", \"insert_final_newline\", \"trim_trailing_whitespace\"]\r\n\r\na = 1   ";
    let cfg = Config {
        end_of_line: toml_fmt::EndOfLine::Lf,
        insert_final_newline: true,
        trim_trailing_whitespace: true,
        ..Config::default()
    };
    assert_eq!(assert_idempotent(input, &cfg), input);
}

#[test]
fn rejects_obsolete_directive_option_names_with_error() {
    for obsolete in [
        "indent_width",
        "line_width",
        "table_depth",
        "expand_tables",
        "collapse_tables",
        "collapse_arrays_of_tables",
        "collapse_empty_tables",
        "skip_collapse_on_line_width",
        "collapse_commented_only_tables",
    ] {
        let input = format!("# toml-fmt: disable-file = [\"{obsolete}\"]\n\na = 1\n");
        let err = toml_fmt::format(&input, &Config::default(), &FileContext::default())
            .expect_err("expected obsolete option name to be rejected");
        assert!(
            err.to_string().contains(obsolete),
            "expected error mentioning {obsolete}, got: {err}"
        );
    }
}

#[test]
fn partial_document_blank_line_options_preserve_source() {
    let input = "\
# toml-fmt: disable-file = [\"table_blank_lines\", \"allowed_blank_lines\"]

a=1




[b]
x=2
";
    let cfg = Config {
        table_blank_lines: 2,
        allowed_blank_lines: 1,
        ..Config::default()
    };
    assert_eq!(assert_idempotent(input, &cfg), input);
}

#[test]
fn partial_document_align_options_skip_alignment() {
    let input = "\
# toml-fmt: disable-file = [\"align_entries\", \"align_comments\"]

a = 1 # one
longer = 2 # two
";
    let cfg = Config {
        align_entries: true,
        align_comments: true,
        ..Config::default()
    };
    assert_eq!(assert_idempotent(input, &cfg), input);
}

#[test]
fn disabled_masks_union_across_scopes_and_match_specific_passes() {
    let input = "\
# toml-fmt: disable-file = [\"sort_keys\", \"quote.keys\"]

\"z\" = 1
# toml-fmt: disable = [\"quote.style\"]
\"raw\" = \"x\"
s = \"y\"
\"a\" = 2
";
    let cfg = sort_and_quote_config(QuoteStyle::Single, false);
    let expected = "\
# toml-fmt: disable-file = [\"sort_keys\", \"quote.keys\"]

\"z\" = 1
# toml-fmt: disable = [\"quote.style\"]
\"raw\" = \"x\"
s = 'y'
\"a\" = 2
";
    assert_eq!(assert_idempotent(input, &cfg), expected);
}

#[test]
fn disabled_next_node_on_first_aot_element_affects_only_that_element() {
    let input = "\
# toml-fmt: disable = [\"quote.style\"]
[[items]]
name = \"first\"

[[items]]
name = \"second\"
";
    let cfg = Config {
        quote: QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Single,
        },
        ..Config::default()
    };
    let expected = "\
# toml-fmt: disable = [\"quote.style\"]
[[items]]
name = \"first\"

[[items]]
name = 'second'
";
    assert_eq!(assert_idempotent(input, &cfg), expected);
}

#[test]
fn partial_disabled_sort_keys_keeps_entry_fixed_but_allows_quote_edits() {
    let input = "\
z = 1
# toml-fmt: disable = [\"sort_keys\"]
\"raw\" = 2
a = 3
";
    let cfg = sort_and_quote_config(QuoteStyle::Preserve, false);
    let expected = "\
a = 3
# toml-fmt: disable = [\"sort_keys\"]
raw = 2
z = 1
";
    assert_eq!(assert_idempotent(input, &cfg), expected);
}

#[test]
fn schema_header_stays_anchored_when_aot_rule_sorts() {
    let input = "\
#:schema https://example.com/schema.json
[[items]]
name = \"b\"

[[items]]
name = \"a\"
";
    let cfg = Config {
        sort: SortConfig {
            array_of_tables: vec![ArrayOfTablesRule {
                path: "$.items".to_owned(),
                ..ArrayOfTablesRule::default()
            }],
        },
        ..Config::default()
    };
    assert_eq!(
        assert_idempotent(input, &cfg),
        "\
#:schema https://example.com/schema.json
[[items]]
name = \"a\"

[[items]]
name = \"b\"
"
    );
}

#[test]
fn aot_rule_keeps_element_scoped_directive_with_its_element() {
    let input = "\
[[items]]
name = \"z\"

# toml-fmt: quote.style = \"single\"
[[items]]
name = \"a\"

[[items]]
name = \"c\"
";
    let cfg = aot_name_sort_config();
    assert_eq!(
        assert_idempotent(input, &cfg),
        "\
[[items]]
name = \"c\"

# toml-fmt: quote.style = \"single\"
[[items]]
name = 'a'

[[items]]
name = \"z\"
"
    );
}

#[test]
fn aot_rule_keeps_disable_attached_to_its_element() {
    let input = "\
[[items]]
name = \"z\"

# toml-fmt: disable = [\"quote.style\"]
[[items]]
name = \"a\"

[[items]]
name = \"c\"
";
    let cfg = Config {
        quote: QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Single,
        },
        ..aot_name_sort_config()
    };
    assert_eq!(
        assert_idempotent(input, &cfg),
        "\
[[items]]
name = 'c'

# toml-fmt: disable = [\"quote.style\"]
[[items]]
name = \"a\"

[[items]]
name = 'z'
"
    );
}

#[test]
fn disable_file_without_blank_line_applies_to_whole_file_and_stays_anchored() {
    // 1. Applies to whole file (not just first node) without a blank line, and stays at top on sort_keys.
    let sort_keys_input = "\
# toml-fmt: disable-file = [\"quote.style\"]
z = \"keep\"
a = \"also_keep\"
";
    let sort_keys_cfg = sort_and_quote_config(QuoteStyle::Single, false);
    assert_eq!(
        assert_idempotent(sort_keys_input, &sort_keys_cfg),
        "\
# toml-fmt: disable-file = [\"quote.style\"]
a = \"also_keep\"
z = \"keep\"
"
    );

    // 2. Stays anchored at top across sort_tables without a blank line.
    let sort_tables_input = "\
# toml-fmt: disable-file = [\"quote.style\"]
[zeta]
k = \"z\"

[alpha]
k = \"a\"
";
    let sort_tables_cfg = Config {
        sort_tables: true,
        quote: QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Single,
        },
        ..Config::default()
    };
    assert_eq!(
        assert_idempotent(sort_tables_input, &sort_tables_cfg),
        "\
# toml-fmt: disable-file = [\"quote.style\"]
[alpha]
k = \"a\"

[zeta]
k = \"z\"
"
    );

    // 3. Stays anchored at top when first table collapses into root dotted keys (sorted after root entries).
    let collapse_table_input = "\
# toml-fmt: disable-file = [\"quote.style\"]
[zeta]
k = \"z\"

[alpha]
k = \"a\"
";
    let collapse_cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(0),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(0),
            arrays_of_tables: true,
            ..CollapseConfig::default()
        },
        sort_keys: true,
        quote: QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Single,
        },
        ..Config::default()
    };
    assert_eq!(
        assert_idempotent(collapse_table_input, &collapse_cfg),
        "\
# toml-fmt: disable-file = [\"quote.style\"]
alpha.k = \"a\"
zeta.k = \"z\"
"
    );

    // 4. Stays anchored at top when first empty table collapses into `zeta = {}` and sorts after `alpha = {}`.
    let collapse_empty_input = "\
# toml-fmt: disable-file = [\"quote.style\"]
[zeta]

[alpha]
";
    assert_eq!(
        assert_idempotent(collapse_empty_input, &collapse_cfg),
        "\
# toml-fmt: disable-file = [\"quote.style\"]
alpha = {}
zeta = {}
"
    );

    // 5. Stays anchored at top when first [[zeta]] array of tables collapses and sorts after `alpha = 1`.
    let collapse_aot_input = "\
# toml-fmt: disable-file = [\"quote.style\"]
[[zeta]]
k = \"z\"

[alpha]
k = \"a\"
";
    assert_eq!(
        assert_idempotent(collapse_aot_input, &collapse_cfg),
        "\
# toml-fmt: disable-file = [\"quote.style\"]
alpha.k = \"a\"
zeta = [{ k = \"z\" }]
"
    );

    // 6. Mixed line `# toml-fmt: disable-file = ["quote.style"], quote.keys = "remove"` without blank line:
    // `disable-file` applies to whole file, `quote.keys` applies only to the first node!
    let mixed_input = "\
# toml-fmt: disable-file = [\"quote.style\"], quote.keys = \"remove\"
\"first\" = \"one\"
\"second\" = \"two\"
";
    let mixed_cfg = Config {
        quote: QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Single,
        },
        ..Config::default()
    };
    assert_eq!(
        assert_idempotent(mixed_input, &mixed_cfg),
        "\
# toml-fmt: disable-file = [\"quote.style\"], quote.keys = \"remove\"
first = \"one\"
\"second\" = \"two\"
"
    );
}

#[test]
fn expand_inline_tables_directive_is_overridden_by_cli_and_beaten_by_disable_mask() {
    let input = "\
# toml-fmt: expand.inline_tables = true, expand.table_depth = 2, collapse.table_depth = 2

[tools]
rust = { version = \"1\" }
";
    assert_eq!(
        assert_idempotent(input, &Config::default()),
        "\
# toml-fmt: expand.inline_tables = true, expand.table_depth = 2, collapse.table_depth = 2

[tools.rust]
version = \"1\"
"
    );

    let dir = temp_dir("inline-cli");
    let xdg = temp_dir("inline-cli-xdg");
    let file = dir.write("sample.toml", input);
    let cli_out = cmd_isolated(xdg.path())
        .current_dir(dir.path())
        .args(["--expand-inline-tables=false"])
        .arg(&file)
        .output()
        .unwrap();
    assert_eq!(cli_out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&cli_out.stdout),
        "\
# toml-fmt: expand.inline_tables = true, expand.table_depth = 2, collapse.table_depth = 2

[tools]
rust = { version = \"1\" }
"
    );

    let disabled = "\
# toml-fmt: disable-file = [\"expand.inline_tables\"]

[tools]
rust = { version = \"1\" }
";
    let disabled_cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(2),
            inline_tables: true,
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(2),
            ..CollapseConfig::default()
        },
        cli_overrides: PartialConfig {
            expand_table_depth: Some(2),
            collapse_table_depth: Some(2),
            expand_inline_tables: Some(true),
            ..PartialConfig::default()
        },
        ..Config::default()
    };
    assert_eq!(assert_idempotent(disabled, &disabled_cfg), disabled);

    let node_disabled = "\
[tools]
# toml-fmt: disable = [\"expand.inline_tables\"]
rust = { version = \"1\" }
node = { version = \"20\" }
";
    assert_eq!(
        assert_idempotent(node_disabled, &disabled_cfg),
        "\
[tools]
# toml-fmt: disable = [\"expand.inline_tables\"]
rust = { version = \"1\" }

[tools.node]
version = \"20\"
"
    );
}

#[test]
fn edge_inline_table_booleans_are_disable_mask_only() {
    for key in [
        "expand.empty_inline_tables",
        "expand.nested_inline_tables",
        "expand.explicit_inline_tables",
    ] {
        let input = format!("# toml-fmt: {key} = true\n\na = 1\n");
        let err = format(&input, &Config::default(), &FileContext::default())
            .expect_err("edge inline-table booleans are not settable directives");
        assert!(
            err.to_string().contains(key),
            "expected error mentioning {key}, got: {err}"
        );

        let mask = format!("# toml-fmt: disable-file = [\"{key}\"]\n\na = 1\n");
        assert_eq!(assert_idempotent(&mask, &Config::default()), mask);
    }

    let empty_disabled = "\
# toml-fmt: disable-file = [\"expand.empty_inline_tables\"]

[tools]
empty = {}
";
    let empty_cfg = Config {
        expand: ExpandConfig {
            table_depth: Some(2),
            inline_tables: true,
            empty_inline_tables: true,
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(2),
            ..CollapseConfig::default()
        },
        ..Config::default()
    };
    assert_eq!(
        assert_idempotent(empty_disabled, &empty_cfg),
        empty_disabled
    );
}

#[test]
fn mixed_disable_file_and_node_directive_stays_stationary_at_top() {
    let input = "\
# toml-fmt: disable-file = [\"align_entries\"], quote.style = \"double\"
z = 'last'
a = 1
";
    let cfg = Config {
        sort_keys: true,
        align_entries: true,
        ..Config::default()
    };
    assert_eq!(
        assert_idempotent(input, &cfg),
        "\
# toml-fmt: disable-file = [\"align_entries\"], quote.style = \"double\"
a = 1
z = \"last\"
"
    );

    // Also test with table sorting so the header block moves across tables if not anchored.
    let tbl_input = "\
# toml-fmt: disable-file = [\"align_entries\"], quote.style = \"double\"
[z]
k = 'v'

[a]
m = 1
";
    let tbl_cfg = Config {
        sort_tables: true,
        align_entries: true,
        ..Config::default()
    };
    assert_eq!(
        assert_idempotent(tbl_input, &tbl_cfg),
        "\
# toml-fmt: disable-file = [\"align_entries\"], quote.style = \"double\"
[a]
m = 1

[z]
k = \"v\"
"
    );
}

#[test]
fn disable_sort_method_on_entry_ignores_cli_and_directive_overrides() {
    let input = "\
# toml-fmt: disable = [\"sort.method\"], sort.method = \"version_sort\"
items = [\"a10\", \"a2\", \"a1\"]
";
    let mut cfg = Config {
        sort_arrays: true,
        sort_method: SortMethod::Lexicographic,
        ..Config::default()
    };
    cfg.cli_overrides.sort_method = Some(SortMethod::VersionSort);
    assert_eq!(
        assert_idempotent(input, &cfg),
        "\
# toml-fmt: disable = [\"sort.method\"], sort.method = \"version_sort\"
items = [\"a1\", \"a10\", \"a2\"]
"
    );
}
