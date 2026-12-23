pub mod config;
pub mod editorconfig;
mod format;
mod quote;

pub use config::{
    Config, ConfigError, EndOfLine, IndentStyle, KeyQuote, PartialConfig, QuoteConfig, QuoteStyle,
    TomlVersion, resolve_config,
};
pub use format::{FileContext, FormatError, format};
