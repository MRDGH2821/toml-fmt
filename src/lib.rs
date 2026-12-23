pub mod config;
pub mod editorconfig;
mod format;
mod reshape;
mod sort;

pub use config::{
    Config, ConfigError, EndOfLine, IndentStyle, PartialConfig, SortMethod, TomlVersion,
    resolve_config,
};
pub use format::{FileContext, FormatError, format};
