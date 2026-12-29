mod array_table_sort;
pub mod config;
mod directives;
pub mod editorconfig;
mod format;
mod glob;
mod quote;
mod reshape;
mod sort;

pub use config::{
    ArrayOfTablesRule, ArraySortBy, CollapseConfig, Config, ConfigError, EndOfLine, ExpandConfig,
    IndentSize, IndentStyle, KeyQuote, MaxLineLength, PartialConfig, QuoteConfig, QuoteStyle,
    SortConfig, SortMethod, SortOrder, TomlVersion, file_is_ignored, resolve_config,
};
pub use format::{FileContext, FormatError, format};
