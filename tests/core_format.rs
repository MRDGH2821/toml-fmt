mod common;

use common::fmt_with;
use toml_fmt::{Config, EndOfLine, IndentSize, IndentStyle, MaxLineLength, TomlVersion};

#[test]
fn max_line_length_off_disables_wrapping_and_is_idempotent() {
    let cfg = Config {
        max_line_length: MaxLineLength::Off,
        ..Config::default()
    };
    let input = "arr = [\"alpha\", \"beta\", \"gamma\", \"delta\", \"epsilon\", \"zeta\", \"eta\", \"theta\", \"iota\"]\n";
    let out = fmt_with(input, &cfg);
    assert_eq!(out, input);
    assert_eq!(fmt_with(&out, &cfg), out);

    // Inline table also stays single line when max_line_length = "off".
    let inline = "t = { alpha = 1, beta = 2, gamma = 3, delta = 4, epsilon = 5, zeta = 6, eta = 7, theta = 8 }\n";
    assert_eq!(fmt_with(inline, &cfg), inline);
}

#[test]
fn indent_size_tab_and_numeric_tab_width_resolution() {
    let dir = common::TempDir::new("toml-fmt-core-indent", "tab-resolution");
    let file = dir.write("a.toml", "a = 1\n");

    // Numeric indent_size sets default tab_width when tab_width is unset.
    let numeric = toml_fmt::resolve_config(
        Some(&file),
        None,
        &toml_fmt::PartialConfig {
            indent_size: Some(IndentSize::Spaces(4)),
            ..toml_fmt::PartialConfig::default()
        },
    )
    .unwrap();
    assert_eq!(numeric.indent_size, IndentSize::Spaces(4));
    assert_eq!(numeric.tab_width, 4);
    assert_eq!(numeric.effective_indent_width(), 4);

    // indent_size = "tab" with unset tab_width falls back to 2.
    let tab_default = toml_fmt::resolve_config(
        Some(&file),
        None,
        &toml_fmt::PartialConfig {
            indent_size: Some(IndentSize::Tab),
            ..toml_fmt::PartialConfig::default()
        },
    )
    .unwrap();
    assert_eq!(tab_default.indent_size, IndentSize::Tab);
    assert_eq!(tab_default.tab_width, 2);
    assert_eq!(tab_default.effective_indent_width(), 2);

    // indent_size = "tab" with explicit tab_width resolves effective width from tab_width.
    let tab_explicit = toml_fmt::resolve_config(
        Some(&file),
        None,
        &toml_fmt::PartialConfig {
            indent_size: Some(IndentSize::Tab),
            tab_width: Some(6),
            ..toml_fmt::PartialConfig::default()
        },
    )
    .unwrap();
    assert_eq!(tab_explicit.indent_size, IndentSize::Tab);
    assert_eq!(tab_explicit.tab_width, 6);
    assert_eq!(tab_explicit.effective_indent_width(), 6);
}

#[test]
fn core_config_defaults_match_spec() {
    let cfg = Config::default();
    assert_eq!(cfg.toml_version, TomlVersion::V1_1_0);
    assert_eq!(cfg.indent_style, IndentStyle::Space);
    assert_eq!(cfg.indent_size, IndentSize::Spaces(2));
    assert_eq!(cfg.tab_width, 2);
    assert_eq!(cfg.max_line_length, MaxLineLength::Columns(80));
    assert!(cfg.respect_editorconfig);
    assert_eq!(cfg.end_of_line, EndOfLine::Auto);
    assert!(cfg.insert_final_newline);
    assert!(cfg.array_trailing_comma);
    assert_eq!(cfg.table_blank_lines, 1);
    assert_eq!(cfg.allowed_blank_lines, 2);
    assert!(!cfg.align_entries);
    assert!(!cfg.align_comments);
    assert!(!cfg.trim_trailing_whitespace);
}

#[test]
fn end_of_line_auto_detects_crlf_and_defaults_to_lf_on_tie() {
    let cfg = Config::default();

    // More CRLF than LF -> CRLF
    let crlf_majority = "a = 1\r\nb = 2\r\nc = 3\n";
    assert_eq!(fmt_with(crlf_majority, &cfg), "a = 1\r\nb = 2\r\nc = 3\r\n");

    // Tie (1 CRLF, 1 LF) -> LF
    let tie = "a = 1\r\nb = 2\n";
    assert_eq!(fmt_with(tie, &cfg), "a = 1\nb = 2\n");

    // New/single line without newline -> LF
    assert_eq!(fmt_with("a = 1", &cfg), "a = 1\n");

    // Explicit LF converts CRLF
    let lf_cfg = Config {
        end_of_line: EndOfLine::Lf,
        ..Config::default()
    };
    assert_eq!(fmt_with("a = 1\r\nb = 2\r\n", &lf_cfg), "a = 1\nb = 2\n");

    // Explicit CRLF converts LF
    let crlf_cfg = Config {
        end_of_line: EndOfLine::Crlf,
        ..Config::default()
    };
    assert_eq!(fmt_with("a = 1\nb = 2\n", &crlf_cfg), "a = 1\r\nb = 2\r\n");
}

