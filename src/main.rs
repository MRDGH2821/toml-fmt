use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use toml_fmt::{Config, FileContext, TomlVersion, format};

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
  toml-fmt --toml-version v1.0.0 config.toml
  toml-fmt -- -dash-prefixed.toml"
)]
struct Cli {
    /// Target TOML specification version.
    #[arg(long, value_enum, default_value_t = CliTomlVersion::V1_1_0)]
    toml_version: CliTomlVersion,

    /// TOML file paths to format (use `-` or omit to read from stdin).
    #[arg(value_name = "FILE")]
    files: Vec<PathBuf>,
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

    let config = Config {
        toml_version: cli.toml_version.into(),
    };

    let inputs: Vec<PathBuf> = if cli.files.is_empty() {
        vec![PathBuf::from("-")]
    } else {
        cli.files
    };

    let mut stdout = io::stdout().lock();
    let mut had_error = false;

    for path in inputs {
        let is_stdin = path.as_os_str() == "-";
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
