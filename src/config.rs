use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use toml_edit::Key;

use crate::editorconfig::resolve_editorconfig;
use crate::glob::pattern_matches_file;

/// Target TOML specification version for parsing and formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub enum TomlVersion {
    /// Strict TOML v1.0.0 syntax (never emits multiline inline tables or trailing commas in inline tables).
    #[serde(rename = "v1.0.0")]
    V1_0_0,
    /// TOML v1.1.0 syntax (default).
    #[default]
    #[serde(rename = "v1.1.0")]
    V1_1_0,
}

/// Indentation character style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum IndentStyle {
    /// Spaces (default).
    #[default]
    Space,
    /// Horizontal tab characters.
    Tab,
}

/// Indentation column width (`>= 1`) or `"tab"` (defer to `tab_width`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndentSize {
    /// Explicit column count (`>= 1`).
    Spaces(usize),
    /// Use `tab_width` (falling back to `2` if unset).
    Tab,
}

impl Default for IndentSize {
    fn default() -> Self {
        Self::Spaces(2)
    }
}

impl<'de> Deserialize<'de> for IndentSize {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct IndentSizeVisitor;

        impl serde::de::Visitor<'_> for IndentSizeVisitor {
            type Value = IndentSize;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a positive integer or \"tab\"")
            }

            fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                if v < 1 {
                    return Err(E::custom(format!(
                        "expected a positive integer or \"tab\", got {v}"
                    )));
                }
                usize::try_from(v)
                    .map(IndentSize::Spaces)
                    .map_err(|_| E::custom(format!("integer out of range: {v}")))
            }

            fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                if v < 1 {
                    return Err(E::custom(format!(
                        "expected a positive integer or \"tab\", got {v}"
                    )));
                }
                usize::try_from(v)
                    .map(IndentSize::Spaces)
                    .map_err(|_| E::custom(format!("integer out of range: {v}")))
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                if v == "tab" {
                    Ok(IndentSize::Tab)
                } else {
                    Err(E::custom(format!(
                        "expected a positive integer or \"tab\", got \"{v}\""
                    )))
                }
            }
        }

        deserializer.deserialize_any(IndentSizeVisitor)
    }
}

/// Maximum line length threshold (`>= 1`) or `"off"` to disable line-width wrapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaxLineLength {
    /// Wrap/expand lines exceeding this column count (`>= 1`).
    Columns(usize),
    /// Disable line-width wrapping thresholds and `collapse.skip_on_max_line_length`.
    Off,
}

impl MaxLineLength {
    /// Return the numeric column limit, or `None` when set to `"off"`.
    pub fn as_limit(self) -> Option<usize> {
        match self {
            Self::Columns(n) => Some(n),
            Self::Off => None,
        }
    }
}

impl Default for MaxLineLength {
    fn default() -> Self {
        Self::Columns(80)
    }
}

impl<'de> Deserialize<'de> for MaxLineLength {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct MaxLineLengthVisitor;

        impl serde::de::Visitor<'_> for MaxLineLengthVisitor {
            type Value = MaxLineLength;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a positive integer or \"off\"")
            }

            fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                if v < 1 {
                    return Err(E::custom(format!(
                        "expected a positive integer or \"off\", got {v}"
                    )));
                }
                usize::try_from(v)
                    .map(MaxLineLength::Columns)
                    .map_err(|_| E::custom(format!("integer out of range: {v}")))
            }

            fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                if v < 1 {
                    return Err(E::custom(format!(
                        "expected a positive integer or \"off\", got {v}"
                    )));
                }
                usize::try_from(v)
                    .map(MaxLineLength::Columns)
                    .map_err(|_| E::custom(format!("integer out of range: {v}")))
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                if v == "off" {
                    Ok(MaxLineLength::Off)
                } else {
                    Err(E::custom(format!(
                        "expected a positive integer or \"off\", got \"{v}\""
                    )))
                }
            }
        }

        deserializer.deserialize_any(MaxLineLengthVisitor)
    }
}

/// Output line ending style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum SortMethod {
    /// Unicode case-sensitive lexicographic order (default).
    #[default]
    Lexicographic,
    /// `tombi` / Rust Style Guide version-sort order.
    VersionSort,
}

/// Key unquoting policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum KeyQuote {
    /// Keep existing key quoting as written (default).
    #[default]
    Preserve,
    /// Strip quotes from bare-safe ASCII key segments (`[A-Za-z0-9_-]+`).
    Remove,
}

/// Quote style normalization policy for string values and non-bare keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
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
///
/// File scoping is handled by `[override."<path-or-glob>"]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrayOfTablesRule {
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
            path: String::new(),
            by: ArraySortBy::FirstKey,
            order: SortOrder::Ascending,
            method: None,
        }
    }
}

/// Table expansion options (`[expand]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpandConfig {
    /// Target **Table Depth** at or below which dotted keys expand into `[table]` headers.
    pub table_depth: Option<usize>,
    /// Table key paths always written with explicit `[table]` headers.
    pub tables: Vec<String>,
    /// Whether eligible inline tables expand into `[table]` headers.
    pub inline_tables: bool,
    /// Whether empty `{}` inline tables expand into empty `[name]` headers.
    pub empty_inline_tables: bool,
    /// Whether nested inline tables recurse while still eligible to expand.
    pub nested_inline_tables: bool,
    /// Whether `expand.tables` paths expand inline tables while `inline_tables` is false.
    pub explicit_inline_tables: bool,
}

impl Default for ExpandConfig {
    fn default() -> Self {
        Self {
            table_depth: None,
            tables: Vec::new(),
            inline_tables: false,
            empty_inline_tables: false,
            nested_inline_tables: true,
            explicit_inline_tables: false,
        }
    }
}

/// Table collapse options (`[collapse]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollapseConfig {
    /// Target **Table Depth** above which tables collapse into dotted keys.
    pub table_depth: Option<usize>,
    /// Whether `[[array_of_tables]]` deeper than `collapse.table_depth` collapse into inline-table arrays.
    pub arrays_of_tables: bool,
    /// Whether empty leaf tables deeper than `collapse.table_depth` collapse into `name = {}`.
    pub empty_tables: bool,
    /// Whether to skip collapsing a table if any collapsed `key = value` entry would exceed `max_line_length`.
    pub skip_on_max_line_length: bool,
    /// Whether tables containing only comments (no active keys) may collapse.
    pub commented_only_tables: bool,
    /// Table key paths always collapsed into dotted keys.
    pub tables: Vec<String>,
}

impl Default for CollapseConfig {
    fn default() -> Self {
        Self {
            table_depth: None,
            arrays_of_tables: false,
            empty_tables: true,
            skip_on_max_line_length: false,
            commented_only_tables: false,
            tables: Vec::new(),
        }
    }
}

/// Internal provenance entry for merged `expand.tables` / `collapse.tables` lists.
#[doc(hidden)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankedTablePath {
    /// Raw TOML key path string.
    pub path: String,
    /// `true` for `collapse.tables`, `false` for `expand.tables`.
    pub collapse: bool,
    /// Monotonic rank assigned during resolution: higher rank wins exact same-path ties.
    pub rank: u32,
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
    /// Indentation column count (`>= 1`) or `"tab"` (resolves from `tab_width`).
    pub indent_size: IndentSize,
    /// Width of a tab character in columns (defaults to numeric `indent_size`, else `2`).
    pub tab_width: usize,
    /// Target maximum line length before arrays and inline tables expand, or `"off"`.
    pub max_line_length: MaxLineLength,
    /// Whether `.editorconfig` files are discovered and applied.
    pub respect_editorconfig: bool,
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
    /// Strip trailing spaces/tabs outside multiline strings.
    pub trim_trailing_whitespace: bool,
    /// Key unquoting and quote-style normalization options (`[quote]`).
    pub quote: QuoteConfig,
    /// Targeted sorting options (`[sort]`).
    pub sort: SortConfig,
    /// Table expansion options (`[expand]`).
    pub expand: ExpandConfig,
    /// Table collapse options (`[collapse]`).
    pub collapse: CollapseConfig,
    /// Internal provenance ranks populated by [`resolve_config`] so merged layers
    /// and overrides break exact same-path ties in document/layer order.
    #[doc(hidden)]
    pub reshape_table_ranks: Vec<RankedTablePath>,
    /// Explicit CLI flag overrides captured by [`resolve_config`], used to keep CLI flags
    /// above **Comment Directives** without letting default values clobber directives.
    pub cli_overrides: PartialConfig,
}

impl Config {
    /// Effective indentation column width: numeric `indent_size`, or `tab_width` when `"tab"`.
    pub fn effective_indent_width(&self) -> usize {
        match self.indent_size {
            IndentSize::Spaces(n) => n,
            IndentSize::Tab => self.tab_width,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            toml_version: TomlVersion::V1_1_0,
            indent_style: IndentStyle::Space,
            indent_size: IndentSize::Spaces(2),
            tab_width: 2,
            max_line_length: MaxLineLength::Columns(80),
            respect_editorconfig: true,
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
            expand: ExpandConfig::default(),
            collapse: CollapseConfig::default(),
            reshape_table_ranks: Vec::new(),
            cli_overrides: PartialConfig::default(),
        }
    }
}

/// Sparse configuration layer used when merging XDG, `.editorconfig`, project, and CLI settings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PartialConfig {
    pub toml_version: Option<TomlVersion>,
    pub indent_style: Option<IndentStyle>,
    pub indent_size: Option<IndentSize>,
    pub tab_width: Option<usize>,
    pub max_line_length: Option<MaxLineLength>,
    pub respect_editorconfig: Option<bool>,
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
    pub expand_table_depth: Option<usize>,
    pub expand_tables: Option<Vec<String>>,
    pub expand_inline_tables: Option<bool>,
    pub expand_empty_inline_tables: Option<bool>,
    pub expand_nested_inline_tables: Option<bool>,
    pub expand_explicit_inline_tables: Option<bool>,
    pub collapse_table_depth: Option<usize>,
    pub collapse_tables: Option<Vec<String>>,
    pub collapse_arrays_of_tables: Option<bool>,
    pub collapse_empty_tables: Option<bool>,
    pub collapse_skip_on_max_line_length: Option<bool>,
    pub collapse_commented_only_tables: Option<bool>,
}

pub(crate) fn merge_opt<T: Clone>(dst: &mut Option<T>, src: &Option<T>) {
    if src.is_some() {
        *dst = src.clone();
    }
}

