---
description: Complete schema for toml-fmt.toml, XDG/project discovery, Array-of-Tables Sort Rules, JSONPath selectors, and .editorconfig properties.
title: Configuration Reference
---

## File locations and precedence

Without `--config`, `toml-fmt` merges settings from lowest to highest precedence:

1. Built-in defaults
2. XDG user config: `$XDG_CONFIG_HOME/toml-fmt/config.toml` (when
   `XDG_CONFIG_HOME` is non-empty and absolute), otherwise
   `$HOME/.config/toml-fmt/config.toml`
3. `.editorconfig` (walking upward until `root = true`)
4. Project config (walking upward, preferring `.config/toml-fmt.toml` over
   `toml-fmt.toml` in each directory)
5. [Comment Directives](/toml-fmt/reference/comment-directives/) inside the
   input file
6. Explicit CLI flags

When you pass `--config <PATH>`, XDG and project config discovery are skipped.
`.editorconfig` still applies below the explicit config file:

```text
defaults -> .editorconfig -> explicit config -> Comment Directives -> CLI flags
```

Explicit CLI flags override Comment Directive formatting settings, except
options listed in a Disable Mask (`disable` or `disable-next-node`).

For stdin input, discovery starts from `cwd/_.toml`.

Config parsing is strict: unknown keys, wrong types, empty key paths, and
invalid enum values fail with exit code `3`.

## JSON Schema

The published Draft-07 JSON Schema is served at:

```text
https://mrdgh2821.github.io/toml-fmt/schema.json
```

Bind it at the top of `toml-fmt.toml`, `.config/toml-fmt.toml`, or your XDG
user config with the `#:schema` comment directive (do not use a `"$schema"`
TOML key):

```toml
#:schema https://mrdgh2821.github.io/toml-fmt/schema.json
```

The schema is generated from the Rust config structs via `schemars` and
committed at `docs/public/schema.json`. Run `UPDATE_SCHEMA=1 cargo test` to
regenerate it; `cargo test --locked` fails if the committed file drifts.

## Core keys

All config keys use `snake_case`.

| Key                        | Type              | Default    | Valid values / constraints                                   |
| -------------------------- | ----------------- | ---------- | ------------------------------------------------------------ |
| `toml_version`             | string            | `"v1.1.0"` | `"v1.0.0"`, `"v1.1.0"`                                       |
| `indent_style`             | string            | `"space"`  | `"space"`, `"tab"`                                           |
| `indent_size`              | integer or string | `2`        | Positive integer (`>= 1`) or `"tab"` (uses `tab_width`)      |
| `tab_width`                | integer           | `2`        | Positive integer (`>= 1`); defaults to numeric `indent_size` |
| `max_line_length`          | integer or string | `80`       | Positive integer (`>= 1`) or `"off"` (disables wrapping)     |
| `respect_editorconfig`     | boolean           | `true`     | `true`, `false`                                              |
| `end_of_line`              | string            | `"auto"`   | `"auto"`, `"lf"`, `"crlf"`                                   |
| `insert_final_newline`     | boolean           | `true`     | `true`, `false`                                              |
| `trim_trailing_whitespace` | boolean           | `false`    | `true`, `false` (preserves multiline strings)                |
| `array_trailing_comma`     | boolean           | `true`     | `true`, `false`                                              |
| `table_blank_lines`        | integer           | `1`        | Non-negative integer (`>= 0`)                                |
| `allowed_blank_lines`      | integer           | `2`        | Non-negative integer (`>= 0`)                                |
| `align_entries`            | boolean           | `false`    | `true`, `false`                                              |
| `align_comments`           | boolean           | `false`    | `true`, `false`                                              |

`end_of_line = "auto"` emits CRLF only when the input has strictly more CRLF
endings than LF endings. Ties and single-line inputs emit LF.

When `indent_size = "tab"`, the effective indentation column width resolves
from `tab_width` (falling back to `2` when unset). When `tab_width` is unset
and `indent_size` is numeric, `tab_width` defaults to `indent_size`.

When `max_line_length = "off"`, line-width wrapping thresholds and
`skip_collapse_on_line_width` are disabled.

`respect_editorconfig` resolves across
`defaults (true) -> XDG -> project (or explicit --config) -> CLI` **before**
`.editorconfig` is applied. When `false`, all `.editorconfig` settings are
discarded, including keys unset in config files.

Obsolete `indent_width` and `line_width` keys are rejected with exit code `3`.

## Table reshaping keys

| Key                              | Type             | Default | Valid values / constraints                                                                                                    |
| -------------------------------- | ---------------- | ------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `table_depth`                    | integer          | unset   | Non-negative integer (`>= 0`). `0` is root, `[a]` is `1`, `[a.b]` is `2`.                                                     |
| `expand_tables`                  | array of strings | `[]`    | Valid TOML key paths always emitted as `[table]` headers.                                                                     |
| `collapse_tables`                | array of strings | `[]`    | Valid TOML key paths always collapsed into dotted keys.                                                                       |
| `collapse_arrays_of_tables`      | boolean          | `false` | Fold `[[...]]` beyond `table_depth` into inline-table arrays.                                                                 |
| `collapse_empty_tables`          | boolean          | `true`  | Fold empty leaf tables beyond `table_depth` into `name = {}`.                                                                 |
| `skip_collapse_on_line_width`    | boolean          | `false` | Keep a header when any collapsed `key = value` entry would exceed `max_line_length` (ignored when `max_line_length = "off"`). |
| `collapse_commented_only_tables` | boolean          | `false` | Allow collapsing tables that contain only comments.                                                                           |

