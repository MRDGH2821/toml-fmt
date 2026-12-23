use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item, Key, Value};

use crate::editorconfig::resolve_editorconfig;

/// Target TOML specification version for parsing and formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TomlVersion {
    /// Strict TOML v1.0.0 syntax (never emits multiline inline tables or trailing commas in inline tables).
    V1_0_0,
    /// TOML v1.1.0 syntax (default).
    #[default]
    V1_1_0,
}

/// Indentation character style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IndentStyle {
    /// Spaces (default).
    #[default]
    Space,
    /// Horizontal tab characters.
    Tab,
}

/// Output line ending style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EndOfLine {
    /// Detect from input; LF on tie or new/single-line input (default).
    #[default]
    Auto,
    /// Always emit LF (`\n`).
    Lf,
    /// Always emit CRLF (`\r\n`).
    Crlf,
}

/// Comparison method used for string sorting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortMethod {
    /// Unicode case-sensitive lexicographic order (default).
    #[default]
    Lexicographic,
    /// `tombi` / Rust Style Guide version-sort order.
    VersionSort,
}

/// Key unquoting policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeyQuote {
    /// Keep existing key quoting as written (default).
    #[default]
    Preserve,
    /// Strip quotes from bare-safe ASCII key segments (`[A-Za-z0-9_-]+`).
    Remove,
}

/// Quote style normalization policy for string values and non-bare keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuoteStyle {
    /// Keep existing quote styles as written (default).
    #[default]
    Preserve,
    /// Prefer double-quoted basic strings (`"..."`).
    Double,
    /// Prefer single-quoted literal strings (`'...'`) when representable.
    Single,
}

/// Key unquoting and quote-style normalization options (`[quote]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct QuoteConfig {
    /// Whether to strip quotes from bare-safe keys.
    pub keys: KeyQuote,
    /// Quote style preference for string values and non-bare keys.
    pub style: QuoteStyle,
}

/// Sort direction for an Array-of-Tables Sort Rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortOrder {
    /// Ascending order (default).
    #[default]
    Ascending,
    /// Descending order.
    Descending,
}

/// Key selector for sorting elements of a `[[...]]` array of tables.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ArraySortBy {
    /// Sort by each element's first key as written in source, captured before `sort_keys` runs (default).
    #[default]
    FirstKey,
    /// Sort by an explicit key name, falling back to the block's alphabetically first key if absent.
    Key(String),
}

/// A single targeted Array-of-Tables Sort Rule (`[[sort.array_of_tables]]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrayOfTablesRule {
    /// File glob patterns relative to `base_dir` (or basename when pattern has no `/`),
    /// supporting `!` negation. Empty matches all files (including stdin).
    pub files: Vec<String>,
    /// Base directory used to resolve relative `files` patterns (populated from config file location).
    pub base_dir: Option<PathBuf>,
    /// JSONPath subset selector (`$`, `.name`, `['name']`, `[*]`, `.*`).
    pub path: String,
    /// Sort key selection (`"first_key"` default, or an explicit key name).
    pub by: ArraySortBy,
    /// Sort direction (`ascending` default, or `descending`).
    pub order: SortOrder,
    /// Optional per-rule comparison method override (inherits global `sort_method` when `None`).
    pub method: Option<SortMethod>,
}

impl Default for ArrayOfTablesRule {
    fn default() -> Self {
        Self {
            files: Vec::new(),
            base_dir: None,
            path: String::new(),
            by: ArraySortBy::FirstKey,
            order: SortOrder::Ascending,
            method: None,
        }
    }
}

/// Targeted sorting options (`[sort]`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SortConfig {
    /// Ordered list of `[[sort.array_of_tables]]` rules; the first matching rule wins.
    pub array_of_tables: Vec<ArrayOfTablesRule>,
}