#[test]
fn insert_final_newline_true_and_false() {
    let with_nl = Config {
        insert_final_newline: true,
        ..Config::default()
    };
    assert_eq!(fmt_with("a = 1", &with_nl), "a = 1\n");
    assert_eq!(fmt_with("a = 1\n\n\n", &with_nl), "a = 1\n");
    assert_eq!(fmt_with("", &with_nl), "");

    let no_nl = Config {
        insert_final_newline: false,
        ..Config::default()
    };
    assert_eq!(fmt_with("a = 1\n", &no_nl), "a = 1");
    assert_eq!(fmt_with("a = 1\r\n", &no_nl), "a = 1");
}

#[test]
fn trim_trailing_whitespace_preserves_multiline_strings() {
    let input = "s = \"\"\"\nhello   \nworld\t\n\"\"\"\n# trailing comment   \n";

    let trimmed = fmt_with(
        input,
        &Config {
            trim_trailing_whitespace: true,
            ..Config::default()
        },
    );
    assert_eq!(
        trimmed,
        "s = \"\"\"\nhello   \nworld\t\n\"\"\"\n# trailing comment\n"
    );

    let kept = fmt_with(
        input,
        &Config {
            trim_trailing_whitespace: false,
            ..Config::default()
        },
    );
    assert_eq!(kept, input);
}

#[test]
fn arrays_respect_line_width_trailing_comma_and_comments() {
    // Short array without trailing comma stays single-line
    let cfg = Config {
        max_line_length: MaxLineLength::Columns(30),
        ..Config::default()
    };
    assert_eq!(fmt_with("arr = [1, 2, 3]\n", &cfg), "arr = [1, 2, 3]\n");

    // Multiline array without trailing comma and fitting within line_width folds to single-line
    assert_eq!(
        fmt_with("arr = [\n  1,\n  2,\n  3\n]\n", &cfg),
        "arr = [1, 2, 3]\n"
    );

    // Trailing comma keeps array multiline
    assert_eq!(
        fmt_with("arr = [\n1,\n2,\n]\n", &cfg),
        "arr = [\n  1,\n  2,\n]\n"
    );
    assert_eq!(
        fmt_with("arr = [1, 2,]\n", &cfg),
        "arr = [\n  1,\n  2,\n]\n"
    );

    // Array exceeding line_width expands with trailing comma
    assert_eq!(
        fmt_with("arr = [\"alpha\", \"beta\", \"gamma\", \"delta\"]\n", &cfg),
        "arr = [\n  \"alpha\",\n  \"beta\",\n  \"gamma\",\n  \"delta\",\n]\n"
    );

    // array_trailing_comma = false omits trailing comma on multiline arrays
    let no_comma = Config {
        max_line_length: MaxLineLength::Columns(20),
        array_trailing_comma: false,
        ..Config::default()
    };
    assert_eq!(
        fmt_with("arr = [\"alpha\", \"beta\", \"gamma\"]\n", &no_comma),
        "arr = [\n  \"alpha\",\n  \"beta\",\n  \"gamma\"\n]\n"
    );
    // Short array with trailing comma collapses when array_trailing_comma = false (idempotent)
    assert_eq!(
        fmt_with("arr = [\n  1,\n  2,\n]\n", &no_comma),
        "arr = [1, 2]\n"
    );

    // Comments inside array keep it multiline and preserve comments
    let with_comment = "arr = [\n  1, # first\n  2,\n]\n";
    assert_eq!(fmt_with(with_comment, &cfg), with_comment);
    assert_eq!(
        fmt_with(with_comment, &no_comma),
        "arr = [\n  1, # first\n  2\n]\n"
    );
}

#[test]
fn inline_tables_v1_1_stay_single_line_unless_trailing_comma_or_line_width() {
    let cfg = Config {
        max_line_length: MaxLineLength::Columns(40),
        ..Config::default()
    };

    // Single-line fits -> stays single-line
    assert_eq!(
        fmt_with("t = { a = 1, b = 2 }\n", &cfg),
        "t = { a = 1, b = 2 }\n"
    );

    // Multiline without trailing comma that fits -> folds to single-line
    assert_eq!(
        fmt_with("t = {\n  a = 1,\n  b = 2\n}\n", &cfg),
        "t = { a = 1, b = 2 }\n"
    );

    // Multiline with trailing comma -> stays multiline with trailing comma
    let multi = "t = {\n  a = 1,\n  b = 2,\n}\n";
    assert_eq!(fmt_with(multi, &cfg), multi);

    // Single-line with trailing comma -> expands multiline with trailing comma
    assert_eq!(fmt_with("t = { a = 1, b = 2, }\n", &cfg), multi);

    // Exceeds line_width -> expands multiline with trailing comma
    assert_eq!(
        fmt_with(
            "settings = { host = \"localhost\", port = 8080, debug = true }\n",
            &cfg
        ),
        "settings = {\n  host = \"localhost\",\n  port = 8080,\n  debug = true,\n}\n"
    );

    // Comments inside inline table preserve multiline layout
    let commented = "t = {\n  a = 1, # keep\n  b = 2,\n}\n";
    assert_eq!(fmt_with(commented, &cfg), commented);

    // Empty inline table stays `{}`
    assert_eq!(fmt_with("empty = {}\n", &cfg), "empty = {}\n");
}

