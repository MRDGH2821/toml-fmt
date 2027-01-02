---
description: Command-line syntax, flags, boolean parsing, input discovery, exit codes, and stream behavior for toml-fmt.
title: CLI Reference
---

## Synopsis

```sh
toml-fmt [OPTIONS] [PATH]...
toml-fmt completion <SHELL> [--install] [--force]
toml-fmt init [--force] [-o PATH]
toml-fmt migrate [--write] [--config PATH] [--xdg] [PATH]...
toml-fmt help [SUBCOMMAND]
```

When you pass no `PATH` arguments, or pass `-`, `toml-fmt` reads TOML from
stdin. When no `PATH` arguments are given and stdin is an interactive
terminal, `toml-fmt` prints a concise usage hint referencing `toml-fmt --help`
and `toml-fmt init` to stderr and exits `2` instead of waiting for EOF. Piped
stdin and explicit `-` continue reading stdin and writing formatted TOML to
stdout. Pass `--` before paths that begin with `-` (for example,
`toml-fmt -- -config.toml`).

`toml-fmt help [SUBCOMMAND]` prints the top-level or subcommand help. Because
`help` is also a subcommand name, format a literal file named `help` with
`./help` or `-- help`.

`toml-fmt` writes formatted TOML to stdout by default for both stdin and file
paths. Diagnostics go to stderr with the prefix `toml-fmt:`.

For the complete flag-and-choice reference generated directly from
`docs/public/toml-fmt.usage.kdl`, see
[CLI Reference (Auto-generated)](/toml-fmt/reference/cli-generated/).

## Modes and meta flags

| Flag              | Short | Conflicts with      | Behavior                                                                                                                 |
| ----------------- | ----- | ------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `--in-place`      | `-i`  | `--check`, `--diff` | Rewrite changed files atomically via a same-directory temp file and rename. Errors with exit code `2` on stdin.          |
| `--check`         | —     | `--in-place`        | Do not modify files. Write `toml-fmt: <label>: would reformat` to stderr for each changed input and exit `1`.            |
| `--diff`          | —     | `--in-place`        | Do not modify files. Write a unified diff to stdout for each changed input and exit `1`. Can be combined with `--check`. |
| `--config <PATH>` | —     | —                   | Read config from `<PATH>` and skip XDG and project config discovery. `.editorconfig` still applies.                      |
| `--help`          | `-h`  | —                   | Print help text and exit `0`.                                                                                            |
| `--version`       | `-V`  | —                   | Print version and exit `0`.                                                                                              |

## Boolean flag syntax

Value-taking boolean formatting flags use `require_equals` with
`default_missing = "true"`:

- `--sort-keys` sets `sort.keys` to `true`.
- `--sort-keys=true` sets `sort.keys` to `true`.
- `--sort-keys=false` sets `sort.keys` to `false`.
- `--sort-keys config.toml` sets `sort.keys` to `true` and treats `config.toml`
  as an input path.

Presence-only switches such as `--in-place`, `--check`, `--diff`, `--install`,
and `--force` are enabled by their presence and cannot be disabled with
`=false`.

## Formatting flags

### Core formatting