/// Resolved formatting configuration passed to [`crate::format`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// TOML specification version to accept and emit.
    pub toml_version: TomlVersion,
    /// Indentation character (`space` or `tab`).
    pub indent_style: IndentStyle,
    /// Columns per indentation level (spaces when `indent_style = space`, tab width otherwise).
    pub indent_width: usize,
    /// Target maximum line width before arrays and inline tables expand.
    pub line_width: usize,
    /// Output line ending policy.
    pub end_of_line: EndOfLine,
    /// Whether non-empty output ends with a single newline.
    pub insert_final_newline: bool,
    /// Whether multiline arrays include a trailing comma on the last element.
    pub array_trailing_comma: bool,
    /// Number of blank lines between table blocks.
    pub table_blank_lines: usize,
    /// Maximum consecutive blank lines retained elsewhere.
    pub allowed_blank_lines: usize,
    /// Align `=` across consecutive key-value entries in the same group.
    pub align_entries: bool,
    /// Align trailing `#` comments across consecutive lines in the same group.
    pub align_comments: bool,
    /// Sort keys inside tables (including dotted keys and nested tables).
    pub sort_keys: bool,
    /// Sort `[table]` and `[[array_of_tables]]` sections by header name.
    pub sort_tables: bool,
    /// Sort elements inside arrays.
    pub sort_arrays: bool,
    /// Sort keys inside inline tables.
    pub sort_inline_tables: bool,
    /// String comparison method used for sorting.
    pub sort_method: SortMethod,
    /// Strip trailing spaces/tabs outside multiline strings (controlled via `.editorconfig`).
    pub trim_trailing_whitespace: bool,
    /// Key unquoting and quote-style normalization options (`[quote]`).
    pub quote: QuoteConfig,
    /// Targeted sorting options (`[sort]`).
    pub sort: SortConfig,
    /// Target **Table Depth** for collapse/expansion (`None` preserves source shape).
    pub table_depth: Option<usize>,
    /// Table key paths always written with explicit `[table]` headers.
    pub expand_tables: Vec<String>,
    /// Table key paths always collapsed into dotted keys.
    pub collapse_tables: Vec<String>,
    /// Whether `[[array_of_tables]]` deeper than `table_depth` collapse into inline-table arrays.
    pub collapse_arrays_of_tables: bool,
    /// Whether empty leaf tables deeper than `table_depth` collapse into `name = {}`.
    pub collapse_empty_tables: bool,
    /// Whether to skip collapsing a table if any collapsed dotted key would exceed `line_width`.
    pub skip_collapse_on_line_width: bool,
    /// Whether tables containing only comments (no active keys) may collapse.
    pub collapse_commented_only_tables: bool,
    /// Explicit CLI flag overrides captured by [`resolve_config`], used to keep CLI flags
    /// above **Comment Directives** without letting default values clobber directives.
    pub cli_overrides: PartialConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            toml_version: TomlVersion::V1_1_0,
            indent_style: IndentStyle::Space,
            indent_width: 2,
            line_width: 80,
            end_of_line: EndOfLine::Auto,
            insert_final_newline: true,
            array_trailing_comma: true,
            table_blank_lines: 1,
            allowed_blank_lines: 2,
            align_entries: false,
            align_comments: false,
            sort_keys: false,
            sort_tables: false,
            sort_arrays: false,
            sort_inline_tables: false,
            sort_method: SortMethod::Lexicographic,
            trim_trailing_whitespace: false,
            quote: QuoteConfig::default(),
            sort: SortConfig::default(),
            table_depth: None,
            expand_tables: Vec::new(),
            collapse_tables: Vec::new(),
            collapse_arrays_of_tables: false,
            collapse_empty_tables: true,
            skip_collapse_on_line_width: false,
            collapse_commented_only_tables: false,
            cli_overrides: PartialConfig::default(),
        }
    }
}

