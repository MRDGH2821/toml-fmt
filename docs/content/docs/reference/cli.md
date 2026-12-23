---
description: Command-line syntax, flags, boolean parsing, input discovery, exit codes, and stream behavior for toml-fmt.
title: CLI Reference
---

## Synopsis

```sh
toml-fmt [OPTIONS] [PATH]...
```

When you pass no `PATH` arguments, or pass `-`, `toml-fmt` reads TOML from
stdin. Pass `--` before paths that begin with `-` (for example,
`toml-fmt -- -config.toml`).

`toml-fmt` writes formatted TOML to stdout by default for both stdin and file
paths. Diagnostics go to stderr with the prefix `toml-fmt:`.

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

Boolean flags use `require_equals = true` with `default_missing_value = "true"`:

- `--sort-keys` sets `sort_keys` to `true`.
- `--sort-keys=true` sets `sort_keys` to `true`.
- `--sort-keys=false` sets `sort_keys` to `false`.
- `--sort-keys config.toml` sets `sort_keys` to `true` and treats `config.toml`
  as an input path.

## Formatting flags

### Core formatting

| Flag                              | Values                        | Default  | Config key             |
| --------------------------------- | ----------------------------- | -------- | ---------------------- |
| `--toml-version <VALUE>`          | `v1.0.0`, `v1.1.0`            | `v1.1.0` | `toml_version`         |
| `--indent-style <VALUE>`          | `space`, `tab`                | `space`  | `indent_style`         |
| `--indent-width <N>`              | Positive integer (`>= 1`)     | `2`      | `indent_width`         |
| `--line-width <N>`                | Positive integer (`>= 1`)     | `80`     | `line_width`           |
| `--end-of-line <VALUE>`           | `auto`, `lf`, `crlf`          | `auto`   | `end_of_line`          |
| `--insert-final-newline[=<BOOL>]` | `true`, `false`               | `true`   | `insert_final_newline` |
| `--array-trailing-comma[=<BOOL>]` | `true`, `false`               | `true`   | `array_trailing_comma` |
| `--table-blank-lines <N>`         | Non-negative integer (`>= 0`) | `1`      | `table_blank_lines`    |
| `--allowed-blank-lines <N>`       | Non-negative integer (`>= 0`) | `2`      | `allowed_blank_lines`  |
| `--align-entries[=<BOOL>]`        | `true`, `false`               | `false`  | `align_entries`        |
| `--align-comments[=<BOOL>]`       | `true`, `false`               | `false`  | `align_comments`       |

`trim_trailing_whitespace` has no CLI flag and no `toml-fmt.toml` key. It
defaults to `false` and is controlled through `.editorconfig`.

### Table reshaping

| Flag                                        | Values                        | Default | Config key                       |
| ------------------------------------------- | ----------------------------- | ------- | -------------------------------- |
| `--table-depth <N>`                         | Non-negative integer (`>= 0`) | unset   | `table_depth`                    |
| `--expand-tables <PATH>`                    | TOML key path(s)              | `[]`    | `expand_tables`                  |
| `--collapse-tables <PATH>`                  | TOML key path(s)              | `[]`    | `collapse_tables`                |
| `--collapse-arrays-of-tables[=<BOOL>]`      | `true`, `false`               | `false` | `collapse_arrays_of_tables`      |
| `--collapse-empty-tables[=<BOOL>]`          | `true`, `false`               | `true`  | `collapse_empty_tables`          |
| `--skip-collapse-on-line-width[=<BOOL>]`    | `true`, `false`               | `false` | `skip_collapse_on_line_width`    |
| `--collapse-commented-only-tables[=<BOOL>]` | `true`, `false`               | `false` | `collapse_commented_only_tables` |

`--expand-tables` and `--collapse-tables` accept either repeated flags or
comma-separated TOML key paths. Commas inside quoted key segments are kept as
part of the key name.

### Sorting and quoting

| Flag                            | Values                          | Default         | Config key           |
| ------------------------------- | ------------------------------- | --------------- | -------------------- |
| `--sort-keys[=<BOOL>]`          | `true`, `false`                 | `false`         | `sort_keys`          |
| `--sort-tables[=<BOOL>]`        | `true`, `false`                 | `false`         | `sort_tables`        |
| `--sort-arrays[=<BOOL>]`        | `true`, `false`                 | `false`         | `sort_arrays`        |
| `--sort-inline-tables[=<BOOL>]` | `true`, `false`                 | `false`         | `sort_inline_tables` |
| `--sort-method <VALUE>`         | `lexicographic`, `version_sort` | `lexicographic` | `sort_method`        |
| `--quote-keys <VALUE>`          | `preserve`, `remove`            | `preserve`      | `quote.keys`         |
| `--quote-style <VALUE>`         | `preserve`, `double`, `single`  | `preserve`      | `quote.style`        |

Array-of-Tables Sort Rules (`[[sort.array_of_tables]]`) are configured only in
TOML config files; there is no CLI flag for them.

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

| Code | Meaning                                                                                                   |
| ---- | --------------------------------------------------------------------------------------------------------- |
| `0`  | Success, all inputs already formatted, `--help`/`--version`, or `BrokenPipe` on stdout.                   |
| `1`  | One or more inputs need formatting under `--check` or `--diff` (with no errors).                          |
| `2`  | CLI usage error: invalid flag/argument, `--indent-width 0`, `--line-width 0`, or `--in-place` with stdin. |
| `3`  | Parse, TOML v1.0.0 validation, config, Comment Directive, or IO error.                                    |