| Flag                                  | Values                        | Default  | Config key                 |
| ------------------------------------- | ----------------------------- | -------- | -------------------------- |
| `--toml-version <VALUE>`              | `v1.0.0`, `v1.1.0`            | `v1.1.0` | `toml_version`             |
| `--indent-style <VALUE>`              | `space`, `tab`                | `space`  | `indent_style`             |
| `--indent-size <N\|tab>`              | Positive integer, `tab`       | `2`      | `indent_size`              |
| `--tab-width <N>`                     | Positive integer (`>= 1`)     | `2`      | `tab_width`                |
| `--max-line-length <N\|off>`          | Positive integer, `off`       | `80`     | `max_line_length`          |
| `--respect-editorconfig[=<BOOL>]`     | `true`, `false`               | `true`   | `respect_editorconfig`     |
| `--end-of-line <VALUE>`               | `auto`, `lf`, `crlf`          | `auto`   | `end_of_line`              |
| `--insert-final-newline[=<BOOL>]`     | `true`, `false`               | `true`   | `insert_final_newline`     |
| `--trim-trailing-whitespace[=<BOOL>]` | `true`, `false`               | `false`  | `trim_trailing_whitespace` |
| `--array-trailing-comma[=<BOOL>]`     | `true`, `false`               | `true`   | `array_trailing_comma`     |
| `--table-blank-lines <N>`             | Non-negative integer (`>= 0`) | `1`      | `table_blank_lines`        |
| `--allowed-blank-lines <N>`           | Non-negative integer (`>= 0`) | `2`      | `allowed_blank_lines`      |
| `--align-entries[=<BOOL>]`            | `true`, `false`               | `false`  | `align_entries`            |
| `--align-comments[=<BOOL>]`           | `true`, `false`               | `false`  | `align_comments`           |

`--trim-trailing-whitespace` preserves whitespace inside multiline strings.
`--respect-editorconfig` resolves across `defaults -> XDG -> project (or --config) -> CLI`
before `.editorconfig` is applied; when `false`, all `.editorconfig` properties
are ignored. Obsolete `--indent-width` and `--line-width` flags are rejected
with exit code `2`.

### Table reshaping

| Flag                                          | Values                        | Default | Config key                         |
| --------------------------------------------- | ----------------------------- | ------- | ---------------------------------- |
| `--expand-table-depth <N>`                    | Non-negative integer (`>= 0`) | unset   | `expand.table_depth`               |
| `--expand-inline-tables[=<BOOL>]`             | `true`, `false`               | `false` | `expand.inline_tables`             |
| `--expand-empty-inline-tables[=<BOOL>]`       | `true`, `false`               | `false` | `expand.empty_inline_tables`       |
| `--expand-nested-inline-tables[=<BOOL>]`      | `true`, `false`               | `true`  | `expand.nested_inline_tables`      |
| `--expand-explicit-inline-tables[=<BOOL>]`    | `true`, `false`               | `false` | `expand.explicit_inline_tables`    |
| `--collapse-table-depth <N>`                  | Non-negative integer (`>= 0`) | unset   | `collapse.table_depth`             |
| `--expand-tables <PATH>`                      | TOML key path(s)              | `[]`    | `expand.tables` (overrides only)   |
| `--collapse-tables <PATH>`                    | TOML key path(s)              | `[]`    | `collapse.tables` (overrides only) |
| `--collapse-arrays-of-tables[=<BOOL>]`        | `true`, `false`               | `false` | `collapse.arrays_of_tables`        |
| `--collapse-empty-tables[=<BOOL>]`            | `true`, `false`               | `true`  | `collapse.empty_tables`            |
| `--skip-collapse-on-max-line-length[=<BOOL>]` | `true`, `false`               | `false` | `collapse.skip_on_max_line_length` |
| `--collapse-commented-only-tables[=<BOOL>]`   | `true`, `false`               | `false` | `collapse.commented_only_tables`   |

When both `--expand-table-depth` and `--collapse-table-depth` are set,
`expand <= collapse` is required (CLI-only inversions exit `2`; config/directive
inversions exit `3`). Obsolete `--table-depth` and
`--skip-collapse-on-line-width` flags are rejected with exit code `2`.

`--expand-tables` and `--collapse-tables` accept either repeated flags or
comma-separated TOML key paths. Commas inside quoted key segments are kept as
part of the key name.

### Sorting and quoting