/// Sparse configuration layer used when merging XDG, `.editorconfig`, project, and CLI settings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PartialConfig {
    pub toml_version: Option<TomlVersion>,
    pub indent_style: Option<IndentStyle>,
    pub indent_width: Option<usize>,
    pub line_width: Option<usize>,
    pub end_of_line: Option<EndOfLine>,
    pub insert_final_newline: Option<bool>,
    pub array_trailing_comma: Option<bool>,
    pub table_blank_lines: Option<usize>,
    pub allowed_blank_lines: Option<usize>,
    pub align_entries: Option<bool>,
    pub align_comments: Option<bool>,
    pub sort_keys: Option<bool>,
    pub sort_tables: Option<bool>,
    pub sort_arrays: Option<bool>,
    pub sort_inline_tables: Option<bool>,
    pub sort_method: Option<SortMethod>,
    pub trim_trailing_whitespace: Option<bool>,
    pub quote_keys: Option<KeyQuote>,
    pub quote_style: Option<QuoteStyle>,
    pub sort_array_of_tables: Option<Vec<ArrayOfTablesRule>>,
    pub table_depth: Option<usize>,
    pub expand_tables: Option<Vec<String>>,
    pub collapse_tables: Option<Vec<String>>,
    pub collapse_arrays_of_tables: Option<bool>,
    pub collapse_empty_tables: Option<bool>,
    pub skip_collapse_on_line_width: Option<bool>,
    pub collapse_commented_only_tables: Option<bool>,
}

impl PartialConfig {
    /// Merge `other` on top of `self`; any `Some` field in `other` overrides `self`.
    pub fn merge_from(&mut self, other: &PartialConfig) {
        if other.toml_version.is_some() {
            self.toml_version = other.toml_version;
        }
        if other.indent_style.is_some() {
            self.indent_style = other.indent_style;
        }
        if other.indent_width.is_some() {
            self.indent_width = other.indent_width;
        }
        if other.line_width.is_some() {
            self.line_width = other.line_width;
        }
        if other.end_of_line.is_some() {
            self.end_of_line = other.end_of_line;
        }
        if other.insert_final_newline.is_some() {
            self.insert_final_newline = other.insert_final_newline;
        }
        if other.array_trailing_comma.is_some() {
            self.array_trailing_comma = other.array_trailing_comma;
        }
        if other.table_blank_lines.is_some() {
            self.table_blank_lines = other.table_blank_lines;
        }
        if other.allowed_blank_lines.is_some() {
            self.allowed_blank_lines = other.allowed_blank_lines;
        }
        if other.align_entries.is_some() {
            self.align_entries = other.align_entries;
        }
        if other.align_comments.is_some() {
            self.align_comments = other.align_comments;
        }
        if other.sort_keys.is_some() {
            self.sort_keys = other.sort_keys;
        }
        if other.sort_tables.is_some() {
            self.sort_tables = other.sort_tables;
        }
        if other.sort_arrays.is_some() {
            self.sort_arrays = other.sort_arrays;
        }
        if other.sort_inline_tables.is_some() {
            self.sort_inline_tables = other.sort_inline_tables;
        }
        if other.sort_method.is_some() {
            self.sort_method = other.sort_method;
        }
        if other.trim_trailing_whitespace.is_some() {
            self.trim_trailing_whitespace = other.trim_trailing_whitespace;
        }
        if other.quote_keys.is_some() {
            self.quote_keys = other.quote_keys;
        }
        if other.quote_style.is_some() {
            self.quote_style = other.quote_style;
        }
        if other.sort_array_of_tables.is_some() {
            self.sort_array_of_tables = other.sort_array_of_tables.clone();
        }
        if other.table_depth.is_some() {
            self.table_depth = other.table_depth;
        }
        if other.expand_tables.is_some() {
            self.expand_tables = other.expand_tables.clone();
        }
        if other.collapse_tables.is_some() {
            self.collapse_tables = other.collapse_tables.clone();
        }
        if other.collapse_arrays_of_tables.is_some() {
            self.collapse_arrays_of_tables = other.collapse_arrays_of_tables;
        }
        if other.collapse_empty_tables.is_some() {
            self.collapse_empty_tables = other.collapse_empty_tables;
        }
        if other.skip_collapse_on_line_width.is_some() {
            self.skip_collapse_on_line_width = other.skip_collapse_on_line_width;
        }
        if other.collapse_commented_only_tables.is_some() {
            self.collapse_commented_only_tables = other.collapse_commented_only_tables;
        }
    }

