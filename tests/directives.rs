mod common;

use std::fs;

use common::{TempDir as SharedTempDir, cmd_isolated, run_stdin_isolated};
use toml_fmt::{
    ArrayOfTablesRule, ArraySortBy, Config, FileContext, KeyQuote, PartialConfig, QuoteConfig,
    QuoteStyle, SortConfig, SortMethod, SortOrder, format,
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

#[test]
fn rejects_invalid_directives_with_exit_3() {
    let dir = temp_dir("invalid");
    let xdg = temp_dir("invalid-xdg");

    let cases = [
        ("# toml-fmt:\na = 1\n", "empty"),
        ("# toml-fmt: unknown_key = true\n\na = 1\n", "unknown_key"),
        ("# toml-fmt: table_depth = -1\n\na = 1\n", "table_depth"),
        (
            "# toml-fmt: table_depth = \"two\"\n\na = 1\n",
            "table_depth",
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
        ("# toml-fmt: disabled = \"yes\"\n\na = 1\n", "disabled"),
        (
            "# toml-fmt: expand_tables = \"a.b\"\n\na = 1\n",
            "expand_tables",
        ),
        (
            "# toml-fmt: collapse_tables = [\"a..b\"]\n\na = 1\n",
            "collapse_tables",
        ),
        ("# toml-fmt: bogus = 1\na = 1\n", "bogus"),
        ("# toml-fmt: table_depth = \na = 1\n", "invalid"),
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
# toml-fmt: table_depth = 1, expand_tables = [\"a.keep\"]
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
        table_depth: Some(3),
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
# toml-fmt: table_depth = 1, expand_tables = [\"a.keep\"]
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
}

#[test]
fn doc_directive_collapse_tables_overrides_config_expand() {
    let input = "\
# toml-fmt: collapse_tables = [\"a.b\"]

[a.b]
x = 1
";
    let cfg = Config {
        table_depth: Some(3),
        expand_tables: vec!["a.b".to_owned()],
        ..Config::default()
    };
    let output = assert_idempotent(input, &cfg);
    assert_eq!(
        output,
        "\
# toml-fmt: collapse_tables = [\"a.b\"]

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
    let input =
        "# toml-fmt: disabled = true\n\n\"z\"  =  \"hello\"\narr = [3,   1,2]\n[a.b.c]\nx=1\n";
    let cfg = Config {
        table_depth: Some(1),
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
# toml-fmt: table_depth = 2
[a.b]
x = 1

[a.other]
y = 2
";
    let cfg = Config {
        table_depth: Some(1),
        ..Config::default()
    };
    let output = assert_idempotent(input, &cfg);
    assert_eq!(
        output,
        "\
[a]
other.y = 2

# toml-fmt: table_depth = 2
[a.b]
x = 1
"
    );

    let expand_input = "\
# toml-fmt: expand_tables = [\"x.y\"]
x.y.z = 1
";
    let expand_cfg = Config {
        table_depth: Some(0),
        ..Config::default()
    };
    let expand_out = assert_idempotent(expand_input, &expand_cfg);
    assert_eq!(
        expand_out,
        "\
# toml-fmt: expand_tables = [\"x.y\"]
[x.y]
z = 1
"
    );

    let collapse_input = "\
# toml-fmt: collapse_tables = [\"p.q\"]
[p.q]
val = 1
";
    let collapse_cfg = Config {
        table_depth: Some(3),
        ..Config::default()
    };
    let collapse_out = assert_idempotent(collapse_input, &collapse_cfg);
    assert_eq!(
        collapse_out,
        "\
[p]
# toml-fmt: collapse_tables = [\"p.q\"]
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
                ..ArrayOfTablesRule::default()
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

    // disabled = true on a [[...]] group skips sorting even when a rule matches.
    let disabled_input = "\
# toml-fmt: disabled = true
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
# toml-fmt: disabled = true
\"raw\" = [3,   1,2]
\"clean\" = [3, 1, 2]

# toml-fmt: disabled = true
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
clean = [1, 2, 3]
# toml-fmt: disabled = true
\"raw\" = [3,   1,2]

# toml-fmt: disabled = true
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

    // Layer 2 (XDG): table_blank_lines=2, indent_width=6, end_of_line=crlf, table_depth=3
    fs::create_dir_all(xdg.path().join("toml-fmt")).unwrap();
    fs::write(
        xdg.path().join("toml-fmt/config.toml"),
        "\
table_blank_lines = 2
indent_width = 6
end_of_line = \"crlf\"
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

    // Layer 4 (project config): indent_width=3, quote.keys="remove", quote.style="double",
    // sort_keys=true, sort_method="lexicographic", table_depth=2
    root.write(
        "proj/.config/toml-fmt.toml",
        "\
indent_width = 3
sort_keys = true
sort_method = \"lexicographic\"
table_depth = 2

[quote]
keys = \"remove\"
style = \"double\"
",
    );

    // Layer 5 (Comment Directive): overrides quote.style="single", sort_method="version_sort", table_depth=1
    let file = root.write(
        "proj/sub/data.toml",
        "\
# toml-fmt: quote.style = \"single\", sort_method = \"version_sort\", table_depth = 1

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
        "# toml-fmt: quote.style = \"single\", sort_method = \"version_sort\", table_depth = 1\n\narr = [\n   1,\n   2,\n]\nk2 = 'two'\nk10 = 'ten'\n\n\n[a]\nb.x = 'deep'\n"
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
            "--table-depth",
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
        "# toml-fmt: quote.style = \"single\", sort_method = \"version_sort\", table_depth = 1\n\narr = [\n   1,\n   2,\n]\n\"k10\" = \"ten\"\n\"k2\" = \"two\"\n\n\n[a.b]\nx = \"deep\"\n"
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
fn cli_flag_overrides_doc_disabled_directive() {
    let input = "# toml-fmt: disabled = true\n\n\"z\" = \"hello\"\n\"a\" = 1\n";
    let cfg = Config {
        cli_overrides: PartialConfig {
            sort_keys: Some(true),
            quote_keys: Some(KeyQuote::Remove),
            ..PartialConfig::default()
        },
        sort_keys: true,
        quote: QuoteConfig {
            keys: KeyQuote::Remove,
            style: QuoteStyle::Preserve,
        },
        ..Config::default()
    };
    let output = assert_idempotent(input, &cfg);
    assert_eq!(
        output,
        "# toml-fmt: disabled = true\n\na = 1\nz = \"hello\"\n"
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

# toml-fmt: disabled = true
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

# toml-fmt: disabled = true
unsorted = [3, 1, 2]

sorted = [1, 2, 3]
"
    );
}

#[test]
fn directive_nearest_ancestor_collapse_and_expand() {
    let input = "\
# toml-fmt: collapse_tables = [\"a\"], expand_tables = [\"a.b\"]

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
# toml-fmt: collapse_tables = [\"a\"], expand_tables = [\"a.b\"]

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
    let input =
        "# toml-fmt: disabled = true\n\n\"z\"  =  \"hello\"   \n\n\n\n[a]\nx = 1\n[b]\ny = 2\n";
    let cfg = Config {
        line_width: 40,
        table_blank_lines: 1,
        allowed_blank_lines: 2,
        align_entries: true,
        trim_trailing_whitespace: true,
        insert_final_newline: true,
        cli_overrides: PartialConfig {
            line_width: Some(40),
            ..PartialConfig::default()
        },
        ..Config::default()
    };
    let output = assert_idempotent(input, &cfg);
    assert_eq!(output, input);

    // Table-level disabled = true skips unrelated passes when CLI passes --line-width,
    // while still honoring matching CLI flags like --align-entries.
    let tbl_input = "\
# toml-fmt: disabled = true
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
    assert!(
        tbl_out.contains("a      =  1") || tbl_out.contains("a      = 1"),
        "expected --align-entries to align [keep]:\n{tbl_out}"
    );
    assert!(
        tbl_out.contains("2\n\n\nb = 3"),
        "expected unrelated blank lines untouched inside disabled [keep]:\n{tbl_out}"
    );

    // Missing final newline preserved when doc is disabled and CLI did not pass --insert-final-newline.
    let no_nl_input = "# toml-fmt: disabled = true\n\na = 1";
    let no_nl_out = assert_idempotent(no_nl_input, &cfg);
    assert_eq!(no_nl_out, no_nl_input);

    // CRLF preserved when doc is disabled and CLI did not pass --end-of-line.
    let crlf_input = "# toml-fmt: disabled = true\r\n\r\na = 1\r\n";
    let crlf_cfg = Config {
        end_of_line: toml_fmt::EndOfLine::Lf,
        cli_overrides: PartialConfig {
            line_width: Some(40),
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
    let cfg = Config {
        sort: SortConfig {
            array_of_tables: vec![ArrayOfTablesRule {
                path: "$.items".to_owned(),
                by: ArraySortBy::Key("name".to_owned()),
                order: SortOrder::Ascending,
                ..ArrayOfTablesRule::default()
            }],
        },
        ..Config::default()
    };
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

    // A `disabled = true` directive on element 1 must NOT disable sorting the whole [[items]] group.
    let disable_second = "\
[[items]]
name = \"z\"

# toml-fmt: disabled = true
[[items]]
name = \"a\"
";
    let sorted_out = format(disable_second, &cfg, &FileContext::default()).unwrap();
    assert!(
        sorted_out.find("name = \"a\"").unwrap() < sorted_out.find("name = \"z\"").unwrap(),
        "directive on element 1 must not disable group sorting:\n{sorted_out}"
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
    let reshape_cfg = Config {
        table_depth: Some(1),
        ..Config::default()
    };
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
