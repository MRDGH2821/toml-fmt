use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::atomic::write_file_atomically;

pub const DEFAULT_TARGET: &str = ".config/toml-fmt.toml";
pub const SHADOW_WARNING: &str =
    "both .config/toml-fmt.toml and toml-fmt.toml exist; .config/toml-fmt.toml takes precedence";

pub const STARTER_CONFIG: &str = r#"# toml-fmt starter configuration
#
# Every setting is commented out with its default value, except the depth and
# override examples, so this file does not override .editorconfig or XDG user
# settings. Uncomment the sections and keys you want. Bare top-level keys are
# accepted as shorthand when `[default]` is omitted, but cannot be mixed with
# `[default]`.

# [default]

# TOML specification version to accept and emit.
# toml_version = "v1.1.0"

# Indentation character: "space" or "tab".
# indent_style = "space"

# Columns per indentation level, or "tab" to use tab_width.
# indent_size = 2

# Width of a tab character in columns (defaults to numeric indent_size, else 2).
# tab_width = 2

# Maximum line length before arrays and inline tables expand, or "off".
# max_line_length = 80

# Discover and apply .editorconfig files.
# respect_editorconfig = true

# Output line ending style: "auto", "lf", or "crlf".
# end_of_line = "auto"

# End non-empty output with a single newline.
# insert_final_newline = true

# Strip trailing spaces and tabs outside multiline strings.
# trim_trailing_whitespace = false

# Include trailing commas on multiline arrays.
# array_trailing_comma = true

# Number of blank lines between table blocks.
# table_blank_lines = 1

# Maximum consecutive blank lines kept elsewhere.
# allowed_blank_lines = 2

# Align `=` across consecutive key-value entries.
# align_entries = false

# Align trailing `#` comments across consecutive lines.
# align_comments = false

# Skip matching files completely. Later `!` patterns un-ignore earlier matches.
# ignore_files = []

# Table expansion options.
# [default.expand]
# Expand dotted keys up to this Table Depth (0 is root, [a] is 1, [a.b] is 2).
# Unset by default (preserves source shape); for example:
# table_depth = 2
# Expand eligible inline tables into [table] headers.
# inline_tables = false
# Expand empty {} inline tables into empty [name] headers.
# empty_inline_tables = false
# Recurse nested inline tables while they remain eligible to expand.
# nested_inline_tables = true
# Expand inline tables matched by expand.tables while inline_tables is false.
# explicit_inline_tables = false

# Table collapse options.
# [default.collapse]
# Collapse tables deeper than this Table Depth (must be >= expand.table_depth).
# Unset by default (preserves source shape); for example:
# table_depth = 2
# Collapse [[array_of_tables]] deeper than collapse.table_depth into inline-table arrays.
# arrays_of_tables = false
# Collapse empty leaf tables deeper than collapse.table_depth into `name = {}`.
# empty_tables = true
# Skip collapsing a table when a collapsed key = value entry would exceed max_line_length.
# skip_on_max_line_length = false
# Allow collapsing tables that contain only comments.
# commented_only_tables = false

# Quote handling.
# [default.quote]
# Key unquoting policy: "preserve" or "remove".
# keys = "preserve"
# Quote style: "preserve", "double", or "single".
# style = "preserve"

# Sorting options.
# [default.sort]
# Sort keys inside tables.
# keys = false
# Sort [table] and [[array_of_tables]] sections by header name.
# tables = false
# Sort elements inside arrays.
# arrays = false
# Sort keys inside inline tables.
# inline_tables = false
# String comparison method: "lexicographic" or "version_sort".
# method = "lexicographic"
# Table-key order: "ascending", "descending", or "schema". Does not enable sorting.
# schema uses built-in Schema Order for pyproject.toml and Cargo.toml.
# table_keys_order = "ascending"
# Array-of-Tables Sort Rule example.
# [[default.sort.array_of_tables]]
# JSONPath selector for the [[...]] array (required).
# path = "$.dependencies"
# Sort key: "first_key" or an explicit non-empty key name.
# by = "first_key"
# Sort direction: "ascending" or "descending".
# order = "ascending"
# Comparison method override: "lexicographic" or "version_sort".
# method = "lexicographic"

