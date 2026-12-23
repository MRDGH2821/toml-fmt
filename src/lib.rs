pub mod config;
pub mod editorconfig;
mod format;
mod reshape;

pub use config::{
    Config, ConfigError, EndOfLine, IndentStyle, PartialConfig, TomlVersion, resolve_config,
};
pub use format::{FileContext, FormatError, format};
