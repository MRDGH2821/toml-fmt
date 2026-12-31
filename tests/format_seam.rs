mod common;

use common::{aot_name_sort_config, fmt_with};
use std::path::PathBuf;
use toml_fmt::{
    CollapseConfig, Config, ExpandConfig, FileContext, KeyQuote, QuoteConfig, QuoteStyle,
    SortMethod, TomlVersion, format,
};

#[test]
fn formats_v1_1_multiline_inline_table_with_trailing_comma_and_comments() {
    let input = "\
# leading comment
inline = {
  a = 1, # inline comment
  b = 2,
}
";

    let output = fmt_with(input, &Config::default());

    assert_eq!(output, input);
}

#[test]
fn accepts_v1_1_only_syntax_by_default() {
    let input = "\
escape = \"\\e\"
hex = \"\\x41\"
time = 07:32
dt = 1979-05-27T07:32Z
ldt = 1979-05-27T07:32
inline = {
  a = 1,
}
";

    let output = fmt_with(input, &Config::default());
    assert_eq!(output, input);
}

#[test]
fn rejects_v1_1_syntax_when_toml_version_is_v1_0_0() {
    let config = Config {
        toml_version: TomlVersion::V1_0_0,
        ..Config::default()
    };

    let cases = [
        ("multiline inline table", "inline = {\n  a = 1\n}\n"),
        (
            "newline in inline table after multiline array",
            "inline = { a = [\n  1\n],\n  b = 2 }\n",
        ),
        (
            "multiline inline table inside multiline array",
            "outer = { a = [\n  {\n    b = 1\n  }\n] }\n",
        ),
        ("trailing comma in inline table", "inline = { a = 1, }\n"),
        (
            "trailing comma after multiline array in inline table",
            "inline = { a = [\n  1,\n], }\n",
        ),
        (
            "trailing comma in nested inline table inside multiline array",
            "outer = { a = [\n  { b = 1, }\n] }\n",
        ),
        (
            "trailing comma with comment in inline table",
            "inline = { a = 1, # ok\n}\n",
        ),
        ("escape \\e in basic string", "s = \"\\e\"\n"),
        (
            "escape \\e inside multiline array in inline table",
            "x = { a = [\n  \"\\e\"\n] }\n",
        ),
        ("escape \\xHH in basic string", "s = \"\\x41\"\n"),
        (
            "escape \\e in multiline basic string",
            "s = \"\"\"\\e\"\"\"\n",
        ),
        ("time without seconds", "t = 07:32\n"),
        (
            "time without seconds inside multiline array in inline table",
            "x = { a = [\n  07:32\n] }\n",
        ),
        (
            "offset datetime without seconds",
            "dt = 1979-05-27T07:32Z\n",
        ),
        ("local datetime without seconds", "ldt = 1979-05-27 07:32\n"),
    ];

    for (name, input) in cases {
        let err = format(input, &config, &FileContext::default())
            .expect_err(&format!("expected v1.0.0 rejection for {name}"));
        assert!(
            err.to_string().contains("v1.0.0"),
            "expected v1.0.0 mention for {name}, got: {err}"
        );
    }

    let err = format(
        "inline = { a = [\n  1\n],\n  b = 2 }\n",
        &config,
        &FileContext::default(),
    )
    .unwrap_err();
    assert!(
        err.to_string()
            .contains("multiline inline tables are not allowed in TOML v1.0.0"),
        "unexpected error: {err}"
    );
}

