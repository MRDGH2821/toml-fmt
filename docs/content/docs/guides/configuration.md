---
description: Set up user config, project config, explicit --config files, and CLI overrides for toml-fmt.
title: Configure toml-fmt
---

This guide shows how to place configuration files, override settings for a
single run, and handle stdin input.

## Create a project config

Place project settings in `.config/toml-fmt.toml` (preferred) or
`toml-fmt.toml` at the repository root. `toml-fmt` walks upward from each
input file's directory until it finds one. You can group defaults under
`[default]` or use bare top-level keys as shorthand (never mixed in the same
file), and add `[override."<path-or-glob>"]` sections evaluated top to bottom:

```toml
#:schema https://mrdgh2821.github.io/toml-fmt/schema.json
# .config/toml-fmt.toml
[default]
toml_version = "v1.1.0"
indent_style = "space"
indent_size = 2
max_line_length = 80
end_of_line = "lf"
insert_final_newline = true
array_trailing_comma = true
table_blank_lines = 1
allowed_blank_lines = 2
align_entries = false
align_comments = false
ignore_files = ["*.gen.toml", "!keep.gen.toml"]

[override."Cargo.toml"]
respect_editorconfig = false
indent_size = 4
```

If both `.config/toml-fmt.toml` and `toml-fmt.toml` exist in the same
directory, `.config/toml-fmt.toml` wins.

## Enable editor validation and autocomplete

Add the `#:schema` comment directive as the first line of your config file:

```toml
#:schema https://mrdgh2821.github.io/toml-fmt/schema.json
```

Editors backed by Taplo, Even Better TOML, or Tombi use this schema for
autocompletion, hover docs, and unknown-key diagnostics. Do not set a `"$schema"`
TOML key inside the file.

## Set personal defaults with XDG config

To apply defaults across repositories that do not have a project config,
create `$XDG_CONFIG_HOME/toml-fmt/config.toml` (or
`$HOME/.config/toml-fmt/config.toml` when `XDG_CONFIG_HOME` is unset, empty,
or relative):

```toml
indent_size = 4
[sort]
method = "version_sort"
```

Project config files and `.editorconfig` override XDG user defaults.

## Use an explicit config file

Pass `--config <PATH>` to ignore both XDG and project config discovery:

```sh
toml-fmt --config ./strict.toml config.toml
```

`.editorconfig` still applies below the explicit config file, and explicit CLI
flags still override it.

## Override settings on the CLI

Most scalar TOML config keys map to matching `kebab-case` CLI flags (with
nested table prefixes such as `--expand-table-depth` and `--sort-keys`; note
that `collapse.skip_on_max_line_length` maps to
`--skip-collapse-on-max-line-length`, and `--sort-array-tables-order` is a
CLI-only order override). Array-of-Tables Sort Rules have no CLI flag:

```sh
toml-fmt --max-line-length 100 --align-entries --sort-keys=false config.toml
```

Use `=` when supplying an explicit boolean value (`--sort-keys=false`). Passing
`--sort-keys` without `=` sets it to `true`.

## Format from stdin with project config

When reading from stdin (no path argument or `-`), `toml-fmt` starts upward
config and `.editorconfig` discovery from your current working directory:

```sh
cat Cargo.toml | toml-fmt --diff
```

## Verify key spelling

`toml-fmt` rejects unknown keys and invalid values with exit code `3`.
`trim_trailing_whitespace` can be set in `.editorconfig`, `toml-fmt.toml`, or
with `--trim-trailing-whitespace`. Document-level
`# toml-fmt: disable-file = ["trim_trailing_whitespace"]` suppresses trimming for a
file.

See the [Configuration reference](/toml-fmt/reference/configuration/) for
every key and default. If you are upgrading flat `sort_*` keys or old
directive/mask names from `0.2.x`, see
[Migrate to 0.3.0](/toml-fmt/guides/migrating-to-0-3/).