    /// Apply all set fields onto `config`.
    pub fn apply_to(&self, config: &mut Config) {
        if let Some(v) = self.toml_version {
            config.toml_version = v;
        }
        if let Some(v) = self.indent_style {
            config.indent_style = v;
        }
        if let Some(v) = self.indent_width {
            config.indent_width = v;
        }
        if let Some(v) = self.line_width {
            config.line_width = v;
        }
        if let Some(v) = self.end_of_line {
            config.end_of_line = v;
        }
        if let Some(v) = self.insert_final_newline {
            config.insert_final_newline = v;
        }
        if let Some(v) = self.array_trailing_comma {
            config.array_trailing_comma = v;
        }
        if let Some(v) = self.table_blank_lines {
            config.table_blank_lines = v;
        }
        if let Some(v) = self.allowed_blank_lines {
            config.allowed_blank_lines = v;
        }
        if let Some(v) = self.align_entries {
            config.align_entries = v;
        }
        if let Some(v) = self.align_comments {
            config.align_comments = v;
        }
        if let Some(v) = self.sort_keys {
            config.sort_keys = v;
        }
        if let Some(v) = self.sort_tables {
            config.sort_tables = v;
        }
        if let Some(v) = self.sort_arrays {
            config.sort_arrays = v;
        }
        if let Some(v) = self.sort_inline_tables {
            config.sort_inline_tables = v;
        }
        if let Some(v) = self.sort_method {
            config.sort_method = v;
        }
        if let Some(v) = self.trim_trailing_whitespace {
            config.trim_trailing_whitespace = v;
        }
        if let Some(v) = self.quote_keys {
            config.quote.keys = v;
        }
        if let Some(v) = self.quote_style {
            config.quote.style = v;
        }
        if let Some(ref rules) = self.sort_array_of_tables {
            config.sort.array_of_tables = rules.clone();
        }
        if self.table_depth.is_some() {
            config.table_depth = self.table_depth;
        }
        if let Some(ref v) = self.expand_tables {
            config.expand_tables = v.clone();
        }
        if let Some(ref v) = self.collapse_tables {
            config.collapse_tables = v.clone();
        }
        if let Some(v) = self.collapse_arrays_of_tables {
            config.collapse_arrays_of_tables = v;
        }
        if let Some(v) = self.collapse_empty_tables {
            config.collapse_empty_tables = v;
        }
        if let Some(v) = self.skip_collapse_on_line_width {
            config.skip_collapse_on_line_width = v;
        }
        if let Some(v) = self.collapse_commented_only_tables {
            config.collapse_commented_only_tables = v;
        }
    }
}

/// Error returned when a config file cannot be read, parsed, or contains invalid keys/values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub message: String,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ConfigError {}

/// Resolve effective [`Config`] for `target_path` using layered precedence:
///
/// - Without `explicit_config`:
///   `defaults → XDG user config → .editorconfig → project config → CLI flags`
/// - With `explicit_config`:
///   `defaults → .editorconfig → explicit config → CLI flags`
pub fn resolve_config(
    target_path: Option<&Path>,
    explicit_config: Option<&Path>,
    cli_overrides: &PartialConfig,
) -> Result<Config, ConfigError> {
    let mut config = Config::default();

    let discovery_path = match target_path {
        Some(path) => Some(abs_path(path)),
        None => std::env::current_dir().ok().map(|cwd| cwd.join("_.toml")),
    };

    if explicit_config.is_none()
        && let Some(xdg_path) = xdg_config_path()
        && xdg_path.is_file()
    {
        let xdg = load_config_file(&xdg_path)?;
        xdg.apply_to(&mut config);
    }

    if let Some(path) = discovery_path.as_deref() {
        let ec = resolve_editorconfig(path)?;
        ec.apply_to(&mut config);
    }

    if let Some(explicit) = explicit_config {
        let explicit_cfg = load_config_file(explicit)?;
        explicit_cfg.apply_to(&mut config);
    } else if let Some(path) = discovery_path.as_deref()
        && let Some(project_path) = find_project_config(path)
    {
        let project_cfg = load_config_file(&project_path)?;
        project_cfg.apply_to(&mut config);
    }

    cli_overrides.apply_to(&mut config);
    config.cli_overrides = cli_overrides.clone();
    Ok(config)
}

