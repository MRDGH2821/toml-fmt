use std::fmt;
use std::path::PathBuf;

/// Target TOML specification version for parsing and validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TomlVersion {
    /// Strict TOML v1.0.0 syntax.
    V1_0_0,
    /// TOML v1.1.0 syntax (default).
    #[default]
    V1_1_0,
}

/// Formatting configuration passed to [`format`].
#[derive(Debug, Clone, Default)]
pub struct Config {
    /// TOML specification version to accept.
    pub toml_version: TomlVersion,
}

/// Metadata about the input being formatted.
#[derive(Debug, Clone, Default)]
pub struct FileContext {
    /// Source file path, when known (used in diagnostics).
    pub path: Option<PathBuf>,
}

/// Error returned when TOML input cannot be parsed or violates the target spec version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatError {
    pub message: String,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for FormatError {}

/// Format TOML `input` according to `config` and `file_context`.
pub fn format(
    input: &str,
    config: &Config,
    file_context: &FileContext,
) -> Result<String, FormatError> {
    let doc: toml_edit::DocumentMut = input
        .parse()
        .map_err(|err: toml_edit::TomlError| format_error(file_context, &err.to_string()))?;

    if config.toml_version == TomlVersion::V1_0_0 {
        validate_v1_0(input, &doc).map_err(|msg| format_error(file_context, msg))?;
    }

    Ok(doc.to_string())
}

fn format_error(file_context: &FileContext, msg: &str) -> FormatError {
    let message = match &file_context.path {
        Some(path) => format!("{}: {msg}", path.display()),
        None => msg.to_owned(),
    };
    FormatError { message }
}

fn validate_v1_0(input: &str, doc: &toml_edit::DocumentMut) -> Result<(), &'static str> {
    validate_v1_0_syntax(input)?;
    validate_v1_0_table(doc.as_table())
}

fn validate_v1_0_syntax(input: &str) -> Result<(), &'static str> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum State {
        Normal,
        Basic,
        MultilineBasic,
        Literal,
        MultilineLiteral,
    }

    let bytes = input.as_bytes();
    let mut i = 0;
    let mut state = State::Normal;
    let mut inline_depth: usize = 0;

    while i < bytes.len() {
        match state {
            State::Normal => match bytes[i] {
                b'#' => {
                    while i < bytes.len() && bytes[i] != b'\n' {
                        i += 1;
                    }
                }
                b'"' => {
                    if bytes[i..].starts_with(b"\"\"\"") {
                        state = State::MultilineBasic;
                        i += 3;
                    } else {
                        state = State::Basic;
                        i += 1;
                    }
                }
                b'\'' => {
                    if bytes[i..].starts_with(b"'''") {
                        state = State::MultilineLiteral;
                        i += 3;
                    } else {
                        state = State::Literal;
                        i += 1;
                    }
                }
                b'{' => {
                    inline_depth += 1;
                    i += 1;
                }
                b'}' => {
                    inline_depth = inline_depth.saturating_sub(1);
                    i += 1;
                }
                b'\n' if inline_depth > 0 => {
                    return Err("multiline inline tables are not allowed in TOML v1.0.0");
                }
                b',' if inline_depth > 0 => {
                    if is_trailing_comma(&bytes[i + 1..]) {
                        return Err(
                            "trailing commas in inline tables are not allowed in TOML v1.0.0",
                        );
                    }
                    i += 1;
                }
                _ => i += 1,
            },
            State::Basic => match bytes[i] {
                b'\\' => {
                    if let Some(&esc) = bytes.get(i + 1) {
                        match esc {
                            b'e' => {
                                return Err("escape sequence \\e is not allowed in TOML v1.0.0");
                            }
                            b'x' => {
                                return Err("escape sequence \\xHH is not allowed in TOML v1.0.0");
                            }
                            _ => {}
                        }
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                b'"' => {
                    state = State::Normal;
                    i += 1;
                }
                _ => i += 1,
            },
            State::MultilineBasic => match bytes[i] {
                b'\\' => {
                    if let Some(&esc) = bytes.get(i + 1) {
                        match esc {
                            b'e' => {
                                return Err("escape sequence \\e is not allowed in TOML v1.0.0");
                            }
                            b'x' => {
                                return Err("escape sequence \\xHH is not allowed in TOML v1.0.0");
                            }
                            _ => {}
                        }
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                b'"' if bytes[i..].starts_with(b"\"\"\"") => {
                    while i < bytes.len() && bytes[i] == b'"' {
                        i += 1;
                    }
                    state = State::Normal;
                }
                _ => i += 1,
            },
            State::Literal => {
                if bytes[i] == b'\'' {
                    state = State::Normal;
                }
                i += 1;
            }
            State::MultilineLiteral => {
                if bytes[i..].starts_with(b"'''") {
                    while i < bytes.len() && bytes[i] == b'\'' {
                        i += 1;
                    }
                    state = State::Normal;
                } else {
                    i += 1;
                }
            }
        }
    }

    Ok(())
}

fn is_trailing_comma(rest: &[u8]) -> bool {
    let mut i = 0;
    while i < rest.len() {
        match rest[i] {
            b' ' | b'\t' | b'\r' | b'\n' => i += 1,
            b'#' => {
                while i < rest.len() && rest[i] != b'\n' {
                    i += 1;
                }
            }
            b'}' => return true,
            _ => return false,
        }
    }
    false
}

fn validate_v1_0_table(table: &toml_edit::Table) -> Result<(), &'static str> {
    for (_, item) in table.iter() {
        match item {
            toml_edit::Item::Value(value) => validate_v1_0_value(value)?,
            toml_edit::Item::Table(sub) => validate_v1_0_table(sub)?,
            toml_edit::Item::ArrayOfTables(aot) => {
                for sub in aot.iter() {
                    validate_v1_0_table(sub)?;
                }
            }
            toml_edit::Item::None => {}
        }
    }
    Ok(())
}

fn validate_v1_0_value(value: &toml_edit::Value) -> Result<(), &'static str> {
    match value {
        toml_edit::Value::Datetime(dt) => {
            if let Some(time) = dt.value().time
                && time.second.is_none()
            {
                return Err("times without seconds are not allowed in TOML v1.0.0");
            }
        }
        toml_edit::Value::Array(arr) => {
            for item in arr.iter() {
                validate_v1_0_value(item)?;
            }
        }
        toml_edit::Value::InlineTable(tbl) => {
            for (_, item) in tbl.iter() {
                validate_v1_0_value(item)?;
            }
        }
        _ => {}
    }
    Ok(())
}