impl PartialConfig {
    /// Merge `other` on top of `self`; any `Some` field in `other` overrides `self`.
    pub fn merge_from(&mut self, other: &PartialConfig) {
        self.merge_scalars_from(other);
        merge_opt(&mut self.sort_array_of_tables, &other.sort_array_of_tables);
        merge_opt(&mut self.expand_tables, &other.expand_tables);
        merge_opt(&mut self.collapse_tables, &other.collapse_tables);
    }

    fn merge_scalars_from(&mut self, other: &PartialConfig) {
        merge_opt(&mut self.toml_version, &other.toml_version);
        merge_opt(&mut self.indent_style, &other.indent_style);
        merge_opt(&mut self.indent_size, &other.indent_size);
        merge_opt(&mut self.tab_width, &other.tab_width);
        merge_opt(&mut self.max_line_length, &other.max_line_length);
        merge_opt(&mut self.respect_editorconfig, &other.respect_editorconfig);
        merge_opt(&mut self.end_of_line, &other.end_of_line);
        merge_opt(&mut self.insert_final_newline, &other.insert_final_newline);
        merge_opt(&mut self.array_trailing_comma, &other.array_trailing_comma);
        merge_opt(&mut self.table_blank_lines, &other.table_blank_lines);
        merge_opt(&mut self.allowed_blank_lines, &other.allowed_blank_lines);
        merge_opt(&mut self.align_entries, &other.align_entries);
        merge_opt(&mut self.align_comments, &other.align_comments);
        merge_opt(&mut self.sort_keys, &other.sort_keys);
        merge_opt(&mut self.sort_tables, &other.sort_tables);
        merge_opt(&mut self.sort_arrays, &other.sort_arrays);
        merge_opt(&mut self.sort_inline_tables, &other.sort_inline_tables);
        merge_opt(&mut self.sort_method, &other.sort_method);
        merge_opt(
            &mut self.trim_trailing_whitespace,
            &other.trim_trailing_whitespace,
        );
        merge_opt(&mut self.quote_keys, &other.quote_keys);
        merge_opt(&mut self.quote_style, &other.quote_style);
        merge_opt(&mut self.expand_table_depth, &other.expand_table_depth);
        merge_opt(&mut self.expand_inline_tables, &other.expand_inline_tables);
        merge_opt(
            &mut self.expand_empty_inline_tables,
            &other.expand_empty_inline_tables,
        );
        merge_opt(
            &mut self.expand_nested_inline_tables,
            &other.expand_nested_inline_tables,
        );
        merge_opt(
            &mut self.expand_explicit_inline_tables,
            &other.expand_explicit_inline_tables,
        );
        merge_opt(&mut self.collapse_table_depth, &other.collapse_table_depth);
        merge_opt(
            &mut self.collapse_arrays_of_tables,
            &other.collapse_arrays_of_tables,
        );
        merge_opt(
            &mut self.collapse_empty_tables,
            &other.collapse_empty_tables,
        );
        merge_opt(
            &mut self.collapse_skip_on_max_line_length,
            &other.collapse_skip_on_max_line_length,
        );
        merge_opt(
            &mut self.collapse_commented_only_tables,
            &other.collapse_commented_only_tables,
        );
    }

    /// Apply all set fields onto `config`.
    pub fn apply_to(&self, config: &mut Config) {
        if let Some(v) = self.toml_version {
            config.toml_version = v;
        }
        if let Some(v) = self.indent_style {
            config.indent_style = v;
        }
        if let Some(v) = self.indent_size {
            config.indent_size = v;
        }
        if let Some(v) = self.tab_width {
            config.tab_width = v;
        }
        if let Some(v) = self.max_line_length {
            config.max_line_length = v;
        }
        if let Some(v) = self.respect_editorconfig {
            config.respect_editorconfig = v;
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
        if self.expand_table_depth.is_some() {
            config.expand.table_depth = self.expand_table_depth;
        }
        if let Some(ref v) = self.expand_tables {
            config.expand.tables = v.clone();
        }
        if let Some(v) = self.expand_inline_tables {
            config.expand.inline_tables = v;
        }
        if let Some(v) = self.expand_empty_inline_tables {
            config.expand.empty_inline_tables = v;
        }
        if let Some(v) = self.expand_nested_inline_tables {
            config.expand.nested_inline_tables = v;
        }
        if let Some(v) = self.expand_explicit_inline_tables {
            config.expand.explicit_inline_tables = v;
        }
        if self.collapse_table_depth.is_some() {
            config.collapse.table_depth = self.collapse_table_depth;
        }
        if let Some(ref v) = self.collapse_tables {
            config.collapse.tables = v.clone();
        }
        if let Some(v) = self.collapse_arrays_of_tables {
            config.collapse.arrays_of_tables = v;
        }
        if let Some(v) = self.collapse_empty_tables {
            config.collapse.empty_tables = v;
        }
        if let Some(v) = self.collapse_skip_on_max_line_length {
            config.collapse.skip_on_max_line_length = v;
        }
        if let Some(v) = self.collapse_commented_only_tables {
            config.collapse.commented_only_tables = v;
        }
    }
}

/// Parsed configuration document containing `[default]` (or bare top-level shorthand)
/// and ordered `[override."<path-or-glob>"]` entries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ParsedConfigFile {
    pub(crate) base_dir: Option<PathBuf>,
    pub(crate) default: PartialConfig,
    pub(crate) default_ignore_files: Vec<String>,
    pub(crate) overrides: Vec<FileOverride>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FileOverride {
    pub(crate) pattern: String,
    pub(crate) settings: PartialConfig,
    pub(crate) ignore_files: Vec<String>,
}

#[derive(Debug, Default)]
struct ResolvedLayer {
    settings: PartialConfig,
    ranked_tables: Vec<RankedTablePath>,
    sort_rules: Vec<ArrayOfTablesRule>,
}

impl ResolvedLayer {
    fn merge_block(&mut self, block: &PartialConfig, next_rank: &mut u32) {
        self.settings.merge_scalars_from(block);

        if block.expand_tables.is_some() || block.collapse_tables.is_some() {
            *next_rank += 1;
            let rank = *next_rank;
            if let Some(ref expand) = block.expand_tables {
                let dst = self.settings.expand_tables.get_or_insert_with(Vec::new);
                for path in expand {
                    dst.push(path.clone());
                    self.ranked_tables.push(RankedTablePath {
                        path: path.clone(),
                        collapse: false,
                        rank,
                    });
                }
            }
            if let Some(ref collapse) = block.collapse_tables {
                let dst = self.settings.collapse_tables.get_or_insert_with(Vec::new);
                for path in collapse {
                    dst.push(path.clone());
                    self.ranked_tables.push(RankedTablePath {
                        path: path.clone(),
                        collapse: true,
                        rank,
                    });
                }
            }
        }

        if let Some(ref rules) = block.sort_array_of_tables {
            // Later matching overrides prepend ahead of earlier overrides and [default]
            // so first-matching-rule-wins honors override precedence.
            let mut combined = rules.clone();
            combined.append(&mut self.sort_rules);
            self.sort_rules = combined;
        }
    }