/// Return the XDG user config path (`$XDG_CONFIG_HOME/toml-fmt/config.toml`),
/// falling back to `$HOME/.config/toml-fmt/config.toml` when `XDG_CONFIG_HOME`
/// is unset or empty.
pub fn xdg_config_path() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        let base = PathBuf::from(xdg);
        if base.is_absolute() {
            return Some(base.join("toml-fmt").join("config.toml"));
        }
    }
    let home = std::env::var_os("HOME")?;
    if home.is_empty() {
        return None;
    }
    Some(
        PathBuf::from(home)
            .join(".config")
            .join("toml-fmt")
            .join("config.toml"),
    )
}

/// Walk upward from `target_path`'s parent directory looking for
/// `.config/toml-fmt.toml` (preferred) or `toml-fmt.toml`.
pub fn find_project_config(target_path: &Path) -> Option<PathBuf> {
    let start_dir = if target_path.is_dir() {
        target_path
    } else {
        target_path.parent()?
    };

    for dir in start_dir.ancestors() {
        let dot_config = dir.join(".config").join("toml-fmt.toml");
        if dot_config.is_file() {
            return Some(dot_config);
        }
        let root_config = dir.join("toml-fmt.toml");
        if root_config.is_file() {
            return Some(root_config);
        }
    }
    None
}

/// Load and strictly parse a `toml-fmt` TOML configuration file.
pub fn load_config_file(path: &Path) -> Result<PartialConfig, ConfigError> {
    let content = fs::read_to_string(path).map_err(|err| ConfigError {
        message: format!("{}: {err}", path.display()),
    })?;
    parse_config_str(&content, Some(path))
}

/// Strictly parse a `toml-fmt` configuration document, rejecting unknown keys and invalid values.
pub fn parse_config_str(input: &str, source: Option<&Path>) -> Result<PartialConfig, ConfigError> {
    let doc: DocumentMut = input.parse().map_err(|err: toml_edit::TomlError| {
        config_error(source, &format!("invalid TOML config: {err}"))
    })?;

    let mut cfg = PartialConfig::default();

    for (key, item) in doc.as_table().iter() {
        match key {
            "toml_version" => {
                let s = expect_str(source, key, item)?;
                cfg.toml_version = Some(match s {
                    "v1.0.0" => TomlVersion::V1_0_0,
                    "v1.1.0" => TomlVersion::V1_1_0,
                    other => {
                        return Err(config_error(
                            source,
                            &format!(
                                "invalid value for '{key}': expected \"v1.0.0\" or \"v1.1.0\", got \"{other}\""
                            ),
                        ));
                    }
                });
            }
            "indent_style" => {
                let s = expect_str(source, key, item)?;
                cfg.indent_style = Some(match s {
                    "space" => IndentStyle::Space,
                    "tab" => IndentStyle::Tab,
                    other => {
                        return Err(config_error(
                            source,
                            &format!(
                                "invalid value for '{key}': expected \"space\" or \"tab\", got \"{other}\""
                            ),
                        ));
                    }
                });
            }
            "indent_width" => {
                cfg.indent_width = Some(expect_positive_usize(source, key, item)?);
            }
            "line_width" => {
                cfg.line_width = Some(expect_positive_usize(source, key, item)?);
            }
            "end_of_line" => {
                let s = expect_str(source, key, item)?;
                cfg.end_of_line = Some(match s {
                    "auto" => EndOfLine::Auto,
                    "lf" => EndOfLine::Lf,
                    "crlf" => EndOfLine::Crlf,
                    other => {
                        return Err(config_error(
                            source,
                            &format!(
                                "invalid value for '{key}': expected \"auto\", \"lf\", or \"crlf\", got \"{other}\""
                            ),
                        ));
                    }
                });
            }
            "insert_final_newline" => {
                cfg.insert_final_newline = Some(expect_bool(source, key, item)?);
            }
            "array_trailing_comma" => {
                cfg.array_trailing_comma = Some(expect_bool(source, key, item)?);
            }
            "table_blank_lines" => {
                cfg.table_blank_lines = Some(expect_usize(source, key, item)?);
            }
            "allowed_blank_lines" => {
                cfg.allowed_blank_lines = Some(expect_usize(source, key, item)?);
            }
            "align_entries" => {
                cfg.align_entries = Some(expect_bool(source, key, item)?);
            }
            "align_comments" => {
                cfg.align_comments = Some(expect_bool(source, key, item)?);
            }
            "table_depth" => {
                cfg.table_depth = Some(expect_usize(source, key, item)?);
            }
            "expand_tables" => {
                cfg.expand_tables = Some(expect_key_path_array(source, key, item)?);
            }
            "collapse_tables" => {
                cfg.collapse_tables = Some(expect_key_path_array(source, key, item)?);
            }
            "collapse_arrays_of_tables" => {
                cfg.collapse_arrays_of_tables = Some(expect_bool(source, key, item)?);
            }
            "collapse_empty_tables" => {
                cfg.collapse_empty_tables = Some(expect_bool(source, key, item)?);
            }
            "skip_collapse_on_line_width" => {
                cfg.skip_collapse_on_line_width = Some(expect_bool(source, key, item)?);
            }
            "collapse_commented_only_tables" => {
                cfg.collapse_commented_only_tables = Some(expect_bool(source, key, item)?);
            }
            "sort_keys" => {
                cfg.sort_keys = Some(expect_bool(source, key, item)?);
            }
            "sort_tables" => {
                cfg.sort_tables = Some(expect_bool(source, key, item)?);
            }
            "sort_arrays" => {
                cfg.sort_arrays = Some(expect_bool(source, key, item)?);
            }
            "sort_inline_tables" => {
                cfg.sort_inline_tables = Some(expect_bool(source, key, item)?);
            }
            "sort_method" => {
                let s = expect_str(source, key, item)?;
                cfg.sort_method = Some(match s {
                    "lexicographic" => SortMethod::Lexicographic,
                    "version_sort" => SortMethod::VersionSort,
                    other => {
                        return Err(config_error(
                            source,
                            &format!(
                                "invalid value for '{key}': expected \"lexicographic\" or \"version_sort\", got \"{other}\""
                            ),
                        ));
                    }
                });
            }
            "quote" => {
                parse_quote_section(source, item, &mut cfg)?;
            }
            "sort" => {
                parse_sort_section(source, item, &mut cfg)?;
            }
            other => {
                return Err(config_error(
                    source,
                    &format!("unknown config key '{other}'"),
                ));
            }
        }
    }

    Ok(cfg)
}