# File Override examples (evaluated in top-to-bottom source order).
# Patterns containing `/` resolve relative to the config directory (or parent
# of `.config/`). Patterns without `/` match the file basename.
#
# [override."Cargo.toml"]
# respect_editorconfig = false
# indent_size = 4
#
# [override."Cargo.toml".expand]
# tables = ["dependencies", "dev-dependencies"]
#
# [override."Cargo.toml".collapse]
# tables = ["profile.release"]
#
# [[override."Cargo.toml".sort.array_of_tables]]
# path = "$.bin"
# by = "name"
# order = "ascending"
#
# [override."packages/**/config.toml"]
# max_line_length = 100
# ignore_files = []
"#;

pub fn run(
    force: bool,
    output: Option<&Path>,
    stdout: &mut impl Write,
) -> Result<Option<&'static str>, String> {
    if output.is_some_and(|path| path == Path::new("-")) {
        return match stdout.write_all(STARTER_CONFIG.as_bytes()) {
            Ok(()) => Ok(None),
            Err(err) if err.kind() == io::ErrorKind::BrokenPipe => Ok(None),
            Err(err) => Err(format!("stdout: {err}")),
        };
    }

    let target = output.unwrap_or_else(|| Path::new(DEFAULT_TARGET));
    match fs::symlink_metadata(target) {
        Ok(_) if !force => {
            return Err(format!(
                "{}: already exists (use --force to overwrite)",
                target.display()
            ));
        }
        Ok(_) => {}
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(format!("{}: {err}", target.display())),
    }

    if let Some(parent) = target.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|err| format!("{}: {err}", parent.display()))?;
    }

    write_file_atomically(target, STARTER_CONFIG.as_bytes())
        .map_err(|err| format!("{}: {err}", target.display()))?;

    let warning =
        (output.is_none() && Path::new("toml-fmt.toml").is_file()).then_some(SHADOW_WARNING);
    Ok(warning)
}

#[cfg(test)]
mod tests {
    use super::*;
    use toml_fmt::config::parse_config_str;
    use toml_fmt::{ArraySortBy, Config, PartialConfig, SortOrder};