#[test]
fn inline_tables_v1_0_0_never_emit_multiline_or_trailing_comma() {
    let cfg = Config {
        toml_version: TomlVersion::V1_0_0,
        max_line_length: MaxLineLength::Columns(20),
        ..Config::default()
    };

    let input = "settings = { host = \"localhost\", port = 8080, debug = true }\n";
    let out = fmt_with(input, &cfg);
    assert_eq!(out, input);
    assert!(!out.contains(", }"));
    assert!(!out.contains(",}"));
}

#[test]
fn table_blank_lines_and_allowed_blank_lines() {
    let input = "a = 1\n\n\n\nb = 2\n[one]\nx = 1\n[two]\ny = 2\n\n\n\n# sec\n[three]\nz = 3\n";

    let default_cfg = Config::default();
    assert_eq!(
        fmt_with(input, &default_cfg),
        "a = 1\n\n\nb = 2\n\n[one]\nx = 1\n\n[two]\ny = 2\n\n# sec\n[three]\nz = 3\n"
    );

    let tight = Config {
        table_blank_lines: 0,
        allowed_blank_lines: 1,
        ..Config::default()
    };
    assert_eq!(
        fmt_with(input, &tight),
        "a = 1\n\nb = 2\n[one]\nx = 1\n[two]\ny = 2\n# sec\n[three]\nz = 3\n"
    );

    let airy = Config {
        table_blank_lines: 2,
        allowed_blank_lines: 2,
        ..Config::default()
    };
    assert_eq!(
        fmt_with("a = 1\n[one]\nx = 1\n", &airy),
        "a = 1\n\n\n[one]\nx = 1\n"
    );
}

#[test]
fn align_entries_aligns_equals_within_blank_line_groups() {
    let cfg = Config {
        align_entries: true,
        ..Config::default()
    };
    let input = "\
a = 1
longer = 2
mid = 3

x = 10
very_long = 20
# comment breaks group
b = 1
long_b = 2
";
    let expected = "\
a      = 1
longer = 2
mid    = 3

x         = 10
very_long = 20
# comment breaks group
b      = 1
long_b = 2
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn align_comments_aligns_trailing_comments_without_touching_strings() {
    let cfg = Config {
        align_comments: true,
        ..Config::default()
    };
    let input = "\
a = 1 # one
longer = \"# not a comment\" # two
b = 3 # three

c = 4 # separate group
";
    let expected = "\
a = 1                      # one
longer = \"# not a comment\" # two
b = 3                      # three

c = 4 # separate group
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn align_entries_and_comments_together() {
    let cfg = Config {
        align_entries: true,
        align_comments: true,
        ..Config::default()
    };
    let input = "\
a = 1 # first
longer = 200 # second
";
    let expected = "\
a      = 1   # first
longer = 200 # second
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn tab_indentation_applies_to_nested_arrays_and_inline_tables() {
    let cfg = Config {
        indent_style: IndentStyle::Tab,
        indent_size: IndentSize::Spaces(4),
        max_line_length: MaxLineLength::Columns(24),
        ..Config::default()
    };
    let input = "outer = [{ alpha = \"one\", beta = \"two\" }]\n";
    let expected = "\
outer = [
\t{
\t\talpha = \"one\",
\t\tbeta = \"two\",
\t},
]
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn array_of_tables_respects_table_blank_lines_and_comments() {
    let input = "\
# first item
[[items]]
name = \"a\"
[[items]]
name = \"b\"



# second comment
[[items]]
name = \"c\"
";
    let expected = "\
# first item
[[items]]
name = \"a\"

[[items]]
name = \"b\"

# second comment
[[items]]
name = \"c\"
";
    assert_eq!(fmt_with(input, &Config::default()), expected);
}

#[test]
fn crlf_applies_cleanly_to_multiline_arrays_and_tables() {
    let cfg = Config {
        end_of_line: EndOfLine::Crlf,
        max_line_length: MaxLineLength::Columns(20),
        ..Config::default()
    };
    let input = "arr = [\"alpha\", \"beta\", \"gamma\"]\n[sec]\nx = 1\n";
    let expected =
        "arr = [\r\n  \"alpha\",\r\n  \"beta\",\r\n  \"gamma\",\r\n]\r\n\r\n[sec]\r\nx = 1\r\n";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn align_entries_supports_dotted_keys() {
    let cfg = Config {
        align_entries: true,
        ..Config::default()
    };
    let input = "a = 1\nb.c.d = 2\nxy = 3\n";
    let expected = "a     = 1\nb.c.d = 2\nxy    = 3\n";
    assert_eq!(fmt_with(input, &cfg), expected);
}