    fn apply_to(&self, config: &mut Config) {
        let mut scalars = self.settings.clone();
        scalars.sort_array_of_tables = None;
        scalars.expand_tables = None;
        scalars.collapse_tables = None;
        scalars.apply_to(config);

        if let Some(ref expand) = self.settings.expand_tables {
            config.expand.tables.extend(expand.iter().cloned());
        }
        if let Some(ref collapse) = self.settings.collapse_tables {
            config.collapse.tables.extend(collapse.iter().cloned());
        }
        if !self.ranked_tables.is_empty() {
            config
                .reshape_table_ranks
                .extend(self.ranked_tables.iter().cloned());
        }
        if !self.sort_rules.is_empty() {
            let mut combined = self.sort_rules.clone();
            combined.append(&mut config.sort.array_of_tables);
            config.sort.array_of_tables = combined;
        }
    }
}

fn resolve_layer_for_target(
    doc: &ParsedConfigFile,
    target_path: Option<&Path>,
    next_rank: &mut u32,
) -> ResolvedLayer {
    let mut layer = ResolvedLayer::default();
    layer.merge_block(&doc.default, next_rank);
    for ov in &doc.overrides {
        if pattern_matches_file(&ov.pattern, doc.base_dir.as_deref(), target_path) {
            layer.merge_block(&ov.settings, next_rank);
        }
    }
    layer
}

/// Validate that `expand.table_depth <= collapse.table_depth` whenever both are set.
pub(crate) fn validate_depth_pair(
    expand_depth: Option<usize>,
    collapse_depth: Option<usize>,
    prefix: &str,
) -> Result<(), String> {
    if let (Some(expand), Some(collapse)) = (expand_depth, collapse_depth)
        && expand > collapse
    {
        return Err(format!(
            "invalid depth configuration: {prefix}expand.table_depth ({expand}) must be <= {prefix}collapse.table_depth ({collapse})"
        ));
    }
    Ok(())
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

    let xdg_doc = if explicit_config.is_none()
        && let Some(xdg_path) = xdg_config_path()
        && xdg_path.is_file()
    {
        Some(load_config_doc(&xdg_path)?)
    } else {
        None
    };

    let layer_doc = load_layer_doc(discovery_path.as_deref(), explicit_config)?;

    let mut next_rank = 0u32;
    let xdg_layer = xdg_doc
        .as_ref()
        .map(|doc| resolve_layer_for_target(doc, target_path, &mut next_rank));
    let project_layer = layer_doc
        .as_ref()
        .map(|doc| resolve_layer_for_target(doc, target_path, &mut next_rank));

    // Resolve `respect_editorconfig` per target path across
    // defaults -> XDG ([default] + matching [override]) -> project/explicit -> CLI
    // before `.editorconfig` is applied, so disabling it discards all `.editorconfig` keys.
    let mut respect_editorconfig = true;
    if let Some(v) = xdg_layer
        .as_ref()
        .and_then(|c| c.settings.respect_editorconfig)
    {
        respect_editorconfig = v;
    }
    if let Some(v) = project_layer
        .as_ref()
        .and_then(|c| c.settings.respect_editorconfig)
    {
        respect_editorconfig = v;
    }
    if let Some(v) = cli_overrides.respect_editorconfig {
        respect_editorconfig = v;
    }

    let ec_cfg = if respect_editorconfig && let Some(path) = discovery_path.as_deref() {
        Some(resolve_editorconfig(path)?)
    } else {
        None
    };

    if let Some(ref xdg) = xdg_layer {
        xdg.apply_to(&mut config);
    }
    if let Some(ref ec) = ec_cfg {
        ec.apply_to(&mut config);
    }
    if let Some(ref layer) = project_layer {
        layer.apply_to(&mut config);
    }
    cli_overrides.apply_to(&mut config);
    config.respect_editorconfig = respect_editorconfig;

    validate_depth_pair(config.expand.table_depth, config.collapse.table_depth, "")
        .map_err(|msg| ConfigError { message: msg })?;

    let tab_width_set = xdg_layer
        .as_ref()
        .is_some_and(|c| c.settings.tab_width.is_some())
        || ec_cfg.as_ref().is_some_and(|c| c.tab_width.is_some())
        || project_layer
            .as_ref()
            .is_some_and(|c| c.settings.tab_width.is_some())
        || cli_overrides.tab_width.is_some();
    if !tab_width_set {
        config.tab_width = match config.indent_size {
            IndentSize::Spaces(n) => n,
            IndentSize::Tab => 2,
        };
    }

    config.cli_overrides = cli_overrides.clone();
    Ok(config)
}

/// Return whether `target_path` matches the effective `ignore_files` list.
///
/// Stdin (`target_path == None`) is never ignored. Patterns concatenate across
/// `[default]`, matching `[override."..."]` tables in document order, and config
/// layers (XDG then project, or explicit `--config`). Each pattern keeps the
/// `base_dir` of the config file that defined it. A later `!` pattern un-ignores
/// an earlier match.
pub fn file_is_ignored(
    target_path: Option<&Path>,
    explicit_config: Option<&Path>,
) -> Result<bool, ConfigError> {
    let Some(target_path) = target_path else {
        return Ok(false);
    };

    let discovery_path = Some(abs_path(target_path));
    let xdg_doc = if explicit_config.is_none()
        && let Some(xdg_path) = xdg_config_path()
        && xdg_path.is_file()
    {
        Some(load_config_doc(&xdg_path)?)
    } else {
        None
    };
    let layer_doc = load_layer_doc(discovery_path.as_deref(), explicit_config)?;

    let mut ignored = false;
    if let Some(ref doc) = xdg_doc {
        apply_ignore_files(doc, target_path, &mut ignored);
    }
    if let Some(ref doc) = layer_doc {
        apply_ignore_files(doc, target_path, &mut ignored);
    }
    Ok(ignored)
}

fn load_layer_doc(
    discovery_path: Option<&Path>,
    explicit_config: Option<&Path>,
) -> Result<Option<ParsedConfigFile>, ConfigError> {
    if let Some(explicit) = explicit_config {
        Ok(Some(load_config_doc(explicit)?))
    } else if let Some(path) = discovery_path
        && let Some(project_path) = find_project_config(path)
    {
        Ok(Some(load_config_doc(&project_path)?))
    } else {
        Ok(None)
    }
}

fn apply_ignore_files(doc: &ParsedConfigFile, target_path: &Path, ignored: &mut bool) {
    apply_ignore_patterns(
        &doc.default_ignore_files,
        doc.base_dir.as_deref(),
        target_path,
        ignored,
    );
    for ov in &doc.overrides {
        if pattern_matches_file(&ov.pattern, doc.base_dir.as_deref(), Some(target_path)) {
            apply_ignore_patterns(
                &ov.ignore_files,
                doc.base_dir.as_deref(),
                target_path,
                ignored,
            );
        }
    }
}

fn apply_ignore_patterns(
    patterns: &[String],
    base_dir: Option<&Path>,
    target_path: &Path,
    ignored: &mut bool,
) {
    for raw in patterns {
        let (negated, pattern) = match raw.strip_prefix('!') {
            Some(rest) => (true, rest),
            None => (false, raw.as_str()),
        };
        if pattern_matches_file(pattern, base_dir, Some(target_path)) {
            *ignored = !negated;
        }
    }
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

/// Load and strictly parse a `toml-fmt` TOML configuration file, returning the `[default]` layer.
pub fn load_config_file(path: &Path) -> Result<PartialConfig, ConfigError> {
    Ok(load_config_doc(path)?.default)
}

pub(crate) fn load_config_doc(path: &Path) -> Result<ParsedConfigFile, ConfigError> {
    let content = fs::read_to_string(path).map_err(|err| ConfigError {
        message: format!("{}: {err}", path.display()),
    })?;
    parse_config_doc(&content, Some(path))
}

/// Strictly parse a `toml-fmt` configuration document, returning the `[default]` layer.
pub fn parse_config_str(input: &str, source: Option<&Path>) -> Result<PartialConfig, ConfigError> {
    Ok(parse_config_doc(input, source)?.default)
}

pub(crate) fn parse_config_doc(
    input: &str,
    source: Option<&Path>,
) -> Result<ParsedConfigFile, ConfigError> {
    let raw: RawConfigFile = toml_edit::de::from_str(input)
        .map_err(|err| config_error(source, &format!("invalid TOML config: {err}")))?;
    raw.into_parsed(source)
}

/// Preserves TOML document insertion order for `[override."<path-or-glob>"]` entries.
#[derive(Debug, Default)]
struct OrderedOverrides(Vec<(String, RawOverrideConfig)>);

impl<'de> Deserialize<'de> for OrderedOverrides {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct OverridesVisitor;

        impl<'de> serde::de::Visitor<'de> for OverridesVisitor {
            type Value = OrderedOverrides;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter
                    .write_str("a table mapping non-empty path/glob patterns to override tables")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: serde::de::MapAccess<'de>,
            {
                let mut entries = Vec::new();
                while let Some(key) = map.next_key::<String>()? {
                    if key.is_empty() {
                        return Err(serde::de::Error::custom(
                            "override: pattern key must not be empty",
                        ));
                    }
                    let prefix = format!("override.\"{key}\"");
                    let parsed = map.next_value::<RawOverrideConfig>().map_err(|err| {
                        serde::de::Error::custom(prefix_override_error(&err.to_string(), &prefix))
                    })?;
                    entries.push((key, parsed));
                }
                Ok(OrderedOverrides(entries))
            }
        }

        deserializer.deserialize_map(OverridesVisitor)
    }
}

/// Configuration file schema for `toml-fmt` (`.config/toml-fmt.toml` or `toml-fmt.toml`).
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[cfg_attr(test, schemars(title = "toml-fmt configuration"))]
#[serde(deny_unknown_fields)]
struct RawConfigFile {
    /// Default configuration block applied to all files (cannot be mixed with bare top-level keys/tables).
    #[serde(default, deserialize_with = "deserialize_default")]
    #[cfg_attr(test, schemars(with = "RawDefaultConfig"))]
    default: Option<RawDefaultConfig>,
    /// File-glob-scoped configuration overrides keyed by a single non-empty path or glob pattern.
    #[serde(rename = "override", default)]
    #[cfg_attr(test, schemars(schema_with = "overrides_schema"))]
    overrides: Option<OrderedOverrides>,
    /// TOML specification version to accept and emit.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "TomlVersion", extend("default" = "v1.1.0"))
    )]
    toml_version: Option<TomlVersion>,
    /// Indentation character (`space` or `tab`).
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "IndentStyle", extend("default" = "space"))
    )]
    indent_style: Option<IndentStyle>,
    /// Columns per indentation level, or `"tab"` to use `tab_width`.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(schema_with = "indent_size_schema", extend("default" = 2))
    )]
    indent_size: Option<IndentSize>,
    /// Width of a tab character in columns (defaults to numeric `indent_size`, else `2`).
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "usize", range(min = 1), extend("default" = 2))
    )]
    tab_width: Option<usize>,
    /// Target maximum line length before arrays and inline tables expand, or `"off"` to disable wrapping.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(schema_with = "max_line_length_schema", extend("default" = 80))
    )]
    max_line_length: Option<MaxLineLength>,
    /// Whether `.editorconfig` files are discovered and applied.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = true)))]
    respect_editorconfig: Option<bool>,
    /// Output line ending policy (`auto` emits CRLF only when strictly more CRLF than LF endings are present).
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "EndOfLine", extend("default" = "auto"))
    )]
    end_of_line: Option<EndOfLine>,
    /// Whether non-empty output ends with a single newline.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = true)))]
    insert_final_newline: Option<bool>,
    /// Strip trailing spaces/tabs outside multiline strings.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    trim_trailing_whitespace: Option<bool>,
    /// Whether multiline arrays include a trailing comma on the last element.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = true)))]
    array_trailing_comma: Option<bool>,
    /// Number of blank lines between table blocks.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "usize", range(min = 0), extend("default" = 1))
    )]
    table_blank_lines: Option<usize>,
    /// Maximum consecutive blank lines retained elsewhere.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "usize", range(min = 0), extend("default" = 2))
    )]
    allowed_blank_lines: Option<usize>,
    /// Align `=` across consecutive key-value entries in the same group.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    align_entries: Option<bool>,
    /// Align trailing `#` comments across consecutive lines in the same group.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    align_comments: Option<bool>,
    /// Sort keys inside tables (including dotted keys and nested tables).
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    sort_keys: Option<bool>,
    /// Sort `[table]` and `[[array_of_tables]]` sections by header name.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    sort_tables: Option<bool>,
    /// Sort elements inside arrays.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    sort_arrays: Option<bool>,
    /// Sort keys inside inline tables.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    sort_inline_tables: Option<bool>,
    /// String comparison method used for sorting.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "SortMethod", extend("default" = "lexicographic"))
    )]
    sort_method: Option<SortMethod>,
    /// Key unquoting and quote-style normalization options (`[quote]`).
    #[serde(default, deserialize_with = "deserialize_quote")]
    #[cfg_attr(test, schemars(with = "RawQuoteConfig"))]
    quote: Option<RawQuoteConfig>,
    /// Targeted sorting options (`[sort]`).
    #[serde(default, deserialize_with = "deserialize_sort")]
    #[cfg_attr(test, schemars(with = "RawSortConfig"))]
    sort: Option<RawSortConfig>,
    /// Table expansion options (`[expand]`).
    #[serde(default, deserialize_with = "deserialize_expand")]
    #[cfg_attr(test, schemars(with = "RawDefaultExpandConfig"))]
    expand: Option<RawDefaultExpandConfig>,
    /// Table collapse options (`[collapse]`).
    #[serde(default, deserialize_with = "deserialize_collapse")]
    #[cfg_attr(test, schemars(with = "RawDefaultCollapseConfig"))]
    collapse: Option<RawDefaultCollapseConfig>,
    /// Glob patterns for files to skip completely; later `!` patterns un-ignore earlier matches.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(
            schema_with = "non_empty_string_array_schema",
            extend("default" = [])
        )
    )]
    ignore_files: Option<Vec<String>>,
}