    fn uncomment_config_lines(source: &str) -> String {
        source
            .lines()
            .filter_map(|line| {
                let rest = line.strip_prefix("# ")?;
                let trimmed = rest.trim_start();
                let is_header = trimmed.starts_with('[') && trimmed.ends_with(']');
                let is_assignment = trimmed.split_once(" = ").is_some_and(|(key, _)| {
                    !key.is_empty() && key.chars().all(|ch| ch.is_ascii_lowercase() || ch == '_')
                });
                (is_header || is_assignment).then(|| rest.to_owned())
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn starter_config_is_fully_commented_out_and_has_no_active_keys() {
        assert!(STARTER_CONFIG.lines().all(|line| {
            let trimmed = line.trim();
            trimmed.is_empty() || trimmed.starts_with('#')
        }));
        assert_eq!(
            parse_config_str(STARTER_CONFIG, None).unwrap(),
            PartialConfig::default()
        );
    }

    #[test]
    fn starter_config_lists_every_accepted_key_and_section() {
        for key in [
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
            "ignore_files",
            "table_depth",
            "inline_tables",
            "empty_inline_tables",
            "nested_inline_tables",
            "explicit_inline_tables",
            "arrays_of_tables",
            "empty_tables",
            "skip_on_max_line_length",
            "commented_only_tables",
            "keys",
            "tables",
            "arrays",
            "inline_tables",
            "style",
            "path",
            "by",
            "order",
            "method",
            "table_keys_order",
        ] {
            let needle = format!("# {key} = ");
            assert!(
                STARTER_CONFIG
                    .lines()
                    .any(|line| line.trim_start().starts_with(&needle)),
                "starter config is missing {key}"
            );
        }
        for header in [
            "# [default]",
            "# [default.expand]",
            "# [default.collapse]",
            "# [default.quote]",
            "# [default.sort]",
            "# [[default.sort.array_of_tables]]",
            "# [override.\"Cargo.toml\"]",
        ] {
            assert!(
                STARTER_CONFIG.lines().any(|line| line.trim() == header),
                "starter config is missing {header}"
            );
        }
    }

    #[test]
    fn uncommented_starter_config_parses_with_documented_defaults() {
        let parsed = parse_config_str(&uncomment_config_lines(STARTER_CONFIG), None).unwrap();
        let defaults = Config::default();

        assert_eq!(parsed.toml_version, Some(defaults.toml_version));
        assert_eq!(parsed.indent_style, Some(defaults.indent_style));
        assert_eq!(parsed.indent_size, Some(defaults.indent_size));
        assert_eq!(parsed.tab_width, Some(defaults.tab_width));
        assert_eq!(parsed.max_line_length, Some(defaults.max_line_length));
        assert_eq!(
            parsed.respect_editorconfig,
            Some(defaults.respect_editorconfig)
        );
        assert_eq!(parsed.end_of_line, Some(defaults.end_of_line));
        assert_eq!(
            parsed.insert_final_newline,
            Some(defaults.insert_final_newline)
        );
        assert_eq!(
            parsed.trim_trailing_whitespace,
            Some(defaults.trim_trailing_whitespace)
        );
        assert_eq!(
            parsed.array_trailing_comma,
            Some(defaults.array_trailing_comma)
        );
        assert_eq!(parsed.table_blank_lines, Some(defaults.table_blank_lines));
        assert_eq!(
            parsed.allowed_blank_lines,
            Some(defaults.allowed_blank_lines)
        );
        assert_eq!(parsed.align_entries, Some(defaults.align_entries));
        assert_eq!(parsed.align_comments, Some(defaults.align_comments));
        assert_eq!(parsed.expand_table_depth, Some(2));
        assert_eq!(parsed.expand_tables, None);
        assert_eq!(
            parsed.expand_inline_tables,
            Some(defaults.expand.inline_tables)
        );
        assert_eq!(
            parsed.expand_empty_inline_tables,
            Some(defaults.expand.empty_inline_tables)
        );
        assert_eq!(
            parsed.expand_nested_inline_tables,
            Some(defaults.expand.nested_inline_tables)
        );
        assert_eq!(
            parsed.expand_explicit_inline_tables,
            Some(defaults.expand.explicit_inline_tables)
        );
        assert_eq!(parsed.collapse_table_depth, Some(2));
        assert_eq!(parsed.collapse_tables, None);
        assert_eq!(
            parsed.collapse_arrays_of_tables,
            Some(defaults.collapse.arrays_of_tables)
        );
        assert_eq!(
            parsed.collapse_empty_tables,
            Some(defaults.collapse.empty_tables)
        );
        assert_eq!(
            parsed.collapse_skip_on_max_line_length,
            Some(defaults.collapse.skip_on_max_line_length)
        );
        assert_eq!(
            parsed.collapse_commented_only_tables,
            Some(defaults.collapse.commented_only_tables)
        );
        assert_eq!(parsed.sort_keys, Some(defaults.sort_keys));
        assert_eq!(parsed.sort_tables, Some(defaults.sort_tables));
        assert_eq!(parsed.sort_arrays, Some(defaults.sort_arrays));
        assert_eq!(parsed.sort_inline_tables, Some(defaults.sort_inline_tables));
        assert_eq!(parsed.sort_method, Some(defaults.sort_method));
        assert_eq!(parsed.quote_keys, Some(defaults.quote.keys));
        assert_eq!(parsed.quote_style, Some(defaults.quote.style));

        let rules = parsed.sort_array_of_tables.unwrap();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].path, "$.dependencies");
        assert_eq!(rules[0].by, ArraySortBy::FirstKey);
        assert_eq!(rules[0].order, SortOrder::Ascending);
        assert_eq!(rules[0].method, Some(defaults.sort_method));
    }
}
