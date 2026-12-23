pub mod config;
pub mod editorconfig;
mod format;
mod quote;
mod reshape;
mod sort;

pub use config::{
    Config, ConfigError, EndOfLine, IndentStyle, KeyQuote, PartialConfig, QuoteConfig, QuoteStyle,
    SortMethod, TomlVersion, resolve_config,
};
pub use format::{FileContext, FormatError, format};
