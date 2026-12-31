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
options listed in a Disable Mask (`disable-file` or `disable`).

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

Before/After examples for every key are in
[Configuration examples](/toml-fmt/reference/configuration-examples/).

## Core keys

All config keys use `snake_case`.

| Key                                                                                                | Type              | Default    | Valid values / constraints                                   |
| -------------------------------------------------------------------------------------------------- | ----------------- | ---------- | ------------------------------------------------------------ |
| [`toml_version`](/toml-fmt/reference/configuration-examples/toml-version/)                         | string            | `"v1.1.0"` | `"v1.0.0"`, `"v1.1.0"`                                       |
| [`indent_style`](/toml-fmt/reference/configuration-examples/indent-style/)                         | string            | `"space"`  | `"space"`, `"tab"`                                           |
| [`indent_size`](/toml-fmt/reference/configuration-examples/indent-size/)                           | integer or string | `2`        | Positive integer (`>= 1`) or `"tab"` (uses `tab_width`)      |
| [`tab_width`](/toml-fmt/reference/configuration-examples/tab-width/)                               | integer           | `2`        | Positive integer (`>= 1`); defaults to numeric `indent_size` |
| [`max_line_length`](/toml-fmt/reference/configuration-examples/max-line-length/)                   | integer or string | `80`       | Positive integer (`>= 1`) or `"off"` (disables wrapping)     |
| [`respect_editorconfig`](/toml-fmt/reference/configuration-examples/respect-editorconfig/)         | boolean           | `true`     | `true`, `false`                                              |
| [`end_of_line`](/toml-fmt/reference/configuration-examples/end-of-line/)                           | string            | `"auto"`   | `"auto"`, `"lf"`, `"crlf"`                                   |
| [`insert_final_newline`](/toml-fmt/reference/configuration-examples/insert-final-newline/)         | boolean           | `true`     | `true`, `false`                                              |
| [`trim_trailing_whitespace`](/toml-fmt/reference/configuration-examples/trim-trailing-whitespace/) | boolean           | `false`    | `true`, `false` (preserves multiline strings)                |
| [`array_trailing_comma`](/toml-fmt/reference/configuration-examples/array-trailing-comma/)         | boolean           | `true`     | `true`, `false`                                              |
| [`table_blank_lines`](/toml-fmt/reference/configuration-examples/table-blank-lines/)               | integer           | `1`        | Non-negative integer (`>= 0`)                                |
| [`allowed_blank_lines`](/toml-fmt/reference/configuration-examples/allowed-blank-lines/)           | integer           | `2`        | Non-negative integer (`>= 0`)                                |
| [`align_entries`](/toml-fmt/reference/configuration-examples/align-entries/)                       | boolean           | `false`    | `true`, `false`                                              |
| [`align_comments`](/toml-fmt/reference/configuration-examples/align-comments/)                     | boolean           | `false`    | `true`, `false`                                              |
| [`ignore_files`](/toml-fmt/reference/configuration-examples/ignore-files/)                         | array of strings  | `[]`       | Non-empty glob patterns; later `!` patterns un-ignore        |

`end_of_line = "auto"` emits CRLF only when the input has strictly more CRLF
endings than LF endings. Ties and single-line inputs emit LF.

When `indent_size = "tab"`, the effective indentation column width resolves
from `tab_width` (falling back to `2` when unset). When `tab_width` is unset
and `indent_size` is numeric, `tab_width` defaults to `indent_size`.

When `max_line_length = "off"`, line-width wrapping thresholds and
`collapse.skip_on_max_line_length` are disabled.

`respect_editorconfig` resolves per target path across
`defaults (true) -> XDG ([default] + matching [override]) -> project or explicit --config ([default] + matching [override]) -> CLI`
**before** `.editorconfig` is applied. When `false`, all `.editorconfig`
settings are discarded, including keys unset in config files.

Obsolete `indent_width`, `line_width`, `table_depth`, `expand_tables`,
`collapse_tables`, `collapse_arrays_of_tables`, `collapse_empty_tables`,
`skip_collapse_on_line_width`, and `collapse_commented_only_tables` keys are
rejected with exit code `3`.

## File layout and `[override."<path-or-glob>"]`

A configuration file accepts either:

- `[default]` (with `[default.expand]`, `[default.collapse]`, `[default.quote]`,
  `[default.sort]`), or
- bare top-level keys/tables (`[expand]`, `[collapse]`, `[quote]`, `[sort]`) as
  shorthand for `[default]`.

Mixing `[default]` with any bare top-level config key or table is rejected with
exit code `3`.

`[override."<path-or-glob>"]` is valid alongside either layout or on its own.
Each key is a single non-empty path or glob pattern:

- Patterns containing `/` resolve relative to the config file's directory (the
  parent of `.config/` when the config is `.config/toml-fmt.toml`).
