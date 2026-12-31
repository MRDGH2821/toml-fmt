mod atomic;
mod diff;
mod init;
mod migrate;
mod walk;

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, IsTerminal, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use toml_fmt::{
    EndOfLine, FileContext, IndentSize, IndentStyle, KeyQuote, MaxLineLength, PartialConfig,
    QuoteStyle, SortMethod, SortOrder, TableKeysOrder, TomlVersion, file_is_ignored, format,
    resolve_config,
};
use usage_rs::completion::Completion;
use usage_rs::{Args, Cli as UsageCli, Subcommands, ValueEnum};

const EXIT_SUCCESS: u8 = 0;
const EXIT_NEEDS_FORMAT: u8 = 1;
const EXIT_USAGE: u8 = 2;
const EXIT_IO_OR_PARSE: u8 = 3;

const ANSI_RESET: &str = "\x1b[0m";
const ANSI_BOLD_RED: &str = "\x1b[1;31m";
const ANSI_BOLD_YELLOW: &str = "\x1b[1;33m";

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliTomlVersion {
    #[usage(name = "v1.0.0")]
    V1_0_0,
    #[usage(name = "v1.1.0")]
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
    #[usage(name = "space")]
    Space,
    #[usage(name = "tab")]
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
    #[usage(name = "auto")]
    Auto,
    #[usage(name = "lf")]
    Lf,
    #[usage(name = "crlf")]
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
    #[usage(name = "lexicographic")]
    Lexicographic,
    #[usage(name = "version_sort")]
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
enum CliTableKeysOrder {
    #[usage(name = "ascending")]
    Ascending,
    #[usage(name = "descending")]
    Descending,
    #[usage(name = "schema")]
    Schema,
}

impl From<CliTableKeysOrder> for TableKeysOrder {
    fn from(value: CliTableKeysOrder) -> Self {
        match value {
            CliTableKeysOrder::Ascending => TableKeysOrder::Ascending,
            CliTableKeysOrder::Descending => TableKeysOrder::Descending,
            CliTableKeysOrder::Schema => TableKeysOrder::Schema,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliArrayTablesOrder {
    #[usage(name = "ascending")]
    Ascending,
    #[usage(name = "descending")]
    Descending,
}

impl From<CliArrayTablesOrder> for SortOrder {
    fn from(value: CliArrayTablesOrder) -> Self {
        match value {
            CliArrayTablesOrder::Ascending => SortOrder::Ascending,
            CliArrayTablesOrder::Descending => SortOrder::Descending,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliKeyQuote {
    #[usage(name = "preserve")]
    Preserve,
    #[usage(name = "remove")]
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
    #[usage(name = "preserve")]
    Preserve,
    #[usage(name = "double")]
    Double,
    #[usage(name = "single")]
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

#[derive(Debug, Subcommands)]
enum Commands {
    /// Generate or install shell completion scripts.
    Completion(Completion),
    /// Write a commented-out starter configuration file.
    Init(InitArgs),
    /// Rewrite flat sort_* config keys and deprecated directive names.
    Migrate(MigrateArgs),
}

#[derive(Debug, Args)]
struct InitArgs {
    /// Overwrite an existing target file.
    #[usage(long)]
    force: bool,

    /// Destination path (use `-` to write the starter config to stdout).
    #[usage(short = 'o', long, value_name = "PATH")]
    output: Option<PathBuf>,
}

#[derive(Debug, Args)]
struct MigrateArgs {
    /// Apply the rewrite. Without this flag, migrate only prints planned changes.
    #[usage(long)]
    write: bool,

    /// Migrate this config file instead of the discovered project config.
    #[usage(long, value_name = "PATH")]
    config: Option<PathBuf>,

    /// Migrate the XDG user config instead of the project config.
    #[usage(long)]
    xdg: bool,

    /// TOML files or directories whose deprecated directive and mask names should be rewritten.
    #[usage(value_name = "PATH")]
    paths: Vec<PathBuf>,
}

#[derive(Debug, UsageCli)]
#[usage(
    bin = "toml-fmt",
    version = env!("CARGO_PKG_VERSION"),
    about = "Format TOML files to stdout without modifying them on disk.",
    args_override_self = false,
    args_conflicts_with_subcommands = true,
    unknown_flags = "error",
    completion,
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
  toml-fmt completion zsh
  toml-fmt init
  toml-fmt migrate
  toml-fmt migrate pyproject.toml
  toml-fmt -- -dash-prefixed.toml"
)]
struct Cli {
    /// Rewrite files atomically in place instead of writing to stdout.
    #[usage(short = 'i', long, conflicts("--check", "--diff"))]
    in_place: bool,

    /// Exit with code 1 if any input needs formatting, without modifying files.
    #[usage(long)]
    check: bool,

    /// Print a unified diff for inputs needing formatting and exit 1 if changes exist.
    #[usage(long)]
    diff: bool,

    /// Path to an explicit configuration file (skips XDG and project config discovery).
    #[usage(long, value_name = "PATH")]
    config: Option<PathBuf>,

    /// Target TOML specification version (default: v1.1.0).
    #[usage(long, value_enum)]
    toml_version: Option<CliTomlVersion>,

    /// Indentation character style (default: space).
    #[usage(long, value_enum)]
    indent_style: Option<CliIndentStyle>,

    /// Indentation column width, or `tab` to use `--tab-width` (default: 2).
    #[usage(long, value_name = "N|tab")]
    indent_size: Option<String>,

    /// Width of a tab character in columns (defaults to numeric `--indent-size`, else 2).
    #[usage(long, value_name = "N")]
    tab_width: Option<usize>,

    /// Maximum line length before arrays and inline tables expand, or `off` (default: 80).
    #[usage(long, value_name = "N|off")]
    max_line_length: Option<String>,

    /// Discover and apply `.editorconfig` files (default: true).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    respect_editorconfig: Option<bool>,

    /// Output line ending style (default: auto).
    #[usage(long, value_enum)]
    end_of_line: Option<CliEndOfLine>,

    /// Ensure non-empty output ends with a single newline (default: true).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    insert_final_newline: Option<bool>,

    /// Strip trailing spaces and tabs outside multiline strings (default: false).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    trim_trailing_whitespace: Option<bool>,

    /// Include trailing commas on multiline arrays (default: true).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    array_trailing_comma: Option<bool>,

    /// Number of blank lines between table blocks (default: 1).
    #[usage(long, value_name = "N")]
    table_blank_lines: Option<usize>,

    /// Maximum consecutive blank lines kept elsewhere (default: 2).
    #[usage(long, value_name = "N")]
    allowed_blank_lines: Option<usize>,

    /// Align `=` across consecutive key-value entries (default: false).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    align_entries: Option<bool>,

    /// Align trailing `#` comments across consecutive lines (default: false).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    align_comments: Option<bool>,

    /// Target Table Depth at or below which dotted keys expand into `[table]` headers.
    #[usage(long, value_name = "N")]
    expand_table_depth: Option<usize>,

    /// Target Table Depth above which tables collapse into dotted keys.
    #[usage(long, value_name = "N")]
    collapse_table_depth: Option<usize>,

    /// Table key paths always written with explicit `[table]` headers (repeatable or comma-separated).
    #[usage(long, value_name = "PATH", var)]
    expand_tables: Option<Vec<String>>,

    /// Table key paths always collapsed into dotted keys (repeatable or comma-separated).
    #[usage(long, value_name = "PATH", var)]
    collapse_tables: Option<Vec<String>>,

    /// Collapse `[[array_of_tables]]` deeper than `--collapse-table-depth` into inline-table arrays (default: false).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    collapse_arrays_of_tables: Option<bool>,

    /// Collapse empty leaf tables deeper than `--collapse-table-depth` into `name = {}` (default: true).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    collapse_empty_tables: Option<bool>,

    /// Skip collapsing a table if any collapsed `key = value` entry would exceed `--max-line-length` (default: false).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    skip_collapse_on_max_line_length: Option<bool>,

    /// Allow collapsing tables containing only comments (default: false).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    collapse_commented_only_tables: Option<bool>,

    /// Expand eligible inline tables into `[table]` headers (default: false).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    expand_inline_tables: Option<bool>,

    /// Expand empty `{}` inline tables into empty `[name]` headers (default: false).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    expand_empty_inline_tables: Option<bool>,

    /// Recurse nested inline tables while they remain eligible to expand (default: true).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    expand_nested_inline_tables: Option<bool>,

    /// Expand inline tables matched by `--expand-tables` while `--expand-inline-tables` is false (default: false).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    expand_explicit_inline_tables: Option<bool>,

    /// Sort keys inside tables (default: false).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    sort_keys: Option<bool>,

    /// Sort `[table]` and `[[array_of_tables]]` sections by header name (default: false).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    sort_tables: Option<bool>,

    /// Sort elements inside arrays (default: false).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    sort_arrays: Option<bool>,

    /// Sort keys inside inline tables (default: false).
    #[usage(long, value_name = "BOOL", require_equals, default_missing = "true")]
    sort_inline_tables: Option<bool>,

    /// String comparison method used for sorting (default: lexicographic).
    #[usage(long, value_enum)]
    sort_method: Option<CliSortMethod>,

    /// Table-key order strategy (default: ascending). Does not enable sorting.
    #[usage(long, value_enum)]
    sort_table_keys_order: Option<CliTableKeysOrder>,

    /// Array-of-tables sort direction override (default: rule or ascending).
    #[usage(long, value_enum)]
    sort_array_tables_order: Option<CliArrayTablesOrder>,

    /// Key unquoting policy (default: preserve).
    #[usage(long, value_enum)]
    quote_keys: Option<CliKeyQuote>,

    /// Quote style for string values and non-bare keys (default: preserve).
    #[usage(long, value_enum)]
    quote_style: Option<CliQuoteStyle>,

    /// TOML file or directory paths to format (use `-` or omit to read from stdin).
    #[usage(value_name = "PATH")]
    files: Vec<PathBuf>,

    #[usage(subcommand)]
    command: Option<Commands>,
}

impl Cli {
    fn overrides(&self) -> Result<PartialConfig, String> {
        let indent_size = self
            .indent_size
            .as_deref()
            .map(parse_cli_indent_size)
            .transpose()?;
        let max_line_length = self
            .max_line_length
            .as_deref()
            .map(parse_cli_max_line_length)
            .transpose()?;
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
            indent_size,
            tab_width: self.tab_width,
            max_line_length,
            respect_editorconfig: self.respect_editorconfig,
            end_of_line: self.end_of_line.map(Into::into),
            insert_final_newline: self.insert_final_newline,
            trim_trailing_whitespace: self.trim_trailing_whitespace,
            array_trailing_comma: self.array_trailing_comma,
            table_blank_lines: self.table_blank_lines,
            allowed_blank_lines: self.allowed_blank_lines,
            align_entries: self.align_entries,
            align_comments: self.align_comments,
            expand_table_depth: self.expand_table_depth,
            expand_tables,
            expand_inline_tables: self.expand_inline_tables,
            expand_empty_inline_tables: self.expand_empty_inline_tables,
            expand_nested_inline_tables: self.expand_nested_inline_tables,
            expand_explicit_inline_tables: self.expand_explicit_inline_tables,
            collapse_table_depth: self.collapse_table_depth,
            collapse_tables,
            collapse_arrays_of_tables: self.collapse_arrays_of_tables,
            collapse_empty_tables: self.collapse_empty_tables,
            collapse_skip_on_max_line_length: self.skip_collapse_on_max_line_length,
            collapse_commented_only_tables: self.collapse_commented_only_tables,
            sort_keys: self.sort_keys,
            sort_tables: self.sort_tables,
            sort_arrays: self.sort_arrays,
            sort_inline_tables: self.sort_inline_tables,
            sort_method: self.sort_method.map(Into::into),
            table_keys_order: self.sort_table_keys_order.map(Into::into),
            array_tables_order: self.sort_array_tables_order.map(Into::into),
            quote_keys: self.quote_keys.map(Into::into),
            quote_style: self.quote_style.map(Into::into),
            ..PartialConfig::default()
        })
    }
}

fn parse_cli_indent_size(raw: &str) -> Result<IndentSize, String> {
    if raw == "tab" {
        return Ok(IndentSize::Tab);
    }
    match raw.parse::<usize>() {
        Ok(n) if n >= 1 => Ok(IndentSize::Spaces(n)),
        _ => Err(format!(
            "invalid value for '--indent-size': expected a positive integer or \"tab\", got \"{raw}\""
        )),
    }
}

fn parse_cli_max_line_length(raw: &str) -> Result<MaxLineLength, String> {
    if raw == "off" {
        return Ok(MaxLineLength::Off);
    }
    match raw.parse::<usize>() {
        Ok(n) if n >= 1 => Ok(MaxLineLength::Columns(n)),
        _ => Err(format!(
            "invalid value for '--max-line-length': expected a positive integer or \"off\", got \"{raw}\""
        )),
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

fn tty_usage_hint(files_empty: bool, stdin_is_terminal: bool) -> Option<&'static str> {
    (files_empty && stdin_is_terminal).then_some(
        "no input provided; pass a PATH or pipe TOML. See `toml-fmt --help` or run `toml-fmt init`.",
    )
}

fn main() -> ExitCode {
    atomic::install_signal_handlers();

    let stderr_color = diff::stderr_color_enabled();
    let stdout_color = diff::stdout_color_enabled();

    let raw_args: Vec<OsString> = std::env::args_os().collect();
    let arg_refs: Vec<&OsStr> = raw_args.iter().map(OsString::as_os_str).collect();
    if arg_refs.get(1) == Some(&OsStr::new("__complete_word__")) {
        let _ = Cli::parse();
        return ExitCode::from(EXIT_SUCCESS);
    }

    let cli = match Cli::try_parse_from(&arg_refs) {
        Ok(cli) => cli,
        Err(err) => {
            if matches!(
                err,
                usage_rs::Error::Help { .. } | usage_rs::Error::Version { .. }
            ) {
                let _ = Cli::parse();
                return ExitCode::from(EXIT_SUCCESS);
            }
            let rendered = usage_rs::render_failure_plain(Cli::spec(), &arg_refs, &err);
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

    if let Some(command) = &cli.command {
        let mut stdout = io::stdout().lock();
        match command {
            Commands::Completion(completion) => {
                let mut stderr = io::stderr().lock();
                if let Err(err) = completion.run_split("toml-fmt", &mut stdout, &mut stderr) {
                    write_stderr_prefix(stderr_color, ANSI_BOLD_RED, &err.to_string());
                    return ExitCode::from(EXIT_IO_OR_PARSE);
                }
                return ExitCode::from(EXIT_SUCCESS);
            }
            Commands::Init(args) => {
                let result = init::run(args.force, args.output.as_deref(), &mut stdout);
                drop(stdout);
                match result {
                    Ok(Some(warning)) => {
                        write_stderr_prefix(stderr_color, ANSI_BOLD_YELLOW, warning);
                        return ExitCode::from(EXIT_SUCCESS);
                    }
                    Ok(None) => return ExitCode::from(EXIT_SUCCESS),
                    Err(err) => {
                        write_stderr_prefix(stderr_color, ANSI_BOLD_RED, &err);
                        return ExitCode::from(EXIT_IO_OR_PARSE);
                    }
                }
            }
            Commands::Migrate(args) => {
                if args.config.is_some() && args.xdg {
                    write_stderr_prefix(
                        stderr_color,
                        ANSI_BOLD_RED,
                        "cannot use --config and --xdg together",
                    );
                    return ExitCode::from(EXIT_USAGE);
                }
                let result = migrate::run(
                    args.write,
                    args.config.as_deref(),
                    args.xdg,
                    &args.paths,
                    &mut stdout,
                );
                drop(stdout);
                match result {
                    Ok(()) => return ExitCode::from(EXIT_SUCCESS),
                    Err(err) if err.contains("does not read stdin") => {
                        write_stderr_prefix(stderr_color, ANSI_BOLD_RED, &err);
                        return ExitCode::from(EXIT_USAGE);
                    }
                    Err(err) => {
                        write_stderr_prefix(stderr_color, ANSI_BOLD_RED, &err);
                        return ExitCode::from(EXIT_IO_OR_PARSE);
                    }
                }
            }
        }
    }

    if cli.tab_width == Some(0) {
        write_stderr_prefix(
            stderr_color,
            ANSI_BOLD_RED,
            "invalid value for '--tab-width': expected a positive integer, got 0",
        );
        return ExitCode::from(EXIT_USAGE);
    }

    if let (Some(expand), Some(collapse)) = (cli.expand_table_depth, cli.collapse_table_depth)
        && expand > collapse
    {
        write_stderr_prefix(
            stderr_color,
            ANSI_BOLD_RED,
            &format!(
                "invalid depth options: '--expand-table-depth' ({expand}) must be <= '--collapse-table-depth' ({collapse})"
            ),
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
    if let Some(hint) = tty_usage_hint(cli.files.is_empty(), io::stdin().is_terminal()) {
        write_stderr_prefix(stderr_color, ANSI_BOLD_RED, hint);
        return ExitCode::from(EXIT_USAGE);
    }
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

        if !is_stdin {
            match file_is_ignored(target_path, explicit_config) {
                Ok(true) => continue,
                Ok(false) => {}
                Err(err) => {
                    write_stderr_prefix(stderr_color, ANSI_BOLD_RED, &err.to_string());
                    had_error = true;
                    continue;
                }
            }
        }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_spec_matches_committed_kdl() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/public/toml-fmt.usage.kdl");
        let generated = Cli::to_kdl();
        if std::env::var_os("UPDATE_USAGE_SPEC").is_some_and(|v| v == "1") {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(&path, &generated).unwrap();
            return;
        }
        let existing = fs::read_to_string(&path)
            .unwrap_or_else(|err| {
                panic!(
                    "failed to read {}: {err} (run UPDATE_USAGE_SPEC=1 cargo test)",
                    path.display()
                )
            })
            .replace("\r\n", "\n");
        assert_eq!(
            existing,
            generated.replace("\r\n", "\n"),
            "docs/public/toml-fmt.usage.kdl is out of date; run UPDATE_USAGE_SPEC=1 cargo test"
        );
    }

    #[test]
    fn cli_reference_covers_all_visible_flags_and_choices() {
        fn is_ident_char(ch: char) -> bool {
            ch.is_ascii_alphanumeric() || ch == '_' || ch == '-'
        }

        fn contains_token(haystack: &str, needle: &str) -> bool {
            haystack.match_indices(needle).any(|(start, _)| {
                let end = start + needle.len();
                let before_ok = haystack[..start]
                    .chars()
                    .next_back()
                    .is_none_or(|ch| !is_ident_char(ch));
                let after_ok = haystack[end..]
                    .chars()
                    .next()
                    .is_none_or(|ch| !is_ident_char(ch));
                before_ok && after_ok
            })
        }

        fn check_cmd(
            cmd: &usage_rs::spec::CommandMeta<'_>,
            cli_md: &str,
            missing: &mut Vec<String>,
        ) {
            for flag in cmd.flags {
                if flag.hide {
                    continue;
                }
                for long in flag.flag.longs {
                    let needle = format!("--{long}");
                    if !contains_token(cli_md, &needle) {
                        missing.push(needle);
                    }
                }
                for &short in flag.flag.shorts {
                    let needle = format!("-{}", char::from(short));
                    if !contains_token(cli_md, &needle) {
                        missing.push(needle);
                    }
                }
                for choice in flag.choices {
                    if !contains_token(cli_md, choice) {
                        missing.push((*choice).to_owned());
                    }
                }
            }
            for arg in cmd.args {
                for choice in arg.choices {
                    if !contains_token(cli_md, choice) {
                        missing.push((*choice).to_owned());
                    }
                }
            }
            for sub in cmd.subcommands {
                if sub.hide {
                    continue;
                }
                if !contains_token(cli_md, sub.cmd.name) {
                    missing.push(format!("subcommand {}", sub.cmd.name));
                }
                check_cmd(sub, cli_md, missing);
            }
        }

        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("docs/content/docs/reference/cli.md");
        let cli_md = fs::read_to_string(&path).unwrap();
        let mut missing = Vec::new();
        check_cmd(Cli::spec().root, &cli_md, &mut missing);
        missing.sort();
        missing.dedup();
        assert!(
            missing.is_empty(),
            "docs/content/docs/reference/cli.md is missing CLI items: {missing:?}"
        );
    }

    #[test]
    fn tty_usage_hint_only_triggers_for_bare_interactive_invocation() {
        let hint = tty_usage_hint(true, true).expect("bare TTY invocation should print a hint");
        assert!(hint.contains("toml-fmt --help"));
        assert!(hint.contains("toml-fmt init"));
        assert!(tty_usage_hint(false, true).is_none());
        assert!(tty_usage_hint(true, false).is_none());
        assert!(tty_usage_hint(false, false).is_none());
    }
}