/// Configuration block allowed in `[default]`.
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct RawDefaultConfig {
    /// TOML specification version to accept and emit.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "TomlVersion", extend("default" = "v1.1.0"))
    )]
    toml_version: Option<TomlVersion>,
    /// Indentation character (`space` or `tab`).
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "IndentStyle", extend("default" = "space"))
    )]
    indent_style: Option<IndentStyle>,
    /// Columns per indentation level, or `"tab"` to use `tab_width`.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(schema_with = "indent_size_schema", extend("default" = 2))
    )]
    indent_size: Option<IndentSize>,
    /// Width of a tab character in columns (defaults to numeric `indent_size`, else `2`).
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "usize", range(min = 1), extend("default" = 2))
    )]
    tab_width: Option<usize>,
    /// Target maximum line length before arrays and inline tables expand, or `"off"` to disable wrapping.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(schema_with = "max_line_length_schema", extend("default" = 80))
    )]
    max_line_length: Option<MaxLineLength>,
    /// Whether `.editorconfig` files are discovered and applied.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = true)))]
    respect_editorconfig: Option<bool>,
    /// Output line ending policy (`auto` emits CRLF only when strictly more CRLF than LF endings are present).
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "EndOfLine", extend("default" = "auto"))
    )]
    end_of_line: Option<EndOfLine>,
    /// Whether non-empty output ends with a single newline.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = true)))]
    insert_final_newline: Option<bool>,
    /// Strip trailing spaces/tabs outside multiline strings.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    trim_trailing_whitespace: Option<bool>,
    /// Whether multiline arrays include a trailing comma on the last element.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = true)))]
    array_trailing_comma: Option<bool>,
    /// Number of blank lines between table blocks.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "usize", range(min = 0), extend("default" = 1))
    )]
    table_blank_lines: Option<usize>,
    /// Maximum consecutive blank lines retained elsewhere.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "usize", range(min = 0), extend("default" = 2))
    )]
    allowed_blank_lines: Option<usize>,
    /// Align `=` across consecutive key-value entries in the same group.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    align_entries: Option<bool>,
    /// Align trailing `#` comments across consecutive lines in the same group.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    align_comments: Option<bool>,
    /// Sort keys inside tables (including dotted keys and nested tables).
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    sort_keys: Option<bool>,
    /// Sort `[table]` and `[[array_of_tables]]` sections by header name.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    sort_tables: Option<bool>,
    /// Sort elements inside arrays.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    sort_arrays: Option<bool>,
    /// Sort keys inside inline tables.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    sort_inline_tables: Option<bool>,
    /// String comparison method used for sorting.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "SortMethod", extend("default" = "lexicographic"))
    )]
    sort_method: Option<SortMethod>,
    /// Key unquoting and quote-style normalization options (`[default.quote]`).
    #[serde(default, deserialize_with = "deserialize_quote")]
    #[cfg_attr(test, schemars(with = "RawQuoteConfig"))]
    quote: Option<RawQuoteConfig>,
    /// Targeted sorting options (`[default.sort]`).
    #[serde(default, deserialize_with = "deserialize_sort")]
    #[cfg_attr(test, schemars(with = "RawSortConfig"))]
    sort: Option<RawSortConfig>,
    /// Table expansion options (`[default.expand]`).
    #[serde(default, deserialize_with = "deserialize_expand")]
    #[cfg_attr(test, schemars(with = "RawDefaultExpandConfig"))]
    expand: Option<RawDefaultExpandConfig>,
    /// Table collapse options (`[default.collapse]`).
    #[serde(default, deserialize_with = "deserialize_collapse")]
    #[cfg_attr(test, schemars(with = "RawDefaultCollapseConfig"))]
    collapse: Option<RawDefaultCollapseConfig>,
    /// Glob patterns for files to skip completely; later `!` patterns un-ignore earlier matches.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(
            schema_with = "non_empty_string_array_schema",
            extend("default" = [])
        )
    )]
    ignore_files: Option<Vec<String>>,
}

/// Configuration block allowed in `[override."<path-or-glob>"]`.
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct RawOverrideConfig {
    /// TOML specification version to accept and emit.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "TomlVersion", extend("default" = "v1.1.0"))
    )]
    toml_version: Option<TomlVersion>,
    /// Indentation character (`space` or `tab`).
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "IndentStyle", extend("default" = "space"))
    )]
    indent_style: Option<IndentStyle>,
    /// Columns per indentation level, or `"tab"` to use `tab_width`.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(schema_with = "indent_size_schema", extend("default" = 2))
    )]
    indent_size: Option<IndentSize>,
    /// Width of a tab character in columns (defaults to numeric `indent_size`, else `2`).
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "usize", range(min = 1), extend("default" = 2))
    )]
    tab_width: Option<usize>,
    /// Target maximum line length before arrays and inline tables expand, or `"off"` to disable wrapping.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(schema_with = "max_line_length_schema", extend("default" = 80))
    )]
    max_line_length: Option<MaxLineLength>,
    /// Whether `.editorconfig` files are discovered and applied.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = true)))]
    respect_editorconfig: Option<bool>,
    /// Output line ending policy (`auto` emits CRLF only when strictly more CRLF than LF endings are present).
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "EndOfLine", extend("default" = "auto"))
    )]
    end_of_line: Option<EndOfLine>,
    /// Whether non-empty output ends with a single newline.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = true)))]
    insert_final_newline: Option<bool>,
    /// Strip trailing spaces/tabs outside multiline strings.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    trim_trailing_whitespace: Option<bool>,
    /// Whether multiline arrays include a trailing comma on the last element.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = true)))]
    array_trailing_comma: Option<bool>,
    /// Number of blank lines between table blocks.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "usize", range(min = 0), extend("default" = 1))
    )]
    table_blank_lines: Option<usize>,
    /// Maximum consecutive blank lines retained elsewhere.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "usize", range(min = 0), extend("default" = 2))
    )]
    allowed_blank_lines: Option<usize>,
    /// Align `=` across consecutive key-value entries in the same group.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    align_entries: Option<bool>,
    /// Align trailing `#` comments across consecutive lines in the same group.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    align_comments: Option<bool>,
    /// Sort keys inside tables (including dotted keys and nested tables).
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    sort_keys: Option<bool>,
    /// Sort `[table]` and `[[array_of_tables]]` sections by header name.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    sort_tables: Option<bool>,
    /// Sort elements inside arrays.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    sort_arrays: Option<bool>,
    /// Sort keys inside inline tables.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    sort_inline_tables: Option<bool>,
    /// String comparison method used for sorting.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "SortMethod", extend("default" = "lexicographic"))
    )]
    sort_method: Option<SortMethod>,
    /// Key unquoting and quote-style normalization options.
    #[serde(default, deserialize_with = "deserialize_quote")]
    #[cfg_attr(test, schemars(with = "RawQuoteConfig"))]
    quote: Option<RawQuoteConfig>,
    /// Targeted sorting options.
    #[serde(default, deserialize_with = "deserialize_sort")]
    #[cfg_attr(test, schemars(with = "RawSortConfig"))]
    sort: Option<RawSortConfig>,
    /// Table expansion options.
    #[serde(default, deserialize_with = "deserialize_expand")]
    #[cfg_attr(test, schemars(with = "RawOverrideExpandConfig"))]
    expand: Option<RawOverrideExpandConfig>,
    /// Table collapse options.
    #[serde(default, deserialize_with = "deserialize_collapse")]
    #[cfg_attr(test, schemars(with = "RawOverrideCollapseConfig"))]
    collapse: Option<RawOverrideCollapseConfig>,
    /// Glob patterns for files to skip completely; later `!` patterns un-ignore earlier matches.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(
            schema_with = "non_empty_string_array_schema",
            extend("default" = [])
        )
    )]
    ignore_files: Option<Vec<String>>,
}

/// Table expansion options allowed in `[default]` and bare top-level shorthand.
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct RawDefaultExpandConfig {
    /// Target table depth at or below which dotted keys expand into `[table]` headers (`0` is root, `[a]` is `1`, `[a.b]` is `2`). Unset preserves source shape.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "usize", range(min = 0), extend("examples" = [0, 1, 2]))
    )]
    table_depth: Option<usize>,
    /// Whether eligible inline tables expand into `[table]` headers.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    inline_tables: Option<bool>,
    /// Whether empty `{}` inline tables expand into empty `[name]` headers.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    empty_inline_tables: Option<bool>,
    /// Whether nested inline tables recurse while still eligible to expand.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = true)))]
    nested_inline_tables: Option<bool>,
    /// Whether `expand.tables` paths expand inline tables while `inline_tables` is false.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    explicit_inline_tables: Option<bool>,
}

/// Table expansion options allowed in `[override."<path-or-glob>"]`.
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct RawOverrideExpandConfig {
    /// Target table depth at or below which dotted keys expand into `[table]` headers (`0` is root, `[a]` is `1`, `[a.b]` is `2`). Unset preserves source shape.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "usize", range(min = 0), extend("examples" = [0, 1, 2]))
    )]
    table_depth: Option<usize>,
    /// Whether eligible inline tables expand into `[table]` headers.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    inline_tables: Option<bool>,
    /// Whether empty `{}` inline tables expand into empty `[name]` headers.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    empty_inline_tables: Option<bool>,
    /// Whether nested inline tables recurse while still eligible to expand.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = true)))]
    nested_inline_tables: Option<bool>,
    /// Whether `expand.tables` paths expand inline tables while `inline_tables` is false.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    explicit_inline_tables: Option<bool>,
    /// Table key paths always emitted with explicit `[table]` headers.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(
            schema_with = "non_empty_string_array_schema",
            extend("default" = [], "examples" = [["a.b", "a.\"c.d\""]])
        )
    )]
    tables: Option<Vec<String>>,
}