#[test]
fn accepts_valid_v1_0_0_without_false_positives() {
    let config = Config {
        toml_version: TomlVersion::V1_0_0,
        ..Config::default()
    };
    let input = "\
# comment with { and \\e and \\x41 and 07:32
literal = '\\e \\x41 { a = 1, }'
ml_literal = '''
\\e \\x41
{ a = 1, }
'''
escaped_backslash = \"\\\\e \\\\x41\"
inline = { a = 1, b = \"hello, }\" }
time = 07:32:00
dt = 1979-05-27T07:32:00Z
ldt = 1979-05-27T07:32:00
date = 1979-05-27
";

    let output = fmt_with(input, &config);
    assert_eq!(output, input);
}

#[test]
fn accepts_v1_0_0_multiline_arrays_inside_inline_tables() {
    let config = Config {
        toml_version: TomlVersion::V1_0_0,
        ..Config::default()
    };
    let cases = [
        ("minimal", "x = { a = [\n  1\n] }\n"),
        (
            "zensical nav",
            "nav = [\n  { Home = \"index.md\" },\n  { Tutorials = [\n    { \"Create Your First Project\" = \"tutorials/first-project.md\" },\n    { \"Use the Agent Plugin\" = \"tutorials/using-agent-plugin.md\" }\n  ] }\n]\n",
        ),
        (
            "nested arrays",
            "x = { a = [\n  [\n    1,\n    2,\n  ],\n] }\n",
        ),
        (
            "inline table inside array inside inline table",
            "x = { a = [\n  { b = [\n    1,\n    2,\n  ] },\n] }\n",
        ),
        (
            "comments strings escapes and delimiters",
            "x = { a = [\n  # comment with ] } , { [\n  \"basic ] } , \\\" #\\\\\",\n  'literal ] } , { [ #',\n  \"\"\"\n  multiline ] } , { [\n  \"\"\",\n  '''\n  ml literal ] } , { [\n  ''',\n  { k = \"v, }\" }, # trailing ] } {\n] }\n",
        ),
        (
            "sibling inline table after multiline array",
            "x = { a = [\n  1,\n], b = { c = [\n  2,\n] } }\n",
        ),
    ];

    for (name, input) in cases {
        let once = format(input, &config, &FileContext::default())
            .unwrap_or_else(|err| panic!("expected v1.0.0 accept for {name}, got: {err}"));
        let twice = format(&once, &config, &FileContext::default())
            .unwrap_or_else(|err| panic!("output for {name} was not valid v1.0.0: {err}\n{once}"));
        assert_eq!(once, twice, "not idempotent for {name}");
    }
}

#[test]
fn returns_error_with_path_context_for_invalid_toml() {
    let ctx = FileContext {
        path: Some(PathBuf::from("broken.toml")),
    };

    let err = format("a = [1, 2", &Config::default(), &ctx).unwrap_err();
    assert!(
        err.to_string().contains("broken.toml"),
        "expected path in error, got: {err}"
    );
}

#[test]
fn formatting_is_idempotent() {
    let fixtures = [
        "# header\na = 1\nb = \"two\"\n",
        "[server]\n# host comment\nhost = \"localhost\"\nport = 8080 # inline\n",
        "[[items]]\nname = \"first\"\n\n[[items]]\nname = \"second\"\n",
        "a.b.c = 1\ninline = {\n  x = 1,\n  y = 2,\n}\n",
        "empty = {}\narr = [\n  1,\n  2,\n]\n",
    ];

    for fixture in fixtures {
        let once = format(fixture, &Config::default(), &FileContext::default()).unwrap();
        let twice = format(&once, &Config::default(), &FileContext::default()).unwrap();
        assert_eq!(once, twice, "not idempotent for:\n{fixture}");
    }
}

#[test]
fn formatting_matrix_is_idempotent_and_preserves_headers() {
    let aot_rule = aot_name_sort_config();
    let all_sorts_and_reshape = Config {
        sort_keys: true,
        sort_tables: true,
        sort_arrays: true,
        sort_inline_tables: true,
        sort_method: SortMethod::VersionSort,
        expand: ExpandConfig {
            table_depth: Some(1),
            ..ExpandConfig::default()
        },
        collapse: CollapseConfig {
            table_depth: Some(1),
            ..CollapseConfig::default()
        },
        sort: aot_rule.sort.clone(),
        ..Config::default()
    };
    let quote_single = Config {
        quote: QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Single,
        },
        ..aot_rule.clone()
    };
    let configs = [
        ("default", Config::default()),
        ("aot_rule", aot_rule),
        ("all_sorts_and_reshape", all_sorts_and_reshape),
        ("quote_single", quote_single),
    ];
    let fixtures = [
        (
            "adjacent schema header",
            "\
#:schema https://example.com/schema.json
[[items]]
name = \"z\"

[[items]]
name = \"a\"
",
            Some("#:schema https://example.com/schema.json"),
        ),
        (
            "schema header and document directive",
            "\
#:schema https://example.com/schema.json

# toml-fmt: expand.table_depth = 1, collapse.table_depth = 1, sort_method = \"version_sort\"

[server.tls]
enabled = true
",
            Some("#:schema https://example.com/schema.json"),
        ),
        (
            "group directive on array of tables",
            "\
# toml-fmt: array_tables_order = \"ascending\"
[[items]]
name = \"z\"

[[items]]
name = \"a\"
",
            Some("# toml-fmt: array_tables_order = \"ascending\""),
        ),
        (
            "element-scoped ordinary directive",
            "\
[[items]]
name = \"z\"

# toml-fmt: quote.style = \"single\"
[[items]]
name = \"a\"

[[items]]
name = \"c\"
",
            None,
        ),
        (
            "element-scoped disable",
            "\
[[items]]
name = \"z\"

# toml-fmt: disable = [\"quote.style\"]
[[items]]
name = \"a\"

[[items]]
name = \"c\"
",
            None,
        ),
        (
            "document disable mask",
            "\
# toml-fmt: disable-file = [\"sort_keys\", \"quote.style\"]

[items]
z = 1
a = 2
",
            Some("# toml-fmt: disable-file = [\"sort_keys\", \"quote.style\"]"),
        ),
    ];

    for (config_name, config) in &configs {
        for (fixture_name, input, expected_first_line) in fixtures {
            let output = fmt_with(input, config);
            if let Some(expected) = expected_first_line {
                assert_eq!(
                    output.lines().next(),
                    Some(expected),
                    "{fixture_name} under {config_name} moved its leading comment"
                );
            }
            for comment in input.lines().filter(|line| {
                line.trim_start().starts_with("#:") || line.trim_start().starts_with("# toml-fmt:")
            }) {
                let expected_count = input
                    .lines()
                    .filter(|line| line.trim_start() == comment.trim_start())
                    .count();
                let actual_count = output
                    .lines()
                    .filter(|line| line.trim_start() == comment.trim_start())
                    .count();
                assert_eq!(
                    actual_count, expected_count,
                    "{fixture_name} under {config_name} changed the count of {comment:?}"
                );
            }
        }
    }
}
