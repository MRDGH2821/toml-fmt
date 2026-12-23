mod atomic;
mod diff;
mod walk;

use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use toml_fmt::{
    EndOfLine, FileContext, IndentStyle, KeyQuote, PartialConfig, QuoteStyle, SortMethod,
    TomlVersion, format, resolve_config,
};

const EXIT_SUCCESS: u8 = 0;
const EXIT_NEEDS_FORMAT: u8 = 1;
const EXIT_USAGE: u8 = 2;
const EXIT_IO_OR_PARSE: u8 = 3;

const ANSI_RESET: &str = "\x1b[0m";
const ANSI_BOLD_RED: &str = "\x1b[1;31m";
const ANSI_BOLD_YELLOW: &str = "\x1b[1;33m";

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliTomlVersion {
    #[value(name = "v1.0.0")]
    V1_0_0,
    #[value(name = "v1.1.0")]
    V1_1_0,
}

impl From<CliTomlVersion> for TomlVersion {
    fn from(value: CliTomlVersion) -> Self {
        match value {
            CliTomlVersion::V1_0_0 => TomlVersion::V1_0_0,
            CliTomlVersion::V1_1_0 => TomlVersion::V1_1_0,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliIndentStyle {
    #[value(name = "space")]
    Space,
    #[value(name = "tab")]
    Tab,
}

impl From<CliIndentStyle> for IndentStyle {
    fn from(value: CliIndentStyle) -> Self {
        match value {
            CliIndentStyle::Space => IndentStyle::Space,
            CliIndentStyle::Tab => IndentStyle::Tab,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliEndOfLine {
    #[value(name = "auto")]
    Auto,
    #[value(name = "lf")]
    Lf,
    #[value(name = "crlf")]
    Crlf,
}

impl From<CliEndOfLine> for EndOfLine {
    fn from(value: CliEndOfLine) -> Self {
        match value {
            CliEndOfLine::Auto => EndOfLine::Auto,
            CliEndOfLine::Lf => EndOfLine::Lf,
            CliEndOfLine::Crlf => EndOfLine::Crlf,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliSortMethod {
    #[value(name = "lexicographic")]
    Lexicographic,
    #[value(name = "version_sort")]
    VersionSort,
}

impl From<CliSortMethod> for SortMethod {
    fn from(value: CliSortMethod) -> Self {
        match value {
            CliSortMethod::Lexicographic => SortMethod::Lexicographic,
            CliSortMethod::VersionSort => SortMethod::VersionSort,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliKeyQuote {
    #[value(name = "preserve")]
    Preserve,
    #[value(name = "remove")]
    Remove,
}

impl From<CliKeyQuote> for KeyQuote {
    fn from(value: CliKeyQuote) -> Self {
        match value {
            CliKeyQuote::Preserve => KeyQuote::Preserve,
            CliKeyQuote::Remove => KeyQuote::Remove,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliQuoteStyle {
    #[value(name = "preserve")]
    Preserve,
    #[value(name = "double")]
    Double,
    #[value(name = "single")]
    Single,
}

impl From<CliQuoteStyle> for QuoteStyle {
    fn from(value: CliQuoteStyle) -> Self {
        match value {
            CliQuoteStyle::Preserve => QuoteStyle::Preserve,
            CliQuoteStyle::Double => QuoteStyle::Double,
            CliQuoteStyle::Single => QuoteStyle::Single,
        }
    }
}

#[derive(Debug, Parser)]
#[command(
    name = "toml-fmt",
    version,
    about = "Format TOML files to stdout without modifying them on disk.",
    after_help = "\
Examples:
  toml-fmt config.toml
  cat config.toml | toml-fmt
  toml-fmt -
  toml-fmt -i config.toml
  toml-fmt --check .
  toml-fmt --diff config.toml
  toml-fmt --config custom.toml config.toml
  toml-fmt --toml-version v1.0.0 config.toml
  toml-fmt -- -dash-prefixed.toml"
)]
struct Cli {
    /// Rewrite files atomically in place instead of writing to stdout.
    #[arg(short = 'i', long, conflicts_with_all = ["check", "diff"])]
    in_place: bool,

    /// Exit with code 1 if any input needs formatting, without modifying files.
    #[arg(long)]
    check: bool,

    /// Print a unified diff for inputs needing formatting and exit 1 if changes exist.
    #[arg(long)]
    diff: bool,

    /// Path to an explicit configuration file (skips XDG and project config discovery).
    #[arg(long, value_name = "PATH")]
    config: Option<PathBuf>,

    /// Target TOML specification version (default: v1.1.0).
    #[arg(long, value_enum)]
    toml_version: Option<CliTomlVersion>,

    /// Indentation character style (default: space).
    #[arg(long, value_enum)]
    indent_style: Option<CliIndentStyle>,

    /// Indentation width in columns (default: 2).
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(usize))]
    indent_width: Option<usize>,

    /// Maximum line width before arrays and inline tables expand (default: 80).
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(usize))]
    line_width: Option<usize>,

    /// Output line ending style (default: auto).
    #[arg(long, value_enum)]
    end_of_line: Option<CliEndOfLine>,

    /// Ensure non-empty output ends with a single newline (default: true).
    #[arg(
        long,
        value_name = "BOOL",
        require_equals = true,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    insert_final_newline: Option<bool>,

    /// Include trailing commas on multiline arrays (default: true).
    #[arg(
        long,
        value_name = "BOOL",
        require_equals = true,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    array_trailing_comma: Option<bool>,

    /// Number of blank lines between table blocks (default: 1).
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(usize))]
    table_blank_lines: Option<usize>,

    /// Maximum consecutive blank lines kept elsewhere (default: 2).
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(usize))]
    allowed_blank_lines: Option<usize>,

    /// Align `=` across consecutive key-value entries (default: false).
    #[arg(
        long,
        value_name = "BOOL",
        require_equals = true,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    align_entries: Option<bool>,

    /// Align trailing `#` comments across consecutive lines (default: false).
    #[arg(
        long,
        value_name = "BOOL",
        require_equals = true,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    align_comments: Option<bool>,

    /// Target Table Depth for collapse/expansion (unset preserves source shape).
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(usize))]
    table_depth: Option<usize>,

    /// Table key paths always written with explicit `[table]` headers (repeatable or comma-separated).
    #[arg(long, value_name = "PATH")]
    expand_tables: Option<Vec<String>>,

    /// Table key paths always collapsed into dotted keys (repeatable or comma-separated).
    #[arg(long, value_name = "PATH")]
    collapse_tables: Option<Vec<String>>,

    /// Collapse `[[array_of_tables]]` deeper than `--table-depth` into inline-table arrays (default: false).
    #[arg(
        long,
        value_name = "BOOL",
        require_equals = true,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    collapse_arrays_of_tables: Option<bool>,

    /// Collapse empty leaf tables deeper than `--table-depth` into `name = {}` (default: true).
    #[arg(
        long,
        value_name = "BOOL",
        require_equals = true,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    collapse_empty_tables: Option<bool>,

    /// Skip collapsing a table if any collapsed dotted key would exceed `--line-width` (default: false).
    #[arg(
        long,
        value_name = "BOOL",
        require_equals = true,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    skip_collapse_on_line_width: Option<bool>,

    /// Allow collapsing tables containing only comments (default: false).
    #[arg(
        long,
        value_name = "BOOL",
        require_equals = true,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    collapse_commented_only_tables: Option<bool>,

    /// Sort keys inside tables (default: false).
    #[arg(
        long,
        value_name = "BOOL",
        require_equals = true,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    sort_keys: Option<bool>,

    /// Sort `[table]` and `[[array_of_tables]]` sections by header name (default: false).
    #[arg(
        long,
        value_name = "BOOL",
        require_equals = true,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    sort_tables: Option<bool>,

    /// Sort elements inside arrays (default: false).
    #[arg(
        long,
        value_name = "BOOL",
        require_equals = true,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    sort_arrays: Option<bool>,

    /// Sort keys inside inline tables (default: false).
    #[arg(
        long,
        value_name = "BOOL",
        require_equals = true,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    sort_inline_tables: Option<bool>,

    /// String comparison method used for sorting (default: lexicographic).
    #[arg(long, value_enum)]
    sort_method: Option<CliSortMethod>,

    /// Key unquoting policy (default: preserve).
    #[arg(long, value_enum)]
    quote_keys: Option<CliKeyQuote>,

    /// Quote style for string values and non-bare keys (default: preserve).
    #[arg(long, value_enum)]
    quote_style: Option<CliQuoteStyle>,

    /// TOML file or directory paths to format (use `-` or omit to read from stdin).
    #[arg(value_name = "PATH")]
    files: Vec<PathBuf>,
}

impl Cli {
    fn overrides(&self) -> Result<PartialConfig, String> {
        let expand_tables = match &self.expand_tables {
            Some(raw) => Some(parse_cli_key_paths("--expand-tables", raw)?),
            None => None,
        };
        let collapse_tables = match &self.collapse_tables {
            Some(raw) => Some(parse_cli_key_paths("--collapse-tables", raw)?),
            None => None,
        };

        Ok(PartialConfig {
            toml_version: self.toml_version.map(Into::into),
            indent_style: self.indent_style.map(Into::into),
            indent_width: self.indent_width,
            line_width: self.line_width,
            end_of_line: self.end_of_line.map(Into::into),
            insert_final_newline: self.insert_final_newline,
            array_trailing_comma: self.array_trailing_comma,
            table_blank_lines: self.table_blank_lines,
            allowed_blank_lines: self.allowed_blank_lines,
            align_entries: self.align_entries,
            align_comments: self.align_comments,
            sort_keys: self.sort_keys,
            sort_tables: self.sort_tables,
            sort_arrays: self.sort_arrays,
            sort_inline_tables: self.sort_inline_tables,
            sort_method: self.sort_method.map(Into::into),
            trim_trailing_whitespace: None,
            quote_keys: self.quote_keys.map(Into::into),
            quote_style: self.quote_style.map(Into::into),
            sort_array_of_tables: None,
            table_depth: self.table_depth,
            expand_tables,
            collapse_tables,
            collapse_arrays_of_tables: self.collapse_arrays_of_tables,
            collapse_empty_tables: self.collapse_empty_tables,
            skip_collapse_on_line_width: self.skip_collapse_on_line_width,
            collapse_commented_only_tables: self.collapse_commented_only_tables,
        })
    }
}

fn parse_cli_key_paths(flag: &str, raw_args: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for arg in raw_args {
        if arg.trim().is_empty() {
            continue;
        }
        for part in split_unquoted_commas(arg) {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                return Err(format!("invalid value for '{flag}': empty TOML key path"));
            }
            let keys = toml_edit::Key::parse(trimmed).map_err(|err| {
                format!("invalid value for '{flag}': invalid TOML key path \"{trimmed}\": {err}")
            })?;
            if keys.is_empty() {
                return Err(format!(
                    "invalid value for '{flag}': invalid TOML key path \"{trimmed}\""
                ));
            }
            out.push(trimmed.to_owned());
        }
    }
    Ok(out)
}

fn split_unquoted_commas(input: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut quote: Option<u8> = None;
    let mut escaped = false;
    let bytes = input.as_bytes();

    for (i, &b) in bytes.iter().enumerate() {
        match quote {
            Some(b'"') => {
                if escaped {
                    escaped = false;
                } else if b == b'\\' {
                    escaped = true;
                } else if b == b'"' {
                    quote = None;
                }
            }
            Some(b'\'') => {
                if b == b'\'' {
                    quote = None;
                }
            }
            Some(_) => {}
            None => match b {
                b'"' | b'\'' => quote = Some(b),
                b',' => {
                    parts.push(&input[start..i]);
                    start = i + 1;
                }
                _ => {}
            },
        }
    }
    parts.push(&input[start..]);
    parts
}

fn write_stderr_prefix(stderr_color: bool, color: &str, msg: &str) {
    if stderr_color {
        let _ = writeln!(io::stderr(), "{color}toml-fmt:{ANSI_RESET} {msg}");
    } else {
        let _ = writeln!(io::stderr(), "toml-fmt: {msg}");
    }
}

fn write_stdout_chunk(
    stdout: &mut io::StdoutLock<'_>,
    bytes: &[u8],
    stderr_color: bool,
) -> Result<(), ExitCode> {
    if let Err(err) = stdout.write_all(bytes) {
        if err.kind() == io::ErrorKind::BrokenPipe {
            return Err(ExitCode::from(EXIT_SUCCESS));
        }
        write_stderr_prefix(stderr_color, ANSI_BOLD_RED, &format!("stdout: {err}"));
        return Err(ExitCode::from(EXIT_IO_OR_PARSE));
    }
    Ok(())
}

fn main() -> ExitCode {
    atomic::install_signal_handlers();

    let stderr_color = diff::stderr_color_enabled();
    let stdout_color = diff::stdout_color_enabled();

    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            if matches!(
                err.kind(),
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
            ) {
                let _ = err.print();
                return ExitCode::from(EXIT_SUCCESS);
            }
            let rendered = err.render().to_string();
            let detail = rendered.strip_prefix("error: ").unwrap_or(&rendered);
            if stderr_color {
                let _ = write!(
                    io::stderr(),
                    "{ANSI_BOLD_RED}toml-fmt:{ANSI_RESET} {detail}"
                );
            } else {
                let _ = write!(io::stderr(), "toml-fmt: {detail}");
            }
            return ExitCode::from(EXIT_USAGE);
        }
    };