- Patterns without `/` match the file basename.
- Stdin never matches `[override."..."]`.
- `files` is disallowed inside `[override."..."]` and `sort.array_of_tables`.
- Matching overrides evaluate in **top-to-bottom source order** on top of
  `[default]`:
  - Scalar options use later-wins replacement.
  - `expand.tables` and `collapse.tables` concatenate across matching overrides
    and XDG -> project layers. The deepest matching ancestor wins; on an exact
    same-path tie, the later override / higher layer wins; within one block,
    `collapse.tables` wins ties.
  - `sort.array_of_tables` prepends later matching override rules ahead of
    earlier matching overrides and `[default]` rules so first-matching-rule-wins
    honors override precedence.
  - `ignore_files` concatenates across `[default]`, matching overrides, and
    XDG -> project layers (or explicit `--config`). Each pattern keeps the
    base directory of the config file that defined it. A later `!` pattern
    un-ignores an earlier match.
- Ignored files are skipped completely: exit `0` with no stdout, diff, or
  in-place rewrite, including explicit file arguments and directory walks.
- Stdin never matches `ignore_files`.

## Table reshaping keys

| Key                                                                                                                | Type    | Default | Valid values / constraints                                                                                                             |
| ------------------------------------------------------------------------------------------------------------------ | ------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| [`expand.table_depth`](/toml-fmt/reference/configuration-examples/expand-table-depth/)                             | integer | unset   | Non-negative integer (`>= 0`). Expand dotted keys at or below this depth into `[table]` headers.                                       |
| [`expand.inline_tables`](/toml-fmt/reference/configuration-examples/expand-inline-tables/)                         | boolean | `false` | Expand eligible inline tables into `[table]` headers. Inline tables inside arrays stay inline.                                         |
| [`expand.empty_inline_tables`](/toml-fmt/reference/configuration-examples/expand-empty-inline-tables/)             | boolean | `false` | Expand empty `{}` inline tables into empty `[name]` headers. Still subject to `collapse.empty_tables`.                                 |
| [`expand.nested_inline_tables`](/toml-fmt/reference/configuration-examples/expand-nested-inline-tables/)           | boolean | `true`  | Recurse nested inline tables while they remain eligible. When `false`, only a root inline table expands.                               |
| [`expand.explicit_inline_tables`](/toml-fmt/reference/configuration-examples/expand-explicit-inline-tables/)       | boolean | `false` | Expand inline tables matched by `expand.tables` while `expand.inline_tables` is `false`.                                               |
| [`collapse.table_depth`](/toml-fmt/reference/configuration-examples/collapse-table-depth/)                         | integer | unset   | Non-negative integer (`>= 0`). Collapse tables deeper than this depth into dotted keys. Must be `>= expand.table_depth` when both set. |
| [`collapse.arrays_of_tables`](/toml-fmt/reference/configuration-examples/collapse-arrays-of-tables/)               | boolean | `false` | Fold `[[...]]` deeper than `collapse.table_depth` into inline-table arrays.                                                            |
| [`collapse.empty_tables`](/toml-fmt/reference/configuration-examples/collapse-empty-tables/)                       | boolean | `true`  | Fold empty leaf tables deeper than `collapse.table_depth` into `name = {}`.                                                            |
| [`collapse.skip_on_max_line_length`](/toml-fmt/reference/configuration-examples/collapse-skip-on-max-line-length/) | boolean | `false` | Keep a header when any collapsed `key = value` entry would exceed `max_line_length` (ignored when `max_line_length = "off"`).          |
| [`collapse.commented_only_tables`](/toml-fmt/reference/configuration-examples/collapse-commented-only-tables/)     | boolean | `false` | Allow collapsing tables that contain only comments.                                                                                    |

Inside `[override."<path-or-glob>"]`, `[override."...".expand]` and
`[override."...".collapse]` also accept:

| Key                                                                              | Type             | Valid values / constraints                                |
| -------------------------------------------------------------------------------- | ---------------- | --------------------------------------------------------- |
| [`expand.tables`](/toml-fmt/reference/configuration-examples/expand-tables/)     | array of strings | Valid TOML key paths always emitted as `[table]` headers. |
| [`collapse.tables`](/toml-fmt/reference/configuration-examples/collapse-tables/) | array of strings | Valid TOML key paths always collapsed into dotted keys.   |

`expand.inline_tables`, `expand.empty_inline_tables`,
`expand.nested_inline_tables`, and `expand.explicit_inline_tables` are accepted
in `[default.expand]`, bare `[expand]`, and `[override."...".expand]`.

`expand.tables` and `collapse.tables` are disallowed in `[default]` and bare
top-level shorthand (exit code `3`).

## Sorting keys

These keys live under `[sort]`, `[default.sort]`, and
`[override."...".sort]`. Bare `[sort]` is shorthand for `[default.sort]`
when `[default]` is absent.

