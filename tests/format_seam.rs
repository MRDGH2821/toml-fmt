use std::path::PathBuf;
use toml_fmt::{Config, FileContext, TomlVersion, format};

#[test]
fn formats_v1_1_multiline_inline_table_with_trailing_comma_and_comments() {
    let input = "\
# leading comment
inline = {
  a = 1, # inline comment
  b = 2,
}
";

    let output = format(input, &Config::default(), &FileContext::default()).unwrap();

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

    let output = format(input, &Config::default(), &FileContext::default()).unwrap();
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
        ("trailing comma in inline table", "inline = { a = 1, }\n"),
        (
            "trailing comma with comment in inline table",
            "inline = { a = 1, # ok\n}\n",
        ),
        ("escape \\e in basic string", "s = \"\\e\"\n"),
        ("escape \\xHH in basic string", "s = \"\\x41\"\n"),
        (
            "escape \\e in multiline basic string",
            "s = \"\"\"\\e\"\"\"\n",
        ),
        ("time without seconds", "t = 07:32\n"),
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

    let output = format(input, &config, &FileContext::default()).unwrap();
    assert_eq!(output, input);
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