| Flag                                | Values                              | Default             | Config key                        |
| ----------------------------------- | ----------------------------------- | ------------------- | --------------------------------- |
| `--sort-keys[=<BOOL>]`              | `true`, `false`                     | `false`             | `sort.keys`                       |
| `--sort-tables[=<BOOL>]`            | `true`, `false`                     | `false`             | `sort.tables`                     |
| `--sort-arrays[=<BOOL>]`            | `true`, `false`                     | `false`             | `sort.arrays`                     |
| `--sort-inline-tables[=<BOOL>]`     | `true`, `false`                     | `false`             | `sort.inline_tables`              |
| `--sort-method <VALUE>`             | `lexicographic`, `version_sort`     | `lexicographic`     | `sort.method`                     |
| `--sort-table-keys-order <VALUE>`   | `ascending`, `descending`, `schema` | `ascending`         | `sort.table_keys_order`           |
| `--sort-array-tables-order <VALUE>` | `ascending`, `descending`           | rule or `ascending` | Array-of-Tables Sort Rule `order` |
| `--quote-keys <VALUE>`              | `preserve`, `remove`                | `preserve`          | `quote.keys`                      |
| `--quote-style <VALUE>`             | `preserve`, `double`, `single`      | `preserve`          | `quote.style`                     |

`--sort-table-keys-order` and `--sort-array-tables-order` set order only. They
override config and Comment Directives. A Disable Mask still wins: disabling
`sort.table_keys_order` keeps ascending order for that scope, whereas disabling
`sort.array_tables_order` skips reordering that `[[...]]` group completely
(preserving source order).

Array-of-Tables Sort Rules (`[[sort.array_of_tables]]`) are configured in
TOML config files. `--sort-array-tables-order` overrides a matched rule's
direction and does not add a scalar config key.

## Shell completions

```sh
toml-fmt completion <SHELL> [--install] [--force]
```

Supported `<SHELL>` values: `bash`, `elvish`, `fish`, `nu`, `nushell`,
`powershell`, `pwsh`, `zsh`.

Generated scripts are self-contained and call `toml-fmt __complete_word__`
directly on `<Tab>` without requiring the external `usage` binary on `PATH`.

| Flag        | Requires    | Behavior                                                                                                                         |
| ----------- | ----------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `--install` | —           | Write the completion script to the shell's completion directory instead of stdout. Leaves stdout empty; writes status to stderr. |
| `--force`   | `--install` | With `--install`, overwrite an existing file that was not generated by `usage` without creating a backup.                        |

- Without `--install`, `toml-fmt completion <SHELL>` writes only the script to
  stdout so it can be piped or redirected.
- With `--install`, refusing to overwrite a non-usage file (without `--force`)
  or failing to write exits `3` with a `toml-fmt:` diagnostic on stderr.
- Combining `completion` with formatting flags, mode flags (`-i` /
  `--in-place`, `--check`, `--diff`), or `--config` exits `2`.
- Passing an unknown shell or `--force` without `--install` exits `2`.
- To format a literal file named `completion`, pass `./completion` or
  `-- completion`.

## Starter configuration (`toml-fmt init`)

```sh
toml-fmt init [--force] [-o PATH]
```

`toml-fmt init` writes a complete starter configuration to
`.config/toml-fmt.toml` by default using `[default]`, `[default.expand]`,
`[default.collapse]`, `[default.quote]`, `[default.sort]`, and commented
`[override."..."]` examples. Every key accepted by strict config parsing is
included and commented out, with its documented default except
`expand.table_depth` and `collapse.table_depth`, which are shown as commented
example values because their defaults are unset. Missing parent directories are
created automatically.

| Flag                    | Behavior                                                                                                                                 |
| ----------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `-o`, `--output <PATH>` | Write to `<PATH>` instead of `.config/toml-fmt.toml`. Use `--output -` to print the starter config to stdout without creating any files. |
| `--force`               | Overwrite an existing target file atomically. Without `--force`, an existing target is left untouched and `toml-fmt init` exits `3`.     |

