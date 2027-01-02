---
description: Index of Before/After examples for every toml-fmt configuration key.
title: Configuration examples
---

Each page shows the config snippet, **Before** input, and **After** output from
the current `toml-fmt` binary. When Markdown cannot store a tab, trailing space,
CRLF line ending, or missing final newline, the page marks or notes that byte.
Open a key from the
[Configuration Reference](/toml-fmt/reference/configuration/).

## `[default]` versus bare shorthand

A config file uses either `[default]` or bare top-level keys. Mixing them exits
`3`.

`[default]` layout:

```toml
[default]
indent_size = 2

[default.sort]
keys = true
```

Bare shorthand for the same settings:

```toml
indent_size = 2

[sort]
keys = true
```

## File Override precedence

`[override."<path-or-glob>"]` layers settings on matching files. Matching
overrides apply in top-to-bottom source order on top of `[default]`. Scalar
keys use later-wins replacement. In config files, `expand.tables` and
`collapse.tables` are valid only inside an override. Stdin never matches an
override.

## Core

- [`toml_version`](/toml-fmt/reference/configuration-examples/toml-version/)
- [`indent_style`](/toml-fmt/reference/configuration-examples/indent-style/)
- [`indent_size`](/toml-fmt/reference/configuration-examples/indent-size/)
- [`tab_width`](/toml-fmt/reference/configuration-examples/tab-width/)
- [`max_line_length`](/toml-fmt/reference/configuration-examples/max-line-length/)
- [`respect_editorconfig`](/toml-fmt/reference/configuration-examples/respect-editorconfig/)
- [`end_of_line`](/toml-fmt/reference/configuration-examples/end-of-line/)
- [`insert_final_newline`](/toml-fmt/reference/configuration-examples/insert-final-newline/)
- [`trim_trailing_whitespace`](/toml-fmt/reference/configuration-examples/trim-trailing-whitespace/)
- [`array_trailing_comma`](/toml-fmt/reference/configuration-examples/array-trailing-comma/)
- [`table_blank_lines`](/toml-fmt/reference/configuration-examples/table-blank-lines/)
- [`allowed_blank_lines`](/toml-fmt/reference/configuration-examples/allowed-blank-lines/)
- [`align_entries`](/toml-fmt/reference/configuration-examples/align-entries/)
- [`align_comments`](/toml-fmt/reference/configuration-examples/align-comments/)
- [`ignore_files`](/toml-fmt/reference/configuration-examples/ignore-files/)

## Table reshaping

- [`expand.table_depth`](/toml-fmt/reference/configuration-examples/expand-table-depth/)
- [`expand.inline_tables`](/toml-fmt/reference/configuration-examples/expand-inline-tables/)
- [`expand.empty_inline_tables`](/toml-fmt/reference/configuration-examples/expand-empty-inline-tables/)
- [`expand.nested_inline_tables`](/toml-fmt/reference/configuration-examples/expand-nested-inline-tables/)
- [`expand.explicit_inline_tables`](/toml-fmt/reference/configuration-examples/expand-explicit-inline-tables/)
- [`collapse.table_depth`](/toml-fmt/reference/configuration-examples/collapse-table-depth/)
- [`collapse.arrays_of_tables`](/toml-fmt/reference/configuration-examples/collapse-arrays-of-tables/)
- [`collapse.empty_tables`](/toml-fmt/reference/configuration-examples/collapse-empty-tables/)
- [`collapse.skip_on_max_line_length`](/toml-fmt/reference/configuration-examples/collapse-skip-on-max-line-length/)
- [`collapse.commented_only_tables`](/toml-fmt/reference/configuration-examples/collapse-commented-only-tables/)
- [`expand.tables`](/toml-fmt/reference/configuration-examples/expand-tables/)
- [`collapse.tables`](/toml-fmt/reference/configuration-examples/collapse-tables/)

## Sorting

- [`sort.keys`](/toml-fmt/reference/configuration-examples/sort-keys/)
- [`sort.tables`](/toml-fmt/reference/configuration-examples/sort-tables/)
- [`sort.arrays`](/toml-fmt/reference/configuration-examples/sort-arrays/)
- [`sort.inline_tables`](/toml-fmt/reference/configuration-examples/sort-inline-tables/)
- [`sort.method`](/toml-fmt/reference/configuration-examples/sort-method/)
- [`sort.table_keys_order`](/toml-fmt/reference/configuration-examples/sort-table-keys-order/)

## Array-of-Tables Sort Rule

- [`path`](/toml-fmt/reference/configuration-examples/sort-array-of-tables-path/)
- [`by`](/toml-fmt/reference/configuration-examples/sort-array-of-tables-by/)
- [`order`](/toml-fmt/reference/configuration-examples/sort-array-of-tables-order/)
- [`method`](/toml-fmt/reference/configuration-examples/sort-array-of-tables-method/)

## Quoting

- [`quote.keys`](/toml-fmt/reference/configuration-examples/quote-keys/)
- [`quote.style`](/toml-fmt/reference/configuration-examples/quote-style/)