| Key                                                                                          | Type    | Default           | Valid values / constraints                                                                                                                                                                                           |
| -------------------------------------------------------------------------------------------- | ------- | ----------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`sort.keys`](/toml-fmt/reference/configuration-examples/sort-keys/)                         | boolean | `false`           | Sort keys inside tables.                                                                                                                                                                                             |
| [`sort.tables`](/toml-fmt/reference/configuration-examples/sort-tables/)                     | boolean | `false`           | Sort `[table]` and `[[...]]` sections by header name, using `sort.table_keys_order` and `sort.method`.                                                                                                               |
| [`sort.arrays`](/toml-fmt/reference/configuration-examples/sort-arrays/)                     | boolean | `false`           | Sort elements inside arrays.                                                                                                                                                                                         |
| [`sort.inline_tables`](/toml-fmt/reference/configuration-examples/sort-inline-tables/)       | boolean | `false`           | Sort keys inside inline tables.                                                                                                                                                                                      |
| [`sort.method`](/toml-fmt/reference/configuration-examples/sort-method/)                     | string  | `"lexicographic"` | `"lexicographic"`, `"version_sort"`                                                                                                                                                                                  |
| [`sort.table_keys_order`](/toml-fmt/reference/configuration-examples/sort-table-keys-order/) | string  | `"ascending"`     | `"ascending"`, `"descending"`, `"schema"`. Chooses order only; does not enable sorting. `schema` uses built-in Schema Order for `pyproject.toml` and `Cargo.toml`; other names and stdin fall back to `sort.method`. |
| [`sort_keys`](/toml-fmt/reference/configuration-examples/sort-keys/)                         | boolean | `false`           | Deprecated alias for `sort.keys` (warns in 0.3.0).                                                                                                                                                                   |
| [`sort_tables`](/toml-fmt/reference/configuration-examples/sort-tables/)                     | boolean | `false`           | Deprecated alias for `sort.tables` (warns in 0.3.0).                                                                                                                                                                 |
| [`sort_arrays`](/toml-fmt/reference/configuration-examples/sort-arrays/)                     | boolean | `false`           | Deprecated alias for `sort.arrays` (warns in 0.3.0).                                                                                                                                                                 |
| [`sort_inline_tables`](/toml-fmt/reference/configuration-examples/sort-inline-tables/)       | boolean | `false`           | Deprecated alias for `sort.inline_tables` (warns in 0.3.0).                                                                                                                                                          |
| [`sort_method`](/toml-fmt/reference/configuration-examples/sort-method/)                     | string  | `"lexicographic"` | Deprecated alias for `sort.method` (warns in 0.3.0).                                                                                                                                                                 |

In 0.3.0, flat `sort_keys`, `sort_tables`, `sort_arrays`, `sort_inline_tables`,
and `sort_method` still parse in those same tables and warn on stderr. Setting
both a flat key and the matching nested key in one table exits `3`. 0.4.0
rejects leftover flat keys.

## Array-of-Tables Sort Rules (`[[sort.array_of_tables]]`)

Define rules with `[[sort.array_of_tables]]` headers or as an inline-table
array (`sort.array_of_tables = [{ path = "..." }]`), and scope them to files
using `[override."<path-or-glob>"]`. Later matching override rules prepend ahead
of earlier matching overrides and `[default]` rules so the first matching rule
wins.

| Field                                                                               | Required | Type   | Default                | Behavior                                                                                                                                                                                        |
| ----------------------------------------------------------------------------------- | -------- | ------ | ---------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`path`](/toml-fmt/reference/configuration-examples/sort-array-of-tables-path/)     | yes      | string | —                      | JSONPath subset selecting the `[[...]]` array to sort.                                                                                                                                          |
| [`by`](/toml-fmt/reference/configuration-examples/sort-array-of-tables-by/)         | no       | string | `"first_key"`          | `"first_key"` captures each element's first source key before `sort_keys` runs; any other non-empty string selects that key (missing keys fall back to the element's alphabetically first key). |
| [`order`](/toml-fmt/reference/configuration-examples/sort-array-of-tables-order/)   | no       | string | `"ascending"`          | `"ascending"`, `"descending"`                                                                                                                                                                   |
| [`method`](/toml-fmt/reference/configuration-examples/sort-array-of-tables-method/) | no       | string | inherits `sort.method` | `"lexicographic"`, `"version_sort"`                                                                                                                                                             |

`files` is disallowed inside `sort.array_of_tables` (exit code `3`); use
`[override."<path-or-glob>"]` instead.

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

| Key                                                                      | Type   | Default      | Valid values                                                                                 |
| ------------------------------------------------------------------------ | ------ | ------------ | -------------------------------------------------------------------------------------------- |
| [`quote.keys`](/toml-fmt/reference/configuration-examples/quote-keys/)   | string | `"preserve"` | `"preserve"`, `"remove"` (strips quotes from bare-safe ASCII keys matching `[A-Za-z0-9_-]+`) |
| [`quote.style`](/toml-fmt/reference/configuration-examples/quote-style/) | string | `"preserve"` | `"preserve"`, `"double"`, `"single"` (applies to string values and non-bare keys)            |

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