fn parse_quote_section(
    source: Option<&Path>,
    item: &Item,
    cfg: &mut PartialConfig,
) -> Result<(), ConfigError> {
    let table = item
        .as_table_like()
        .ok_or_else(|| config_error(source, "invalid value for 'quote': expected a table"))?;

    for (sub_key, sub_item) in table.iter() {
        let full_key = format!("quote.{sub_key}");
        match sub_key {
            "keys" => {
                let s = expect_str(source, &full_key, sub_item)?;
                cfg.quote_keys = Some(match s {
                    "preserve" => KeyQuote::Preserve,
                    "remove" => KeyQuote::Remove,
                    other => {
                        return Err(config_error(
                            source,
                            &format!(
                                "invalid value for '{full_key}': expected \"preserve\" or \"remove\", got \"{other}\""
                            ),
                        ));
                    }
                });
            }
            "style" => {
                let s = expect_str(source, &full_key, sub_item)?;
                cfg.quote_style = Some(match s {
                    "preserve" => QuoteStyle::Preserve,
                    "double" => QuoteStyle::Double,
                    "single" => QuoteStyle::Single,
                    other => {
                        return Err(config_error(
                            source,
                            &format!(
                                "invalid value for '{full_key}': expected \"preserve\", \"double\", or \"single\", got \"{other}\""
                            ),
                        ));
                    }
                });
            }
            _ => {
                return Err(config_error(
                    source,
                    &format!("unknown config key '{full_key}'"),
                ));
            }
        }
    }

    Ok(())
}