/// Table collapse options allowed in `[default]` and bare top-level shorthand.
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct RawDefaultCollapseConfig {
    /// Target table depth above which tables collapse into dotted keys (`0` is root, `[a]` is `1`, `[a.b]` is `2`). Unset preserves source shape.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "usize", range(min = 0), extend("examples" = [0, 1, 2]))
    )]
    table_depth: Option<usize>,
    /// Whether `[[array_of_tables]]` deeper than `collapse.table_depth` collapse into inline-table arrays.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    arrays_of_tables: Option<bool>,
    /// Whether empty leaf tables deeper than `collapse.table_depth` collapse into `name = {}`.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = true)))]
    empty_tables: Option<bool>,
    /// Whether to skip collapsing a table if any collapsed `key = value` entry would exceed `max_line_length`.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    skip_on_max_line_length: Option<bool>,
    /// Whether tables containing only comments (no active keys) may collapse.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    commented_only_tables: Option<bool>,
}

/// Table collapse options allowed in `[override."<path-or-glob>"]`.
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct RawOverrideCollapseConfig {
    /// Target table depth above which tables collapse into dotted keys (`0` is root, `[a]` is `1`, `[a.b]` is `2`). Unset preserves source shape.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "usize", range(min = 0), extend("examples" = [0, 1, 2]))
    )]
    table_depth: Option<usize>,
    /// Whether `[[array_of_tables]]` deeper than `collapse.table_depth` collapse into inline-table arrays.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    arrays_of_tables: Option<bool>,
    /// Whether empty leaf tables deeper than `collapse.table_depth` collapse into `name = {}`.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = true)))]
    empty_tables: Option<bool>,
    /// Whether to skip collapsing a table if any collapsed `key = value` entry would exceed `max_line_length`.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    skip_on_max_line_length: Option<bool>,
    /// Whether tables containing only comments (no active keys) may collapse.
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "bool", extend("default" = false)))]
    commented_only_tables: Option<bool>,
    /// Table key paths always collapsed into dotted keys.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(
            schema_with = "non_empty_string_array_schema",
            extend("default" = [], "examples" = [["x.y"]])
        )
    )]
    tables: Option<Vec<String>>,
}

/// Key unquoting and quote-style normalization options (`[quote]`).
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct RawQuoteConfig {
    /// Whether to strip quotes from bare-safe ASCII keys matching `[A-Za-z0-9_-]+`.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "KeyQuote", extend("default" = "preserve"))
    )]
    keys: Option<KeyQuote>,
    /// Quote style preference for string values and non-bare keys.
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "QuoteStyle", extend("default" = "preserve"))
    )]
    style: Option<QuoteStyle>,
}

/// Targeted sorting options (`[sort]`).
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct RawSortConfig {
    /// Ordered list of `[[sort.array_of_tables]]` rules; the first matching rule wins.
    #[serde(default, deserialize_with = "deserialize_aot_rules")]
    #[cfg_attr(
        test,
        schemars(with = "Vec<RawArrayOfTablesRule>", extend("default" = []))
    )]
    array_of_tables: Option<Vec<RawArrayOfTablesRule>>,
}

/// A single targeted array-of-tables sort rule (`[[sort.array_of_tables]]`).
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct RawArrayOfTablesRule {
    /// JSONPath subset selector (`$`, `.name`, `['name']`, `[*]`, `.*`).
    #[cfg_attr(
        test,
        schemars(
            regex(pattern = r"^\$(\.([A-Za-z0-9_-]+|\*)|\[\*\]|\['([^'\\]|\\['\\])*'\])*$"),
            extend("examples" = ["$.dependencies", "$.services.*.routes[*].headers", "$['items']"])
        )
    )]
    path: String,
    /// Sort key selector (`"first_key"` default, or an explicit non-empty key name).
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(
            schema_with = "array_sort_by_schema",
            extend("default" = "first_key", "examples" = ["first_key", "name"])
        )
    )]
    by: Option<String>,
    /// Sort direction (`ascending` default, or `descending`).
    #[serde(default)]
    #[cfg_attr(
        test,
        schemars(with = "SortOrder", extend("default" = "ascending"))
    )]
    order: Option<SortOrder>,
    /// Optional per-rule comparison method override (inherits global `sort_method` when unset).
    #[serde(default)]
    #[cfg_attr(test, schemars(with = "SortMethod"))]
    method: Option<SortMethod>,
}

#[cfg(test)]
fn indent_size_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({
        "oneOf": [
            { "type": "integer", "minimum": 1 },
            { "const": "tab" }
        ]
    })
}

#[cfg(test)]
fn max_line_length_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({
        "oneOf": [
            { "type": "integer", "minimum": 1 },
            { "const": "off" }
        ]
    })
}

#[cfg(test)]
fn non_empty_string_array_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({
        "type": "array",
        "items": {
            "type": "string",
            "minLength": 1
        }
    })
}

#[cfg(test)]
fn array_sort_by_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({
        "oneOf": [
            { "const": "first_key" },
            { "type": "string", "minLength": 1, "not": { "const": "first_key" } }
        ]
    })
}

#[cfg(test)]
fn overrides_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    let entry = generator.subschema_for::<RawOverrideConfig>();
    schemars::json_schema!({
        "type": "object",
        "propertyNames": {
            "type": "string",
            "minLength": 1
        },
        "additionalProperties": entry
    })
}

fn deserialize_default<'de, D>(deserializer: D) -> Result<Option<RawDefaultConfig>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_prefixed(deserializer, "default")
}

fn deserialize_quote<'de, D>(deserializer: D) -> Result<Option<RawQuoteConfig>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_prefixed(deserializer, "quote")
}

fn deserialize_sort<'de, D>(deserializer: D) -> Result<Option<RawSortConfig>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_prefixed(deserializer, "sort")
}

fn deserialize_expand<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    deserialize_prefixed(deserializer, "expand")
}

fn deserialize_collapse<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    deserialize_prefixed(deserializer, "collapse")
}

fn deserialize_aot_rules<'de, D>(
    deserializer: D,
) -> Result<Option<Vec<RawArrayOfTablesRule>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    deserialize_prefixed(deserializer, "sort.array_of_tables")
}

fn deserialize_prefixed<'de, D, T>(deserializer: D, prefix: &str) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
        .map_err(|err| serde::de::Error::custom(prefix_error_keys(&err.to_string(), prefix)))
}

fn prefix_override_error(msg: &str, prefix: &str) -> String {
    let trimmed = match msg.split_once("\n\nin `") {
        Some((before, _)) if before.contains("\nin `") || before.contains("field `") => before,
        _ => msg,
    };
    prefix_error_keys(trimmed, prefix)
}

fn prefix_error_keys(msg: &str, prefix: &str) -> String {
    let prefix_dot = format!("{prefix}.");
    for label in ["unknown field `", "missing field `"] {
        if let Some(rest) = msg.strip_prefix(label) {
            if rest.starts_with(&prefix_dot) {
                return msg.to_owned();
            }
            return format!("{label}{prefix}.{rest}");
        }
    }
    if let Some((head, tail)) = msg.rsplit_once("\nin `") {
        if tail.starts_with(&prefix_dot) {
            return msg.to_owned();
        }
        return format!("{head}\nin `{prefix}.{tail}");
    }
    if msg.starts_with(&prefix_dot) || msg.starts_with(&format!("{prefix}: ")) {
        return msg.to_owned();
    }
    format!("{prefix}: {msg}")
}

impl RawConfigFile {
    fn has_bare_fields(&self) -> bool {
        self.toml_version.is_some()
            || self.indent_style.is_some()
            || self.indent_size.is_some()
            || self.tab_width.is_some()
            || self.max_line_length.is_some()
            || self.respect_editorconfig.is_some()
            || self.end_of_line.is_some()
            || self.insert_final_newline.is_some()
            || self.trim_trailing_whitespace.is_some()
            || self.array_trailing_comma.is_some()
            || self.table_blank_lines.is_some()
            || self.allowed_blank_lines.is_some()
            || self.align_entries.is_some()
            || self.align_comments.is_some()
            || self.sort_keys.is_some()
            || self.sort_tables.is_some()
            || self.sort_arrays.is_some()
            || self.sort_inline_tables.is_some()
            || self.sort_method.is_some()
            || self.quote.is_some()
            || self.sort.is_some()
            || self.expand.is_some()
            || self.collapse.is_some()
            || self.ignore_files.is_some()
    }

    fn into_parsed(self, source: Option<&Path>) -> Result<ParsedConfigFile, ConfigError> {
        let has_bare = self.has_bare_fields();
        if self.default.is_some() && has_bare {
            return Err(config_error(
                source,
                "cannot mix [default] with bare top-level configuration keys or tables",
            ));
        }

        let (default, default_ignore_files) = if let Some(def) = self.default {
            let ignore_files = validate_ignore_files(
                source,
                "default.ignore_files",
                def.ignore_files.as_deref().unwrap_or(&[]).to_vec(),
            )?;
            (def.into_partial(source, "default.")?, ignore_files)
        } else if has_bare {
            let ignore_files = validate_ignore_files(
                source,
                "ignore_files",
                self.ignore_files.as_deref().unwrap_or(&[]).to_vec(),
            )?;
            let bare = RawDefaultConfig {
                toml_version: self.toml_version,
                indent_style: self.indent_style,
                indent_size: self.indent_size,
                tab_width: self.tab_width,
                max_line_length: self.max_line_length,
                respect_editorconfig: self.respect_editorconfig,
                end_of_line: self.end_of_line,
                insert_final_newline: self.insert_final_newline,
                trim_trailing_whitespace: self.trim_trailing_whitespace,
                array_trailing_comma: self.array_trailing_comma,
                table_blank_lines: self.table_blank_lines,
                allowed_blank_lines: self.allowed_blank_lines,
                align_entries: self.align_entries,
                align_comments: self.align_comments,
                sort_keys: self.sort_keys,
                sort_tables: self.sort_tables,
                sort_arrays: self.sort_arrays,
                sort_inline_tables: self.sort_inline_tables,
                sort_method: self.sort_method,
                quote: self.quote,
                sort: self.sort,
                expand: self.expand,
                collapse: self.collapse,
                ignore_files: self.ignore_files,
            };
            (bare.into_partial(source, "")?, ignore_files)
        } else {
            (PartialConfig::default(), Vec::new())
        };

        let mut overrides = Vec::new();
        if let Some(ordered) = self.overrides {
            overrides.reserve(ordered.0.len());
            for (pattern, raw_ov) in ordered.0 {
                let prefix = format!("override.\"{pattern}\".");
                let ignore_files = validate_ignore_files(
                    source,
                    &format!("{prefix}ignore_files"),
                    raw_ov.ignore_files.as_deref().unwrap_or(&[]).to_vec(),
                )?;
                let settings = raw_ov.into_partial(source, &prefix)?;
                overrides.push(FileOverride {
                    pattern,
                    settings,
                    ignore_files,
                });
            }
        }

        let base_dir = source.and_then(config_base_dir);
        Ok(ParsedConfigFile {
            base_dir,
            default,
            default_ignore_files,
            overrides,
        })
    }
}