Within each layer (CLI, directive, config), the deepest matching ancestor path
wins. When `expand_tables` and `collapse_tables` match at the same depth,
`collapse_tables` wins.

## Sorting keys

| Key                  | Type    | Default           | Valid values / constraints                            |
| -------------------- | ------- | ----------------- | ----------------------------------------------------- |
| `sort_keys`          | boolean | `false`           | Sort keys inside tables.                              |
| `sort_tables`        | boolean | `false`           | Sort `[table]` and `[[...]]` sections by header name. |
| `sort_arrays`        | boolean | `false`           | Sort elements inside arrays.                          |
| `sort_inline_tables` | boolean | `false`           | Sort keys inside inline tables.                       |
| `sort_method`        | string  | `"lexicographic"` | `"lexicographic"`, `"version_sort"`                   |

## Array-of-Tables Sort Rules (`[[sort.array_of_tables]]`)

Define rules with `[[sort.array_of_tables]]` headers or as an inline-table
array (`sort.array_of_tables = [{ path = "..." }]`). The first matching rule
wins.

| Field    | Required | Type             | Default                | Behavior                                                                                                                                                                                        |
| -------- | -------- | ---------------- | ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `path`   | yes      | string           | —                      | JSONPath subset selecting the `[[...]]` array to sort.                                                                                                                                          |
| `files`  | no       | array of strings | `[]`                   | Glob patterns (with `!` negation). Empty matches all files, including stdin.                                                                                                                    |
| `by`     | no       | string           | `"first_key"`          | `"first_key"` captures each element's first source key before `sort_keys` runs; any other non-empty string selects that key (missing keys fall back to the element's alphabetically first key). |
| `order`  | no       | string           | `"ascending"`          | `"ascending"`, `"descending"`                                                                                                                                                                   |
| `method` | no       | string           | inherits `sort_method` | `"lexicographic"`, `"version_sort"`                                                                                                                                                             |

Relative `files` globs resolve from the config file's directory. When the
config file is `.config/toml-fmt.toml`, relative globs resolve from the parent
directory of `.config/` (the repository root). Patterns without `/` match the
file basename.

### JSONPath subset

`sort.array_of_tables.path` must start with `$` and supports:

| Segment    | Meaning                                               |
| ---------- | ----------------------------------------------------- |
| `$`        | Document root                                         |
| `.name`    | Property key matching `[A-Za-z0-9_-]+`                |
| `['name']` | Quoted property key (`\'` and `\\` escapes supported) |
| `[*]`      | Wildcard array index                                  |
| `.*`       | Wildcard table key                                    |

## Quoting keys (`[quote]`)

| Key           | Type   | Default      | Valid values                                                                                 |
| ------------- | ------ | ------------ | -------------------------------------------------------------------------------------------- |
| `quote.keys`  | string | `"preserve"` | `"preserve"`, `"remove"` (strips quotes from bare-safe ASCII keys matching `[A-Za-z0-9_-]+`) |
| `quote.style` | string | `"preserve"` | `"preserve"`, `"double"`, `"single"` (applies to string values and non-bare keys)            |

String values are never unquoted. With `quote.style = "single"`, a single-line
basic string stays double-quoted if it contains `'` or a control character. A
multiline basic string stays double-quoted if it contains `'''`, ends in `'`,
contains a control character other than `\n`, or has a line-ending backslash in
the source representation.

## Supported `.editorconfig` properties

| Property                   | Values handled                          | Maps to                                                        |
| -------------------------- | --------------------------------------- | -------------------------------------------------------------- |
| `root`                     | `true` / `false` (preamble only)        | Stops upward `.editorconfig` walk                              |
| `indent_style`             | `space`, `tab`, `unset`                 | `indent_style`                                                 |
| `indent_size`              | positive integer, `tab`, `unset`        | `indent_size`                                                  |
| `tab_width`                | positive integer, `unset`               | `tab_width`                                                    |
| `end_of_line`              | `lf`, `crlf`, `unset` (`cr` is ignored) | `end_of_line`                                                  |
| `insert_final_newline`     | `true`, `false`, `unset`                | `insert_final_newline`                                         |
| `trim_trailing_whitespace` | `true`, `false`, `unset`                | `trim_trailing_whitespace` (preserves multiline strings)       |
| `max_line_length`          | positive integer, `off`, `unset`        | `max_line_length` (`off` sets `"off"`, `unset` clears setting) |

Section globs support `*`, `**`, `?`, `[...]`, `[!...]`, `{a,b}`, and numeric
ranges `{1..10}` (zero-padded when either bound has a leading zero, up to span
10,000).