fn parse_sort_section(
    source: Option<&Path>,
    item: &Item,
    cfg: &mut PartialConfig,
) -> Result<(), ConfigError> {
    let table = item
        .as_table_like()
        .ok_or_else(|| config_error(source, "invalid value for 'sort': expected a table"))?;

    for (sub_key, sub_item) in table.iter() {
        let full_key = format!("sort.{sub_key}");
        match sub_key {
            "array_of_tables" => {
                let rules = parse_array_of_tables_rules(source, sub_item)?;
                cfg.sort_array_of_tables = Some(rules);
            }
            _ => {
                return Err(config_error(
                    source,
                    &format!("unknown config key '{full_key}'"),
                ));
            }
        }
    }

    Ok(())
}

fn parse_array_of_tables_rules(
    source: Option<&Path>,
    item: &Item,
) -> Result<Vec<ArrayOfTablesRule>, ConfigError> {
    let base_dir = source.and_then(config_base_dir);
    let mut rules = Vec::new();

    match item {
        Item::ArrayOfTables(aot) => {
            for table in aot.iter() {
                rules.push(parse_single_aot_rule(source, table, base_dir.clone())?);
            }
        }
        Item::Value(Value::Array(arr)) => {
            for elem in arr.iter() {
                let tbl = elem.as_inline_table().ok_or_else(|| {
                    config_error(
                        source,
                        "invalid value for 'sort.array_of_tables': expected an array of tables",
                    )
                })?;
                rules.push(parse_single_aot_rule(source, tbl, base_dir.clone())?);
            }
        }
        _ => {
            return Err(config_error(
                source,
                "invalid value for 'sort.array_of_tables': expected an array of tables",
            ));
        }
    }

    Ok(rules)
}

fn parse_single_aot_rule(
    source: Option<&Path>,
    table: &dyn toml_edit::TableLike,
    base_dir: Option<PathBuf>,
) -> Result<ArrayOfTablesRule, ConfigError> {
    let mut files: Vec<String> = Vec::new();
    let mut path: Option<String> = None;
    let mut by = ArraySortBy::FirstKey;
    let mut order = SortOrder::Ascending;
    let mut method: Option<SortMethod> = None;

    for (key, item) in table.iter() {
        let full_key = format!("sort.array_of_tables.{key}");
        match key {
            "files" => {
                let arr = item.as_value().and_then(Value::as_array).ok_or_else(|| {
                    config_error(
                        source,
                        &format!("invalid value for '{full_key}': expected an array of strings"),
                    )
                })?;
                for elem in arr.iter() {
                    let s = elem.as_str().ok_or_else(|| {
                        config_error(
                            source,
                            &format!(
                                "invalid value for '{full_key}': expected an array of strings"
                            ),
                        )
                    })?;
                    if s.is_empty() {
                        return Err(config_error(
                            source,
                            &format!(
                                "invalid value for '{full_key}': glob pattern must not be empty"
                            ),
                        ));
                    }
                    files.push(s.to_owned());
                }
            }
            "path" => {
                let s = expect_str(source, &full_key, item)?;
                crate::array_table_sort::parse_json_path(s)
                    .map_err(|msg| config_error(source, &format!("invalid '{full_key}': {msg}")))?;
                path = Some(s.to_owned());
            }
            "by" => {
                let s = expect_str(source, &full_key, item)?;
                if s.is_empty() {
                    return Err(config_error(
                        source,
                        &format!("invalid value for '{full_key}': key name must not be empty"),
                    ));
                }
                by = if s == "first_key" {
                    ArraySortBy::FirstKey
                } else {
                    ArraySortBy::Key(s.to_owned())
                };
            }
            "order" => {
                let s = expect_str(source, &full_key, item)?;
                order = match s {
                    "ascending" => SortOrder::Ascending,
                    "descending" => SortOrder::Descending,
                    other => {
                        return Err(config_error(
                            source,
                            &format!(
                                "invalid value for '{full_key}': expected \"ascending\" or \"descending\", got \"{other}\""
                            ),
                        ));
                    }
                };
            }
            "method" => {
                let s = expect_str(source, &full_key, item)?;
                method = Some(match s {
                    "lexicographic" => SortMethod::Lexicographic,
                    "version_sort" => SortMethod::VersionSort,
                    other => {
                        return Err(config_error(
                            source,
                            &format!(
                                "invalid value for '{full_key}': expected \"lexicographic\" or \"version_sort\", got \"{other}\""
                            ),
                        ));
                    }
                });
            }
            _ => {
                return Err(config_error(
                    source,
                    &format!("unknown config key '{full_key}'"),
                ));
            }
        }
    }

    let path = path
        .ok_or_else(|| config_error(source, "missing required key 'sort.array_of_tables.path'"))?;

    Ok(ArrayOfTablesRule {
        files,
        base_dir,
        path,
        by,
        order,
        method,
    })
}

