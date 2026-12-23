use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use toml_fmt::{
    EndOfLine, FileContext, IndentStyle, PartialConfig, TomlVersion, format, resolve_config,
};

const EXIT_SUCCESS: u8 = 0;
const EXIT_USAGE: u8 = 2;
const EXIT_IO_OR_PARSE: u8 = 3;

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
  toml-fmt --config custom.toml config.toml
  toml-fmt --toml-version v1.0.0 config.toml
  toml-fmt -- -dash-prefixed.toml"
)]
struct Cli {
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

    /// TOML file paths to format (use `-` or omit to read from stdin).
    #[arg(value_name = "FILE")]
    files: Vec<PathBuf>,
}

impl Cli {
    fn overrides(&self) -> PartialConfig {
        PartialConfig {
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
            trim_trailing_whitespace: None,
        }
    }
}

fn main() -> ExitCode {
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
            let _ = write!(io::stderr(), "toml-fmt: {detail}");
            return ExitCode::from(EXIT_USAGE);
        }
    };

    if cli.indent_width == Some(0) {
        let _ = writeln!(
            io::stderr(),
            "toml-fmt: invalid value for '--indent-width': expected a positive integer, got 0"
        );
        return ExitCode::from(EXIT_USAGE);
    }
    if cli.line_width == Some(0) {
        let _ = writeln!(
            io::stderr(),
            "toml-fmt: invalid value for '--line-width': expected a positive integer, got 0"
        );
        return ExitCode::from(EXIT_USAGE);
    }

    let cli_overrides = cli.overrides();
    let explicit_config = cli.config.as_deref();

    let inputs: Vec<PathBuf> = if cli.files.is_empty() {
        vec![PathBuf::from("-")]
    } else {
        cli.files
    };

    let mut stdout = io::stdout().lock();
    let mut had_error = false;

    for path in inputs {
        let is_stdin = path.as_os_str() == "-";
        let target_path = if is_stdin { None } else { Some(path.as_path()) };

        let config = match resolve_config(target_path, explicit_config, &cli_overrides) {
            Ok(cfg) => cfg,
            Err(err) => {
                let _ = writeln!(io::stderr(), "toml-fmt: {err}");
                had_error = true;
                continue;
            }
        };

        let input = if is_stdin {
            let mut buf = String::new();
            match io::stdin().lock().read_to_string(&mut buf) {
                Ok(_) => buf,
                Err(err) => {
                    let _ = writeln!(io::stderr(), "toml-fmt: <stdin>: {err}");
                    had_error = true;
                    continue;
                }
            }
        } else {
            match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(err) => {
                    let _ = writeln!(io::stderr(), "toml-fmt: {}: {err}", path.display());
                    had_error = true;
                    continue;
                }
            }
        };

        let file_context = FileContext {
            path: if is_stdin { None } else { Some(path) },
        };

        match format(&input, &config, &file_context) {
            Ok(formatted) => {
                if let Err(err) = stdout.write_all(formatted.as_bytes()) {
                    if err.kind() == io::ErrorKind::BrokenPipe {
                        return ExitCode::from(EXIT_SUCCESS);
                    }
                    let _ = writeln!(io::stderr(), "toml-fmt: stdout: {err}");
                    return ExitCode::from(EXIT_IO_OR_PARSE);
                }
            }
            Err(err) => {
                let _ = writeln!(io::stderr(), "toml-fmt: {err}");
                had_error = true;
            }
        }
    }

    if let Err(err) = stdout.flush() {
        if err.kind() == io::ErrorKind::BrokenPipe {
            return ExitCode::from(EXIT_SUCCESS);
        }
        let _ = writeln!(io::stderr(), "toml-fmt: stdout: {err}");
        return ExitCode::from(EXIT_IO_OR_PARSE);
    }

    if had_error {
        ExitCode::from(EXIT_IO_OR_PARSE)
    } else {
        ExitCode::from(EXIT_SUCCESS)
    }
}