impl RawDefaultConfig {
    fn into_partial(
        self,
        source: Option<&Path>,
        prefix: &str,
    ) -> Result<PartialConfig, ConfigError> {
        let tab_width = self
            .tab_width
            .map(|v| require_positive(source, &format!("{prefix}tab_width"), v))
            .transpose()?;
        let (
            expand_table_depth,
            expand_inline_tables,
            expand_empty_inline_tables,
            expand_nested_inline_tables,
            expand_explicit_inline_tables,
        ) = match self.expand {
            Some(e) => (
                e.table_depth,
                e.inline_tables,
                e.empty_inline_tables,
                e.nested_inline_tables,
                e.explicit_inline_tables,
            ),
            None => (None, None, None, None, None),
        };
        let (
            collapse_table_depth,
            collapse_arrays_of_tables,
            collapse_empty_tables,
            collapse_skip_on_max_line_length,
            collapse_commented_only_tables,
        ) = match self.collapse {
            Some(c) => (
                c.table_depth,
                c.arrays_of_tables,
                c.empty_tables,
                c.skip_on_max_line_length,
                c.commented_only_tables,
            ),
            None => (None, None, None, None, None),
        };
        validate_depth_pair(expand_table_depth, collapse_table_depth, prefix)
            .map_err(|msg| config_error(source, &msg))?;

        let (quote_keys, quote_style) = match self.quote {
            Some(q) => (q.keys, q.style),
            None => (None, None),
        };
        let sort_array_of_tables = match self.sort.and_then(|s| s.array_of_tables) {
            Some(raw_rules) => {
                let mut rules = Vec::with_capacity(raw_rules.len());
                for raw_rule in raw_rules {
                    rules.push(raw_rule.into_rule(source, prefix)?);
                }
                Some(rules)
            }
            None => None,
        };

        Ok(PartialConfig {
            toml_version: self.toml_version,
            indent_style: self.indent_style,
            indent_size: self.indent_size,
            tab_width,
            max_line_length: self.max_line_length,
            respect_editorconfig: self.respect_editorconfig,
            end_of_line: self.end_of_line,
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
            sort_method: self.sort_method,
            trim_trailing_whitespace: self.trim_trailing_whitespace,
            quote_keys,
            quote_style,
            sort_array_of_tables,
            expand_table_depth,
            expand_tables: None,
            expand_inline_tables,
            expand_empty_inline_tables,
            expand_nested_inline_tables,
            expand_explicit_inline_tables,
            collapse_table_depth,
            collapse_tables: None,
            collapse_arrays_of_tables,
            collapse_empty_tables,
            collapse_skip_on_max_line_length,
            collapse_commented_only_tables,
        })
    }
}

impl RawOverrideConfig {
    fn into_partial(
        self,
        source: Option<&Path>,
        prefix: &str,
    ) -> Result<PartialConfig, ConfigError> {
        let tab_width = self
            .tab_width
            .map(|v| require_positive(source, &format!("{prefix}tab_width"), v))
            .transpose()?;
        let (
            expand_table_depth,
            expand_tables,
            expand_inline_tables,
            expand_empty_inline_tables,
            expand_nested_inline_tables,
            expand_explicit_inline_tables,
        ) = match self.expand {
            Some(e) => {
                let tables = e
                    .tables
                    .map(|paths| {
                        validate_key_paths(source, &format!("{prefix}expand.tables"), paths)
                    })
                    .transpose()?;
                (
                    e.table_depth,
                    tables,
                    e.inline_tables,
                    e.empty_inline_tables,
                    e.nested_inline_tables,
                    e.explicit_inline_tables,
                )
            }
            None => (None, None, None, None, None, None),
        };
        let (
            collapse_table_depth,
            collapse_tables,
            collapse_arrays_of_tables,
            collapse_empty_tables,
            collapse_skip_on_max_line_length,
            collapse_commented_only_tables,
        ) = match self.collapse {
            Some(c) => {
                let tables = c
                    .tables
                    .map(|paths| {
                        validate_key_paths(source, &format!("{prefix}collapse.tables"), paths)
                    })
                    .transpose()?;
                (
                    c.table_depth,
                    tables,
                    c.arrays_of_tables,
                    c.empty_tables,
                    c.skip_on_max_line_length,
                    c.commented_only_tables,
                )
            }
            None => (None, None, None, None, None, None),
        };
        validate_depth_pair(expand_table_depth, collapse_table_depth, prefix)
            .map_err(|msg| config_error(source, &msg))?;

        let (quote_keys, quote_style) = match self.quote {
            Some(q) => (q.keys, q.style),
            None => (None, None),
        };
        let sort_array_of_tables = match self.sort.and_then(|s| s.array_of_tables) {
            Some(raw_rules) => {
                let mut rules = Vec::with_capacity(raw_rules.len());
                for raw_rule in raw_rules {
                    rules.push(raw_rule.into_rule(source, prefix)?);
                }
                Some(rules)
            }
            None => None,
        };

        Ok(PartialConfig {
            toml_version: self.toml_version,
            indent_style: self.indent_style,
            indent_size: self.indent_size,
            tab_width,
            max_line_length: self.max_line_length,
            respect_editorconfig: self.respect_editorconfig,
            end_of_line: self.end_of_line,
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
            sort_method: self.sort_method,
            trim_trailing_whitespace: self.trim_trailing_whitespace,
            quote_keys,
            quote_style,
            sort_array_of_tables,
            expand_table_depth,
            expand_tables,
            expand_inline_tables,
            expand_empty_inline_tables,
            expand_nested_inline_tables,
            expand_explicit_inline_tables,
            collapse_table_depth,
            collapse_tables,
            collapse_arrays_of_tables,
            collapse_empty_tables,
            collapse_skip_on_max_line_length,
            collapse_commented_only_tables,
        })
    }
}

impl RawArrayOfTablesRule {
    fn into_rule(
        self,
        source: Option<&Path>,
        prefix: &str,
    ) -> Result<ArrayOfTablesRule, ConfigError> {
        crate::array_table_sort::parse_json_path(&self.path).map_err(|msg| {
            config_error(
                source,
                &format!("invalid '{prefix}sort.array_of_tables.path': {msg}"),
            )
        })?;

        let by = match self.by {
            None => ArraySortBy::FirstKey,
            Some(s) if s.is_empty() => {
                return Err(config_error(
                    source,
                    &format!(
                        "invalid value for '{prefix}sort.array_of_tables.by': key name must not be empty"
                    ),
                ));
            }
            Some(s) if s == "first_key" => ArraySortBy::FirstKey,
            Some(s) => ArraySortBy::Key(s),
        };

        Ok(ArrayOfTablesRule {
            path: self.path,
            by,
            order: self.order.unwrap_or(SortOrder::Ascending),
            method: self.method,
        })
    }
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

fn require_positive(source: Option<&Path>, key: &str, val: usize) -> Result<usize, ConfigError> {
    if val == 0 {
        return Err(config_error(
            source,
            &format!("invalid value for '{key}': expected a positive integer, got 0"),
        ));
    }
    Ok(val)
}

fn validate_ignore_files(
    source: Option<&Path>,
    key: &str,
    patterns: Vec<String>,
) -> Result<Vec<String>, ConfigError> {
    for raw in &patterns {
        let body = raw.strip_prefix('!').unwrap_or(raw);
        if body.is_empty() {
            return Err(config_error(
                source,
                &format!("invalid value for '{key}': glob pattern must not be empty"),
            ));
        }
    }
    Ok(patterns)
}

fn validate_key_paths(
    source: Option<&Path>,
    key: &str,
    paths: Vec<String>,
) -> Result<Vec<String>, ConfigError> {
    for raw in &paths {
        parse_key_path(raw)
            .map_err(|msg| config_error(source, &format!("invalid value for '{key}': {msg}")))?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use schemars::generate::SchemaSettings;
    use serde_json::{Value, json};

    const SCHEMA_ID: &str = "https://mrdgh2821.github.io/toml-fmt/schema.json";
    const SCHEMA_REL_PATH: &str = "docs/public/schema.json";
    const DRAFT07_META_SCHEMA: &str = "http://json-schema.org/draft-07/schema#";

    fn generate_schema_value() -> Value {
        let mut settings = SchemaSettings::draft07();
        settings.inline_subschemas = true;
        let mut schema = settings
            .into_generator()
            .into_root_schema_for::<RawConfigFile>();
        schema.insert("$id".to_owned(), Value::String(SCHEMA_ID.to_owned()));
        let mut value = schema.to_value();
        clean_draft07_schema(&mut value);
        value
    }

    fn clean_draft07_schema(val: &mut Value) {
        match val {
            Value::Object(map) => {
                if map.get("type").and_then(Value::as_str) == Some("integer")
                    && map.get("format").and_then(Value::as_str) == Some("uint")
                {
                    map.remove("format");
                }
                if map.get("default").is_some_and(Value::is_null) {
                    map.remove("default");
                }
                for child in map.values_mut() {
                    clean_draft07_schema(child);
                }
            }
            Value::Array(items) => {
                for child in items {
                    clean_draft07_schema(child);
                }
            }
            _ => {}
        }
    }

    fn contains_json_null(val: &Value) -> bool {
        match val {
            Value::Null => true,
            Value::Object(map) => map.values().any(contains_json_null),
            Value::Array(items) => items.iter().any(contains_json_null),
            _ => false,
        }
    }

    fn schema_file_path() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(SCHEMA_REL_PATH)
    }

    #[test]
    fn schema_matches_committed_file() {
        let generated_value = generate_schema_value();
        let path = schema_file_path();

        if std::env::var_os("UPDATE_SCHEMA").is_some_and(|v| v == "1") {
            let mut rendered =
                serde_json::to_string_pretty(&generated_value).expect("serialize schema");
            rendered.push('\n');
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("create docs/public directory");
            }
            fs::write(&path, rendered).expect("write docs/public/schema.json");
            return;
        }

        let committed = fs::read_to_string(&path).unwrap_or_else(|err| {
            panic!(
                "failed to read {}: {err}; run `UPDATE_SCHEMA=1 cargo test` to generate it",
                path.display()
            )
        });
        let committed_value: Value = serde_json::from_str(&committed).unwrap_or_else(|err| {
            panic!(
                "failed to parse {}: {err}; run `UPDATE_SCHEMA=1 cargo test` to regenerate it",
                path.display()
            )
        });
        assert_eq!(
            committed_value, generated_value,
            "{SCHEMA_REL_PATH} is out of date; run `UPDATE_SCHEMA=1 cargo test` to regenerate it"
        );
    }