fn config_base_dir(path: &Path) -> Option<PathBuf> {
    let abs = abs_path(path);
    let parent = abs.parent()?;
    if abs.file_name().and_then(|n| n.to_str()) == Some("toml-fmt.toml")
        && parent.file_name().and_then(|n| n.to_str()) == Some(".config")
        && let Some(repo_root) = parent.parent()
    {
        return Some(repo_root.to_path_buf());
    }
    Some(parent.to_path_buf())
}

pub(crate) fn abs_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    }
}

fn config_error(source: Option<&Path>, msg: &str) -> ConfigError {
    let message = match source {
        Some(path) => format!("{}: {msg}", path.display()),
        None => msg.to_owned(),
    };
    ConfigError { message }
}

fn expect_str<'a>(
    source: Option<&Path>,
    key: &str,
    item: &'a Item,
) -> Result<&'a str, ConfigError> {
    match item.as_value() {
        Some(Value::String(s)) => Ok(s.value().as_str()),
        _ => Err(config_error(
            source,
            &format!("invalid value for '{key}': expected a string"),
        )),
    }
}

fn expect_bool(source: Option<&Path>, key: &str, item: &Item) -> Result<bool, ConfigError> {
    match item.as_value() {
        Some(Value::Boolean(b)) => Ok(*b.value()),
        _ => Err(config_error(
            source,
            &format!("invalid value for '{key}': expected a boolean"),
        )),
    }
}

fn expect_usize(source: Option<&Path>, key: &str, item: &Item) -> Result<usize, ConfigError> {
    match item.as_value() {
        Some(Value::Integer(n)) => {
            let val = *n.value();
            if val < 0 {
                return Err(config_error(
                    source,
                    &format!(
                        "invalid value for '{key}': expected a non-negative integer, got {val}"
                    ),
                ));
            }
            usize::try_from(val).map_err(|_| {
                config_error(
                    source,
                    &format!("invalid value for '{key}': integer {val} is out of range"),
                )
            })
        }
        _ => Err(config_error(
            source,
            &format!("invalid value for '{key}': expected a non-negative integer"),
        )),
    }
}

fn expect_positive_usize(
    source: Option<&Path>,
    key: &str,
    item: &Item,
) -> Result<usize, ConfigError> {
    let val = expect_usize(source, key, item)?;
    if val == 0 {
        return Err(config_error(
            source,
            &format!("invalid value for '{key}': expected a positive integer, got 0"),
        ));
    }
    Ok(val)
}

fn expect_key_path_array(
    source: Option<&Path>,
    key: &str,
    item: &Item,
) -> Result<Vec<String>, ConfigError> {
    let Some(Value::Array(arr)) = item.as_value() else {
        return Err(config_error(
            source,
            &format!("invalid value for '{key}': expected an array of TOML key paths"),
        ));
    };
    let mut paths = Vec::with_capacity(arr.len());
    for elem in arr.iter() {
        let Value::String(s) = elem else {
            return Err(config_error(
                source,
                &format!("invalid value for '{key}': expected an array of TOML key paths"),
            ));
        };
        let raw = s.value().as_str();
        parse_key_path(raw)
            .map_err(|msg| config_error(source, &format!("invalid value for '{key}': {msg}")))?;
        paths.push(raw.to_owned());
    }
    Ok(paths)
}

pub(crate) fn parse_key_path(raw: &str) -> Result<Vec<String>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("empty TOML key path".to_owned());
    }
    let keys =
        Key::parse(trimmed).map_err(|err| format!("invalid TOML key path \"{raw}\": {err}"))?;
    if keys.is_empty() {
        return Err(format!("invalid TOML key path \"{raw}\""));
    }
    Ok(keys.into_iter().map(|k| k.get().to_owned()).collect())
}
