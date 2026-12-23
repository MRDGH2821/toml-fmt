use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use toml_fmt::{Config, FileContext, KeyQuote, QuoteConfig, QuoteStyle, TomlVersion, format};

const BIN: &str = env!("CARGO_BIN_EXE_toml-fmt");

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "toml-fmt-quoting-test-{}-{}-{name}",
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

fn run_stdin_isolated(xdg: &Path, cwd: &Path, args: &[&str], input: &str) -> std::process::Output {
    let mut child = Command::new(BIN)
        .env("XDG_CONFIG_HOME", xdg)
        .env("HOME", xdg)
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

fn fmt_with(input: &str, config: &Config) -> String {
    let out = format(input, config, &FileContext::default()).unwrap();
    let again = format(&out, config, &FileContext::default()).unwrap();
    assert_eq!(out, again, "formatting is not idempotent for:\n{input:?}");
    out
}

#[test]
fn quote_config_defaults_to_preserve() {
    let cfg = Config::default();
    assert_eq!(cfg.quote.keys, KeyQuote::Preserve);
    assert_eq!(cfg.quote.style, QuoteStyle::Preserve);
    assert_eq!(
        cfg.quote,
        QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Preserve,
        }
    );
}

#[test]
fn unquotes_bare_safe_keys_in_all_four_positions() {
    let input = "\
\"top_key\" = 1
'single-key' = 2
\"a\".'b'.\"c_1\" = 3
inline = { \"x\" = 1, 'y-2' = 2, \"d\".'e' = 3 }

[\"sec\".'sub-1']
\"val\" = 10

[[\"items\".'entry']]
\"name\" = \"one\"
";
    let expected = "\
top_key = 1
single-key = 2
a.b.c_1 = 3
inline = { x = 1, y-2 = 2, d.e = 3 }

[sec.sub-1]
val = 10

[[items.entry]]
name = \"one\"
";

    let remove = Config {
        quote: QuoteConfig {
            keys: KeyQuote::Remove,
            ..QuoteConfig::default()
        },
        ..Config::default()
    };
    assert_eq!(fmt_with(input, &remove), expected);

    // Default preserve keeps all quotes untouched.
    assert_eq!(fmt_with(input, &Config::default()), input);
}

#[test]
fn non_bare_keys_keep_quotes_and_follow_quote_style() {
    let input = "\
\"\" = 1
\"a.b\" = 2
\"with space\" = 3
\"punctuation!\" = 4
\"café\" = 5
'single space' = 6
'say \"hi\"' = 7
\"it's\" = 8
\"bare_ok\" = 9
plain = 10

[\"sec.one\".'sub two']
\"a/b\" = 11

[[\"list item\"]]
\"k:v\" = 12

inline = { \"m.n\" = 1, 'p q' = 2 }
";

    let remove_single = Config {
        quote: QuoteConfig {
            keys: KeyQuote::Remove,
            style: QuoteStyle::Single,
        },
        ..Config::default()
    };
    assert_eq!(
        fmt_with(input, &remove_single),
        "\
'' = 1
'a.b' = 2
'with space' = 3
'punctuation!' = 4
'café' = 5
'single space' = 6
'say \"hi\"' = 7
\"it's\" = 8
bare_ok = 9
plain = 10

['sec.one'.'sub two']
'a/b' = 11

[['list item']]
'k:v' = 12

inline = { 'm.n' = 1, 'p q' = 2 }
"
    );

    let preserve_double = Config {
        quote: QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Double,
        },
        ..Config::default()
    };
    assert_eq!(
        fmt_with(input, &preserve_double),
        "\
\"\" = 1
\"a.b\" = 2
\"with space\" = 3
\"punctuation!\" = 4
\"café\" = 5
\"single space\" = 6
\"say \\\"hi\\\"\" = 7
\"it's\" = 8
\"bare_ok\" = 9
plain = 10

[\"sec.one\".\"sub two\"]
\"a/b\" = 11

[[\"list item\"]]
\"k:v\" = 12

inline = { \"m.n\" = 1, \"p q\" = 2 }
"
    );

    // When quote.keys = preserve and quote.style = single, bare-safe quoted keys stay untouched
    // while non-bare keys follow quote.style.
    let preserve_single = Config {
        quote: QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Single,
        },
        ..Config::default()
    };
    assert_eq!(
        fmt_with(
            "\"bare_ok\" = 1\n\"a.b\" = 2\nplain = 3\n",
            &preserve_single
        ),
        "\"bare_ok\" = 1\n'a.b' = 2\nplain = 3\n"
    );
}

#[test]
fn quote_style_normalizes_string_values_without_unquoting_and_preserves_escapes() {
    let input = "\
b = \"true\"
n = \"42\"
f = '3.14'
word = \"hello\"
empty = \"\"
arr = [\"a\", 'b', [\"c\"]]
inline = { k = \"v\", l = 'w' }
apostrophe = \"it's\"
double_quote = 'say \"hi\"'
win_path = \"C:\\\\Users\\\\name\"
lit_path = 'C:\\new\\path'
tab_esc = \"a\\tb\"
tab_lit = 'a\tb'
nl = \"line1\\nline2\"
esc_v11 = \"\\e\"
hex_v11 = \"\\x41\"
";

    let single = Config {
        quote: QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Single,
        },
        ..Config::default()
    };
    let out_single = fmt_with(input, &single);
    assert_eq!(
        out_single,
        "\
b = 'true'
n = '42'
f = '3.14'
word = 'hello'
empty = ''
arr = ['a', 'b', ['c']]
inline = { k = 'v', l = 'w' }
apostrophe = \"it's\"
double_quote = 'say \"hi\"'
win_path = 'C:\\Users\\name'
lit_path = 'C:\\new\\path'
tab_esc = \"a\\tb\"
tab_lit = 'a\tb'
nl = \"line1\\nline2\"
esc_v11 = \"\\e\"
hex_v11 = 'A'
"
    );

    let double = Config {
        quote: QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Double,
        },
        ..Config::default()
    };
    let out_double = fmt_with(input, &double);
    assert_eq!(
        out_double,
        "\
b = \"true\"
n = \"42\"
f = \"3.14\"
word = \"hello\"
empty = \"\"
arr = [\"a\", \"b\", [\"c\"]]
inline = { k = \"v\", l = \"w\" }
apostrophe = \"it's\"
double_quote = \"say \\\"hi\\\"\"
win_path = \"C:\\\\Users\\\\name\"
lit_path = \"C:\\\\new\\\\path\"
tab_esc = \"a\\tb\"
tab_lit = \"a\\tb\"
nl = \"line1\\nline2\"
esc_v11 = \"\\e\"
hex_v11 = \"\\x41\"
"
    );

    // Every string value must decode identically before and after normalization, and remain strings.
    let orig_doc: toml_edit::DocumentMut = input.parse().unwrap();
    let single_doc: toml_edit::DocumentMut = out_single.parse().unwrap();
    let double_doc: toml_edit::DocumentMut = out_double.parse().unwrap();
    for key in [
        "b",
        "n",
        "f",
        "word",
        "empty",
        "apostrophe",
        "double_quote",
        "win_path",
        "lit_path",
        "tab_esc",
        "tab_lit",
        "nl",
        "esc_v11",
        "hex_v11",
    ] {
        let orig = orig_doc[key].as_str().expect("original must be string");
        assert_eq!(single_doc[key].as_str(), Some(orig), "single key {key}");
        assert_eq!(double_doc[key].as_str(), Some(orig), "double key {key}");
    }
}

#[test]
fn v1_0_0_quote_normalization_never_emits_v1_1_escapes() {
    let input = "esc = '\\e'\nhex = '\\x41'\nplain = 'hello'\n";
    let cfg = Config {
        toml_version: TomlVersion::V1_0_0,
        quote: QuoteConfig {
            keys: KeyQuote::Remove,
            style: QuoteStyle::Double,
        },
        ..Config::default()
    };
    let out = fmt_with(input, &cfg);
    assert_eq!(
        out,
        "esc = \"\\\\e\"\nhex = \"\\\\x41\"\nplain = \"hello\"\n"
    );

    let doc: toml_edit::DocumentMut = out.parse().unwrap();
    assert_eq!(doc["esc"].as_str(), Some("\\e"));
    assert_eq!(doc["hex"].as_str(), Some("\\x41"));
    assert_eq!(doc["plain"].as_str(), Some("hello"));
}

#[test]
fn multiline_strings_normalize_safely_and_round_trip() {
    let input = "\
basic_nl = \"\"\"
hello
world
\"\"\"
basic_inline = \"\"\"foo
bar\"\"\"
lit_triple_dq = '''
a\"\"\"b
'''
lit_end_dq = '''
ends with \"'''
lit_leading_blank = '''

leading blank
'''
basic_triple_sq = \"\"\"
it has ''' inside
\"\"\"
basic_end_sq = \"\"\"trailing '\"\"\"
basic_cont = \"\"\"
line \\
continued
\"\"\"
basic_ctrl = \"\"\"
has\\ttab
\"\"\"
lit_tab = '''
has\ttab
'''
";

    let single = Config {
        quote: QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Single,
        },
        ..Config::default()
    };
    let out_single = fmt_with(input, &single);
    assert!(out_single.contains("basic_nl = '''\nhello\nworld\n'''"));
    assert!(out_single.contains("basic_inline = '''foo\nbar'''"));
    assert!(out_single.contains("basic_triple_sq = \"\"\"\nit has ''' inside\n\"\"\""));
    assert!(out_single.contains("basic_end_sq = \"\"\"trailing '\"\"\""));
    assert!(out_single.contains("basic_cont = \"\"\"\nline \\\ncontinued\n\"\"\""));
    assert!(out_single.contains("basic_ctrl = \"\"\"\nhas\\ttab\n\"\"\""));

    let double = Config {
        quote: QuoteConfig {
            keys: KeyQuote::Preserve,
            style: QuoteStyle::Double,
        },
        ..Config::default()
    };
    let out_double = fmt_with(input, &double);
    assert!(out_double.contains("lit_triple_dq = \"\"\"\na\"\"\\\"b\n\"\"\""));
    assert!(out_double.contains("lit_end_dq = \"\"\"\nends with \\\"\"\"\""));
    assert!(out_double.contains("lit_leading_blank = \"\"\"\n\nleading blank\n\"\"\""));
    assert!(out_double.contains("lit_tab = \"\"\"\nhas\\ttab\n\"\"\""));

    let orig_doc: toml_edit::DocumentMut = input.parse().unwrap();
    let single_doc: toml_edit::DocumentMut = out_single.parse().unwrap();
    let double_doc: toml_edit::DocumentMut = out_double.parse().unwrap();
    for (k, _) in orig_doc.iter() {
        let orig = orig_doc[k].as_str().unwrap();
        assert_eq!(single_doc[k].as_str(), Some(orig), "single key {k}");
        assert_eq!(double_doc[k].as_str(), Some(orig), "double key {k}");
    }
}

#[test]
fn preserves_comments_and_aligns_using_normalized_key_widths() {
    let input = "\
# leading root comment
\"a\" = 'one' # inline one
longer_key = \"two\" # inline two

# section comment
[\"sec\".'sub'] # header comment
\"x\" = \"val\" # value comment
inline = {
  \"k\" = \"v\", # inside inline
  'other' = 'w',
}
";
    let cfg = Config {
        align_entries: true,
        quote: QuoteConfig {
            keys: KeyQuote::Remove,
            style: QuoteStyle::Single,
        },
        ..Config::default()
    };
    let expected = "\
# leading root comment
a          = 'one' # inline one
longer_key = 'two' # inline two

# section comment
[sec.sub] # header comment
x      = 'val' # value comment
inline = {
  k = 'v', # inside inline
  other = 'w',
}
";
    assert_eq!(fmt_with(input, &cfg), expected);
}

#[test]
fn cli_quote_config_and_flags_precedence() {
    let dir = TempDir::new("cli-quote");
    let xdg = TempDir::new("cli-quote-xdg");

    dir.write(
        ".config/toml-fmt.toml",
        "\
[quote]
keys = \"remove\"
style = \"single\"
",
    );

    let input = "\"name\" = \"hello\"\n\"a.b\" = 'world'\nflag = \"true\"\n";

    // Project config applies both keys=remove and style=single.
    let out = run_stdin_isolated(xdg.path(), dir.path(), &[], input);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "name = 'hello'\n'a.b' = 'world'\nflag = 'true'\n"
    );

    // CLI flags override project config.
    let out_cli = run_stdin_isolated(
        xdg.path(),
        dir.path(),
        &["--quote-keys", "preserve", "--quote-style", "double"],
        input,
    );
    assert_eq!(
        out_cli.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out_cli.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out_cli.stdout),
        "\"name\" = \"hello\"\n\"a.b\" = \"world\"\nflag = \"true\"\n"
    );
}

#[test]
fn cli_accepts_inline_quote_table_and_rejects_invalid_quote_config() {
    let dir = TempDir::new("cli-quote-errors");
    let xdg = TempDir::new("cli-quote-errors-xdg");
    let input = "\"k\" = \"v\"\n";

    let valid_inline = dir.write(
        "inline.toml",
        "quote = { keys = \"remove\", style = \"single\" }\n",
    );
    let ok = run_stdin_isolated(
        xdg.path(),
        dir.path(),
        &["--config", valid_inline.to_str().unwrap()],
        input,
    );
    assert_eq!(ok.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&ok.stdout), "k = 'v'\n");

    let bad_cases = [
        ("quote = true\n", "quote"),
        ("[quote]\nunknown = true\n", "quote.unknown"),
        ("[quote]\nkeys = \"strip\"\n", "quote.keys"),
        ("[quote]\nstyle = \"backtick\"\n", "quote.style"),
    ];
    for (cfg_text, expected_term) in bad_cases {
        let cfg_path = dir.write("bad.toml", cfg_text);
        let out = run_stdin_isolated(
            xdg.path(),
            dir.path(),
            &["--config", cfg_path.to_str().unwrap()],
            input,
        );
        assert_eq!(out.status.code(), Some(3), "config: {cfg_text:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.starts_with("toml-fmt:") && stderr.contains(expected_term),
            "expected {expected_term:?} in stderr for {cfg_text:?}, got: {stderr:?}"
        );
    }
}