    #[test]
    fn schema_satisfies_draft07_and_contract_invariants() {
        let schema = generate_schema_value();
        assert_eq!(schema["$schema"], json!(DRAFT07_META_SCHEMA));
        assert_eq!(schema["$id"], json!(SCHEMA_ID));
        assert_eq!(schema["title"], json!("toml-fmt configuration"));
        assert_eq!(schema["type"], json!("object"));
        assert_eq!(schema["additionalProperties"], json!(false));
        assert!(schema.get("required").is_none());

        let one_of_consts = |v: &Value| -> Vec<String> {
            v["oneOf"]
                .as_array()
                .expect("expected oneOf enum")
                .iter()
                .map(|entry| {
                    entry["const"]
                        .as_str()
                        .expect("expected string const")
                        .to_owned()
                })
                .collect()
        };

        assert!(
            !contains_json_null(&schema),
            "schema must not contain JSON null"
        );
        let serialized = serde_json::to_string(&schema).unwrap();
        for forbidden in [
            "markdownDescription",
            "deprecationMessage",
            "defaultSnippets",
            "x-taplo",
            "x-tombi-",
            "\"null\"",
            "$defs",
            "$ref",
        ] {
            assert!(
                !serialized.contains(forbidden),
                "schema must not contain {forbidden}"
            );
        }

        let props = schema["properties"]
            .as_object()
            .expect("root properties object");
        let expected_top_level = [
            "default",
            "override",
            "toml_version",
            "indent_style",
            "indent_size",
            "tab_width",
            "max_line_length",
            "respect_editorconfig",
            "end_of_line",
            "insert_final_newline",
            "trim_trailing_whitespace",
            "array_trailing_comma",
            "table_blank_lines",
            "allowed_blank_lines",
            "align_entries",
            "align_comments",
            "sort_keys",
            "sort_tables",
            "sort_arrays",
            "sort_inline_tables",
            "sort_method",
            "quote",
            "sort",
            "expand",
            "collapse",
            "ignore_files",
        ];
        assert_eq!(props.len(), expected_top_level.len());
        for key in expected_top_level {
            assert!(props.contains_key(key), "missing top-level key {key}");
            assert!(
                props[key]["description"]
                    .as_str()
                    .is_some_and(|s| !s.is_empty()),
                "missing description on {key}"
            );
        }
        assert!(!props.contains_key("indent_width"));
        assert!(!props.contains_key("line_width"));
        assert!(!props.contains_key("cli_overrides"));
        assert!(!props.contains_key("table_depth"));
        assert!(!props.contains_key("expand_tables"));
        assert!(!props.contains_key("collapse_tables"));
        assert!(!props.contains_key("collapse_arrays_of_tables"));
        assert!(!props.contains_key("collapse_empty_tables"));
        assert!(!props.contains_key("skip_collapse_on_line_width"));
        assert!(!props.contains_key("collapse_commented_only_tables"));
        assert_eq!(props["ignore_files"]["default"], json!([]));
        assert_eq!(props["ignore_files"]["items"]["minLength"], json!(1));

        // Verify defaults match Config::default()
        let defaults = Config::default();
        assert_eq!(props["toml_version"]["default"], json!("v1.1.0"));
        assert_eq!(defaults.toml_version, TomlVersion::V1_1_0);
        assert_eq!(props["indent_style"]["default"], json!("space"));
        assert_eq!(defaults.indent_style, IndentStyle::Space);
        assert_eq!(props["indent_size"]["default"], json!(2));
        assert_eq!(defaults.indent_size, IndentSize::Spaces(2));
        assert_eq!(
            props["indent_size"]["oneOf"],
            json!([
                { "type": "integer", "minimum": 1 },
                { "const": "tab" }
            ])
        );
        assert_eq!(props["tab_width"]["default"], json!(defaults.tab_width));
        assert_eq!(props["tab_width"]["minimum"], json!(1));
        assert_eq!(props["max_line_length"]["default"], json!(80));
        assert_eq!(defaults.max_line_length, MaxLineLength::Columns(80));
        assert_eq!(
            props["max_line_length"]["oneOf"],
            json!([
                { "type": "integer", "minimum": 1 },
                { "const": "off" }
            ])
        );
        assert_eq!(
            props["respect_editorconfig"]["default"],
            json!(defaults.respect_editorconfig)
        );
        assert_eq!(props["end_of_line"]["default"], json!("auto"));
        assert_eq!(defaults.end_of_line, EndOfLine::Auto);
        assert_eq!(
            props["insert_final_newline"]["default"],
            json!(defaults.insert_final_newline)
        );
        assert_eq!(
            props["trim_trailing_whitespace"]["default"],
            json!(defaults.trim_trailing_whitespace)
        );
        assert_eq!(
            props["array_trailing_comma"]["default"],
            json!(defaults.array_trailing_comma)
        );
        assert_eq!(
            props["table_blank_lines"]["default"],
            json!(defaults.table_blank_lines)
        );
        assert_eq!(props["table_blank_lines"]["minimum"], json!(0));
        assert_eq!(
            props["allowed_blank_lines"]["default"],
            json!(defaults.allowed_blank_lines)
        );
        assert_eq!(props["allowed_blank_lines"]["minimum"], json!(0));
        assert_eq!(
            props["align_entries"]["default"],
            json!(defaults.align_entries)
        );
        assert_eq!(
            props["align_comments"]["default"],
            json!(defaults.align_comments)
        );
        assert_eq!(props["sort_keys"]["default"], json!(defaults.sort_keys));
        assert_eq!(props["sort_tables"]["default"], json!(defaults.sort_tables));
        assert_eq!(props["sort_arrays"]["default"], json!(defaults.sort_arrays));
        assert_eq!(
            props["sort_inline_tables"]["default"],
            json!(defaults.sort_inline_tables)
        );
        assert_eq!(props["sort_method"]["default"], json!("lexicographic"));
        assert_eq!(defaults.sort_method, SortMethod::Lexicographic);

        // [expand] and [collapse] at bare root / [default] disallow `tables`
        let expand = &props["expand"];
        assert_eq!(expand["additionalProperties"], json!(false));
        assert!(expand["properties"]["table_depth"].get("default").is_none());
        assert_eq!(expand["properties"]["table_depth"]["minimum"], json!(0));
        assert!(expand["properties"].get("tables").is_none());
        assert_eq!(defaults.expand.table_depth, None);
        assert!(defaults.expand.tables.is_empty());
        assert_eq!(
            expand["properties"]["inline_tables"]["default"],
            json!(defaults.expand.inline_tables)
        );
        assert_eq!(
            expand["properties"]["empty_inline_tables"]["default"],
            json!(defaults.expand.empty_inline_tables)
        );
        assert_eq!(
            expand["properties"]["nested_inline_tables"]["default"],
            json!(defaults.expand.nested_inline_tables)
        );
        assert_eq!(
            expand["properties"]["explicit_inline_tables"]["default"],
            json!(defaults.expand.explicit_inline_tables)
        );

        let collapse = &props["collapse"];
        assert_eq!(collapse["additionalProperties"], json!(false));
        assert!(
            collapse["properties"]["table_depth"]
                .get("default")
                .is_none()
        );
        assert_eq!(collapse["properties"]["table_depth"]["minimum"], json!(0));
        assert!(collapse["properties"].get("tables").is_none());
        assert_eq!(
            collapse["properties"]["arrays_of_tables"]["default"],
            json!(defaults.collapse.arrays_of_tables)
        );
        assert_eq!(
            collapse["properties"]["empty_tables"]["default"],
            json!(defaults.collapse.empty_tables)
        );
        assert_eq!(
            collapse["properties"]["skip_on_max_line_length"]["default"],
            json!(defaults.collapse.skip_on_max_line_length)
        );
        assert_eq!(
            collapse["properties"]["commented_only_tables"]["default"],
            json!(defaults.collapse.commented_only_tables)
        );

        // [default] mirrors bare root options and disallows expand.tables / collapse.tables
        let default_tbl = &props["default"];
        assert_eq!(default_tbl["additionalProperties"], json!(false));
        assert!(
            default_tbl["properties"]["expand"]["properties"]
                .get("tables")
                .is_none()
        );
        assert!(
            default_tbl["properties"]["collapse"]["properties"]
                .get("tables")
                .is_none()
        );
        assert_eq!(
            default_tbl["properties"]["ignore_files"]["default"],
            json!([])
        );

        // [override."<path-or-glob>"] uses propertyNames minLength: 1 and additionalProperties
        let ov = &props["override"];
        assert_eq!(ov["type"], json!("object"));
        assert_eq!(ov["propertyNames"]["minLength"], json!(1));
        let ov_entry = &ov["additionalProperties"];
        assert_eq!(ov_entry["additionalProperties"], json!(false));
        assert!(ov_entry["properties"].get("files").is_none());
        assert_eq!(
            ov_entry["properties"]["expand"]["properties"]["tables"]["items"]["minLength"],
            json!(1)
        );
        assert_eq!(
            ov_entry["properties"]["collapse"]["properties"]["tables"]["items"]["minLength"],
            json!(1)
        );
        assert_eq!(
            ov_entry["properties"]["ignore_files"]["items"]["minLength"],
            json!(1)
        );

        // Verify enum values match serde representation
        assert_eq!(
            one_of_consts(&props["toml_version"]),
            vec!["v1.0.0", "v1.1.0"]
        );
        assert_eq!(one_of_consts(&props["indent_style"]), vec!["space", "tab"]);
        assert_eq!(
            one_of_consts(&props["end_of_line"]),
            vec!["auto", "lf", "crlf"]
        );
        assert_eq!(
            one_of_consts(&props["sort_method"]),
            vec!["lexicographic", "version_sort"]
        );

        // [quote]
        let quote = &props["quote"];
        assert_eq!(quote["additionalProperties"], json!(false));
        assert!(quote.get("required").is_none());
        assert_eq!(
            one_of_consts(&quote["properties"]["keys"]),
            vec!["preserve", "remove"]
        );
        assert_eq!(quote["properties"]["keys"]["default"], json!("preserve"));
        assert_eq!(
            one_of_consts(&quote["properties"]["style"]),
            vec!["preserve", "double", "single"]
        );
        assert_eq!(quote["properties"]["style"]["default"], json!("preserve"));

        // [sort] and [[sort.array_of_tables]] (no `files` field!)
        let sort = &props["sort"];
        assert_eq!(sort["additionalProperties"], json!(false));
        assert!(sort.get("required").is_none());
        let aot_array = &sort["properties"]["array_of_tables"];
        assert_eq!(aot_array["default"], json!([]));
        let rule = &aot_array["items"];
        assert_eq!(rule["additionalProperties"], json!(false));
        assert_eq!(rule["required"], json!(["path"]));
        let rule_props = rule["properties"].as_object().expect("rule properties");
        assert_eq!(rule_props.len(), 4);
        assert!(!rule_props.contains_key("files"));
        assert!(
            rule_props["path"]["pattern"]
                .as_str()
                .is_some_and(|p| p.starts_with("^\\$"))
        );
        assert_eq!(
            rule_props["by"]["oneOf"],
            json!([
                { "const": "first_key" },
                { "type": "string", "minLength": 1, "not": { "const": "first_key" } }
            ])
        );
        assert_eq!(rule_props["by"]["default"], json!("first_key"));
        assert_eq!(
            one_of_consts(&rule_props["order"]),
            vec!["ascending", "descending"]
        );
        assert_eq!(rule_props["order"]["default"], json!("ascending"));
        assert_eq!(
            one_of_consts(&rule_props["method"]),
            vec!["lexicographic", "version_sort"]
        );
        assert!(rule_props["method"].get("default").is_none());
    }