    if cli.indent_width == Some(0) {
        write_stderr_prefix(
            stderr_color,
            ANSI_BOLD_RED,
            "invalid value for '--indent-width': expected a positive integer, got 0",
        );
        return ExitCode::from(EXIT_USAGE);
    }
    if cli.line_width == Some(0) {
        write_stderr_prefix(
            stderr_color,
            ANSI_BOLD_RED,
            "invalid value for '--line-width': expected a positive integer, got 0",
        );
        return ExitCode::from(EXIT_USAGE);
    }

    let cli_overrides = match cli.overrides() {
        Ok(overrides) => overrides,
        Err(msg) => {
            write_stderr_prefix(stderr_color, ANSI_BOLD_RED, &msg);
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let explicit_config = cli.config.as_deref();

    let raw_inputs: Vec<PathBuf> = if cli.files.is_empty() {
        vec![PathBuf::from("-")]
    } else {
        cli.files
    };

    if cli.in_place && raw_inputs.iter().any(|p| p.as_os_str() == "-") {
        write_stderr_prefix(
            stderr_color,
            ANSI_BOLD_RED,
            "cannot use --in-place with stdin",
        );
        return ExitCode::from(EXIT_USAGE);
    }

    let discovered = walk::discover_inputs(raw_inputs);
    let mut stdout = io::stdout().lock();
    let mut had_error = false;
    let mut needs_format = false;
    let write_to_stdout = !cli.in_place && (!cli.check || cli.diff);

    for item in discovered {
        let path = match item {
            walk::DiscoveredItem::Path(path) => path,
            walk::DiscoveredItem::Error(path, err) => {
                write_stderr_prefix(
                    stderr_color,
                    ANSI_BOLD_RED,
                    &format!("{}: {err}", path.display()),
                );
                had_error = true;
                continue;
            }
        };

        let is_stdin = path.as_os_str() == "-";
        let target_path = if is_stdin { None } else { Some(path.as_path()) };
        let label = if is_stdin {
            "<stdin>".to_owned()
        } else {
            path.display().to_string()
        };

        let config = match resolve_config(target_path, explicit_config, &cli_overrides) {
            Ok(cfg) => cfg,
            Err(err) => {
                write_stderr_prefix(stderr_color, ANSI_BOLD_RED, &err.to_string());
                had_error = true;
                continue;
            }
        };

        let input = if is_stdin {
            let mut buf = String::new();
            match io::stdin().lock().read_to_string(&mut buf) {
                Ok(_) => buf,
                Err(err) => {
                    write_stderr_prefix(stderr_color, ANSI_BOLD_RED, &format!("{label}: {err}"));
                    had_error = true;
                    continue;
                }
            }
        } else {
            match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(err) => {
                    write_stderr_prefix(stderr_color, ANSI_BOLD_RED, &format!("{label}: {err}"));
                    had_error = true;
                    continue;
                }
            }
        };

        let file_context = FileContext {
            path: if is_stdin { None } else { Some(path.clone()) },
        };

        let formatted = match format(&input, &config, &file_context) {
            Ok(formatted) => formatted,
            Err(err) => {
                write_stderr_prefix(stderr_color, ANSI_BOLD_RED, &err.to_string());
                had_error = true;
                continue;
            }
        };

        let changed = formatted != input;

        if cli.in_place {
            if changed && let Err(err) = atomic::write_file_atomically(&path, formatted.as_bytes())
            {
                write_stderr_prefix(stderr_color, ANSI_BOLD_RED, &format!("{label}: {err}"));
                had_error = true;
            }
            continue;
        }

        if cli.check || cli.diff {
            if changed {
                needs_format = true;
                if cli.check {
                    write_stderr_prefix(
                        stderr_color,
                        ANSI_BOLD_YELLOW,
                        &format!("{label}: would reformat"),
                    );
                }
                if cli.diff {
                    let rendered = diff::unified_diff(&label, &input, &formatted, stdout_color);
                    if let Err(code) =
                        write_stdout_chunk(&mut stdout, rendered.as_bytes(), stderr_color)
                    {
                        return code;
                    }
                }
            }
            continue;
        }

        if let Err(code) = write_stdout_chunk(&mut stdout, formatted.as_bytes(), stderr_color) {
            return code;
        }
    }

    if write_to_stdout && let Err(err) = stdout.flush() {
        if err.kind() == io::ErrorKind::BrokenPipe {
            return ExitCode::from(EXIT_SUCCESS);
        }
        write_stderr_prefix(stderr_color, ANSI_BOLD_RED, &format!("stdout: {err}"));
        return ExitCode::from(EXIT_IO_OR_PARSE);
    }

    if had_error {
        ExitCode::from(EXIT_IO_OR_PARSE)
    } else if needs_format {
        ExitCode::from(EXIT_NEEDS_FORMAT)
    } else {
        ExitCode::from(EXIT_SUCCESS)
    }
}
