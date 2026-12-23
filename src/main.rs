mod atomic;
mod diff;
mod walk;

use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use toml_fmt::{Config, FileContext, TomlVersion, format};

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

    /// Target TOML specification version.
    #[arg(long, value_enum, default_value_t = CliTomlVersion::V1_1_0)]
    toml_version: CliTomlVersion,

    /// TOML file or directory paths to format (use `-` or omit to read from stdin).
    #[arg(value_name = "PATH")]
    files: Vec<PathBuf>,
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

    let config = Config {
        toml_version: cli.toml_version.into(),
    };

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
        let label = if is_stdin {
            "<stdin>".to_owned()
        } else {
            path.display().to_string()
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