    #[test]
    fn accepts_editorconfig_parity_keys_and_rejects_obsolete_or_invalid_values() {
        let parsed = parse_config_str(
            "\
indent_size = \"tab\"
tab_width = 4
max_line_length = \"off\"
trim_trailing_whitespace = true
respect_editorconfig = false
",
            None,
        )
        .unwrap();
        assert_eq!(parsed.indent_size, Some(IndentSize::Tab));
        assert_eq!(parsed.tab_width, Some(4));
        assert_eq!(parsed.max_line_length, Some(MaxLineLength::Off));
        assert_eq!(parsed.trim_trailing_whitespace, Some(true));
        assert_eq!(parsed.respect_editorconfig, Some(false));

        let parsed_num =
            parse_config_str("indent_size = 4\nmax_line_length = 120\n", None).unwrap();
        assert_eq!(parsed_num.indent_size, Some(IndentSize::Spaces(4)));
        assert_eq!(
            parsed_num.max_line_length,
            Some(MaxLineLength::Columns(120))
        );

        let neg_cases = [
            ("indent_width = 2\n", "indent_width"),
            ("line_width = 80\n", "line_width"),
            ("table_depth = 1\n", "table_depth"),
            ("expand_tables = [\"a\"]\n", "expand_tables"),
            ("collapse_tables = [\"a\"]\n", "collapse_tables"),
            (
                "collapse_arrays_of_tables = true\n",
                "collapse_arrays_of_tables",
            ),
            ("collapse_empty_tables = false\n", "collapse_empty_tables"),
            (
                "skip_collapse_on_line_width = true\n",
                "skip_collapse_on_line_width",
            ),
            (
                "collapse_commented_only_tables = true\n",
                "collapse_commented_only_tables",
            ),
            ("indent_size = 0\n", "indent_size"),
            ("indent_size = -1\n", "indent_size"),
            ("indent_size = \"space\"\n", "indent_size"),
            ("tab_width = 0\n", "tab_width"),
            ("tab_width = -1\n", "tab_width"),
            ("max_line_length = 0\n", "max_line_length"),
            ("max_line_length = -1\n", "max_line_length"),
            ("max_line_length = \"none\"\n", "max_line_length"),
            (
                "trim_trailing_whitespace = \"yes\"\n",
                "trim_trailing_whitespace",
            ),
            ("respect_editorconfig = \"yes\"\n", "respect_editorconfig"),
            ("[quote]\nunknown = true\n", "quote.unknown"),
            ("[quote]\nkeys = \"bad\"\n", "quote.keys"),
            ("[quote]\nstyle = \"bad\"\n", "quote.style"),
            ("[sort]\nunknown = true\n", "sort.unknown"),
            (
                "[[sort.array_of_tables]]\nby = \"name\"\n",
                "sort.array_of_tables.path",
            ),
            (
                "[[sort.array_of_tables]]\npath = \"$.items\"\nextra = 1\n",
                "sort.array_of_tables.extra",
            ),
            (
                "[[sort.array_of_tables]]\npath = \"$.items\"\nfiles = [\"*.toml\"]\n",
                "sort.array_of_tables.files",
            ),
            (
                "[[sort.array_of_tables]]\npath = \"$.items\"\norder = \"sideways\"\n",
                "sort.array_of_tables.order",
            ),
            ("[expand]\ntables = [\"a.b\"]\n", "expand.tables"),
            ("[collapse]\ntables = [\"a.b\"]\n", "collapse.tables"),
            (
                "[default.expand]\ntables = [\"a.b\"]\n",
                "default.expand.tables",
            ),
            (
                "[default.collapse]\ntables = [\"a.b\"]\n",
                "default.collapse.tables",
            ),
            ("[default]\nunknown = true\n", "default.unknown"),
            ("[override.\"\"]\nindent_size = 4\n", "override"),
            (
                "[override.\"Cargo.toml\"]\nunknown = true\n",
                "override.\"Cargo.toml\".unknown",
            ),
            (
                "[override.\"Cargo.toml\"]\nfiles = [\"Cargo.toml\"]\n",
                "override.\"Cargo.toml\".files",
            ),
            (
                "[override.\"Cargo.toml\".expand]\nunknown = 1\n",
                "override.\"Cargo.toml\".expand.unknown",
            ),
            (
                "[[override.\"Cargo.toml\".sort.array_of_tables]]\npath = \"$.x\"\nfiles = [\"a.toml\"]\n",
                "override.\"Cargo.toml\".sort.array_of_tables.files",
            ),
            ("indent_size = 2\n[default]\ntab_width = 4\n", "[default]"),
            (
                "[default]\nindent_size = 2\n[quote]\nkeys = \"remove\"\n",
                "[default]",
            ),
            (
                "[default]\nindent_size = 2\n[expand]\ntable_depth = 1\n",
                "[default]",
            ),
            (
                "[expand]\ntable_depth = 2\n[collapse]\ntable_depth = 1\n",
                "expand.table_depth",
            ),
            (
                "[default.expand]\ntable_depth = 3\n[default.collapse]\ntable_depth = 1\n",
                "default.expand.table_depth",
            ),
            (
                "[override.\"a.toml\".expand]\ntable_depth = 2\n[override.\"a.toml\".collapse]\ntable_depth = 1\n",
                "override.\"a.toml\".expand.table_depth",
            ),
        ];
        for (input, expected_key) in neg_cases {
            let err = parse_config_str(input, None).unwrap_err();
            assert!(
                err.to_string().contains(expected_key),
                "expected {expected_key} in error for {input:?}, got: {err}"
            );
        }

        let parsed = parse_config_str(
            "[[sort.array_of_tables]]\npath = \"$.a\"\nby = \"first_key\"\n\n[[sort.array_of_tables]]\npath = \"$.b\"\nby = \"name\"\n",
            None,
        )
        .unwrap();
        let rules = parsed.sort_array_of_tables.unwrap();
        assert_eq!(rules[0].by, ArraySortBy::FirstKey);
        assert_eq!(rules[1].by, ArraySortBy::Key("name".to_owned()));
    }

    #[test]
    fn preserves_override_document_order_not_alphabetical() {
        let doc = parse_config_doc(
            r#"
[override."z.toml"]
indent_size = 6

[override."a.toml"]
indent_size = 4

[override."m.toml"]
indent_size = 3

[override."b.toml"]
indent_size = 5
"#,
            None,
        )
        .unwrap();
        let patterns: Vec<&str> = doc.overrides.iter().map(|o| o.pattern.as_str()).collect();
        assert_eq!(patterns, vec!["z.toml", "a.toml", "m.toml", "b.toml"]);
    }

    #[test]
    fn override_only_and_default_plus_override_both_parse() {
        let only_ov = parse_config_doc(
            r#"
[override."Cargo.toml"]
indent_size = 4
[override."Cargo.toml".expand]
tables = ["dependencies"]
[override."Cargo.toml".collapse]
tables = ["profile.release"]
"#,
            None,
        )
        .unwrap();
        assert_eq!(only_ov.default, PartialConfig::default());
        assert_eq!(only_ov.overrides.len(), 1);
        assert_eq!(
            only_ov.overrides[0].settings.expand_tables,
            Some(vec!["dependencies".to_owned()])
        );
        assert_eq!(
            only_ov.overrides[0].settings.collapse_tables,
            Some(vec!["profile.release".to_owned()])
        );

        let with_default = parse_config_doc(
            r#"
[default]
indent_size = 2
[override."Cargo.toml"]
indent_size = 4
"#,
            None,
        )
        .unwrap();
        assert_eq!(
            with_default.default.indent_size,
            Some(IndentSize::Spaces(2))
        );
        assert_eq!(with_default.overrides.len(), 1);

        let bare_with_ov = parse_config_doc(
            r#"
indent_size = 2
[override."Cargo.toml"]
indent_size = 4
"#,
            None,
        )
        .unwrap();
        assert_eq!(
            bare_with_ov.default.indent_size,
            Some(IndentSize::Spaces(2))
        );
        assert_eq!(bare_with_ov.overrides.len(), 1);
    }
}
