---
description: Mental models for Table Depth, Table Collapse and Table Expansion, config precedence, version_sort, cross-type ordering, TOML v1.0.0 vs v1.1.0, and pass order.
title: Core Concepts
---

## Table Depth

**Table Depth** counts the key segments in a table path starting from the
document root:

| TOML structure       | Table Depth |
| -------------------- | ----------- |
| Document root keys   | `0`         |
| `[server]`           | `1`         |
| `[server.tls]`       | `2`         |
| `[server.tls.certs]` | `3`         |

When both `expand.table_depth` and `collapse.table_depth` are unset and no
`expand.tables` or `collapse.tables` path overrides apply, `toml-fmt`
preserves the existing header and dotted-key shape of the input.

## Table Collapse and Table Expansion

When you set `expand.table_depth` and/or `collapse.table_depth`
(`expand.table_depth <= collapse.table_depth` when both are set):

- **Table Collapse** converts eligible `[table]` headers whose Table Depth
  exceeds `collapse.table_depth` into dotted keys inside their nearest ancestor
  table at or within that depth. Child tables under repeated `[[...]]`
  elements, and parents that still contain child tables, remain explicit
  headers.
- **Table Expansion** converts dotted keys whose path depth is at or within
  `expand.table_depth` back into explicit `[table]` headers. When
  `expand.inline_tables` is true, eligible inline tables expand the same way.
- When `expand.table_depth < collapse.table_depth`, depths between them are
  preserved as written.

For example, with `[collapse] table_depth = 1`:

```toml
# Input
[server.tls]
enabled = true

# Output
[server]
tls.enabled = true
```

Path overrides (`expand.tables` and `collapse.tables`) adjust individual
subtrees within `[override."<path-or-glob>"]`, Comment Directives, and CLI
flags. Deepest matching ancestor wins; across matching overrides and config
layers, lists concatenate and later overrides / higher layers win exact
same-path ties, while within a single block `collapse.tables` wins ties.

## Configuration precedence

Settings resolve from lowest to highest precedence:

1. Built-in defaults
2. XDG user config (`$XDG_CONFIG_HOME/toml-fmt/config.toml`, or
   `$HOME/.config/toml-fmt/config.toml`)
3. `.editorconfig` (walking upward until `root = true`)
4. Project config (`.config/toml-fmt.toml` preferred, then `toml-fmt.toml`)
5. Comment Directives (`# toml-fmt:`)
6. Explicit CLI flags

When `--config <PATH>` is passed, steps 2 and 4 are skipped, while
`.editorconfig` (step 3) still runs below the explicit file.

Explicit CLI flags track only flags you actually passed. Leaving a flag off
the command line lets Comment Directives override config files, while passing a
CLI flag explicitly (such as `--collapse-table-depth 1`) overrides a directive. Options
listed in a **Disable Mask** (`disable-file` or `disable`) are the
exception: CLI flags cannot re-enable them.

## Formatting pass order

For each input, `toml-fmt` runs these passes in order:

1. Parse TOML (normalizing CRLF to LF internally).
2. Validate strict TOML v1.0.0 rules when `toml_version = "v1.0.0"`.
3. Parse and validate Comment Directives. Return input unchanged if
   document-level `# toml-fmt: disable-file = ["all"]` is present, regardless of
   CLI flags. Otherwise, disabled options are skipped by each later pass for
   their scope; masks on tables, entries, and array-of-tables elements inherit
   by union.
4. Normalize key and string quotes (`quote.keys`, `quote.style`).
5. Capture sort keys and apply Array-of-Tables Sort Rules (before `sort_keys`
   changes which key appears first in a block).
6. Reshape tables (Table Collapse and Table Expansion).
7. Sort keys, tables, arrays, and inline tables.
8. Format spacing, indentation, trailing commas, line width, and alignment.
9. Trim trailing whitespace outside multiline strings (when enabled via
   `.editorconfig`, `toml-fmt.toml`, or `--trim-trailing-whitespace` and not
   disabled by a `disable-file` mask), apply final newline policy, and emit
   the resolved line ending.

## `version_sort` vs `lexicographic`

By default, `sort.method = "lexicographic"` compares strings in case-sensitive
Unicode code-point order (`"item10"` before `"item2"`).

Setting `sort.method = "version_sort"` uses the `tombi` / Rust Style Guide
chunk comparison:

1. Version operators (`===`, `>=`, `<=`, `==`, `!=`, `~=`, `~>`, `>`, `<`,
   `=`, `^`, `~`) compare lexicographically ahead of all other chunks.
2. Separators (`_` and `-`) compare equal to each other and ahead of
   alphanumerics.
3. Numeric chunks compare by arbitrary-precision integer value (no overflow).
   Leading-zero count breaks ties at the very end, with more leading zeros
   sorting earlier.
4. Text chunks compare in case-sensitive Unicode order.
5. Shorter prefixes sort earlier.

## Cross-type ordering

When `sort_arrays` sorts arrays that mix value types, `toml-fmt` applies a
deterministic, transitive order:

1. Boolean (`false` < `true`)
2. Number (`Integer` and `Float` compared numerically, `NaN` last)
3. Datetime (by kind: Local Date < Local Date-Time < Offset Date-Time < Local
   Time; values of the same kind compare chronologically across space/`T`
   delimiters, and timezone offsets compare as UTC)
4. String
5. Array
6. Inline table

Array-of-Tables Sort Rules compare scalar selected values using ranks 1 through 4. Elements whose selected value is an array or inline table, or that have no
scalar selected value, trail in source order.

## TOML v1.1.0 vs v1.0.0

`toml-fmt` targets TOML v1.1.0 by default. Setting `--toml-version v1.0.0` or
`toml_version = "v1.0.0"` rejects v1.1.0-only constructs:

- Multiline inline tables
- Trailing commas in inline tables
- `\e` and `\xHH` escape sequences
- Times without seconds (for example, `12:30`)

See the [CLI reference](/toml-fmt/reference/cli/) and
[Configuration reference](/toml-fmt/reference/configuration/) for exact flag
and key names.