- When the default `.config/toml-fmt.toml` target is written and a sibling
  `toml-fmt.toml` already exists in the current directory, `toml-fmt init`
  still creates `.config/toml-fmt.toml` and prints a one-line warning to
  stderr noting that `.config/toml-fmt.toml` takes precedence.
- Combining `init` with formatting flags, mode flags (`-i` / `--in-place`,
  `--check`, `--diff`), or `--config` exits `2`. Unknown flags and extra
  positional arguments also exit `2`.
- To format a literal file named `init`, pass `./init` or `-- init`.

## Migrate sort keys and directives (`toml-fmt migrate`)

```sh
toml-fmt migrate [--write] [--config PATH] [--xdg] [PATH]...
```

With no `PATH` arguments, `toml-fmt migrate` rewrites the selected config
file. It moves flat `sort_keys`, `sort_tables`, `sort_arrays`,
`sort_inline_tables`, and `sort_method` into `[sort]`, `[default.sort]`, or
`[override."...".sort]`.

With `PATH` arguments, migrate rewrites deprecated Comment Directive and
Disable Mask names in those TOML files and directories: `sort_keys`,
`sort_tables`, `sort_arrays`, `sort_inline_tables`, `sort_method`,
`table_keys_order`, and `array_tables_order`. It writes the dotted form and
does not format the files. `--config` or `--xdg` may be combined with paths to
migrate both the selected config file and the target TOML files.
A directory walk skips `.git`, non-`.toml` files, and files matched by
`ignore_files`. An explicit file path is still rewritten.

The default is a dry-run that prints the planned changes. `--write` applies
them. If any table or file already sets both an old name and the matching new
name, migrate reports the conflict and does not write any files. `migrate -`
exits `2`.

Without `--config` or `--xdg`, config migrate uses the project config
discovered from the current directory (`.config/toml-fmt.toml`, otherwise
`toml-fmt.toml`). `--config PATH` migrates that file. `--xdg` migrates the
XDG user config.

## Directory discovery and multi-file behavior

When you pass a directory path, `toml-fmt` walks it recursively with these rules:

- Skips `.git` directories.
- Sorts directory entries by filename.
- Follows symlinks that point to regular files.
- Includes only files with the exact `.toml` extension.

When processing multiple files, `toml-fmt` streams valid formatted outputs and
continues past per-file errors. If any input fails, the final exit code is `3`,
even if another file also needed formatting.

## Streams, color, and signals

- Diagnostics write to stderr prefixed with `toml-fmt:`.
- ANSI color obeys `NO_COLOR` and TTY detection independently for stdout diffs
  and stderr diagnostics.
- `BrokenPipe` when writing stdout (for example, piping to `head`) exits `0`.
- On Unix, `SIGINT` and `SIGTERM` handlers remove any active temporary file
  created for `-i` / `--in-place` before exiting with `128 + signal`.

## Exit codes

| Code | Meaning                                                                                                                                                                                                                                                                                                                                                                                                                   |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `0`  | Success, all inputs already formatted, `--help`/`--version`, or `BrokenPipe` on stdout.                                                                                                                                                                                                                                                                                                                                   |
| `1`  | One or more inputs need formatting under `--check` or `--diff` (with no errors).                                                                                                                                                                                                                                                                                                                                          |
| `2`  | CLI usage error: invalid flag/argument, duplicate scalar flag, `--indent-size 0`, `--tab-width 0`, `--max-line-length 0`, `--expand-table-depth > --collapse-table-depth`, obsolete `--indent-width` / `--line-width` / `--table-depth` / `--skip-collapse-on-line-width`, `--in-place` with stdin, bare `toml-fmt` in a TTY, `migrate -`, `--config` combined with `--xdg`, or invalid `completion` / `init` invocation. |
| `3`  | Parse, TOML v1.0.0 validation, config, Comment Directive, completion install/IO, `init` refusing an existing target without `--force`, `migrate` errors (missing config, conflict, or IO), or file IO error.                                                                                                                                                                                                              |
