---
description: Sort keys, tables, arrays, inline tables, and targeted [[...]] arrays, and normalize key or string quotes safely.
title: Sort and Normalize Quotes
---

This guide covers general sorting toggles, `version_sort`, Array-of-Tables
Sort Rules, and `[quote]` options.

## Enable general sorting

Turn on only the sorting passes you want in `.config/toml-fmt.toml`:

```toml
[sort]
keys = true
tables = true
arrays = true
inline_tables = true
method = "version_sort" # or "lexicographic" (default)
table_keys_order = "schema" # optional; pyproject.toml and Cargo.toml
```

`table_keys_order = "schema"` uses Schema Order for files named
`pyproject.toml` or `Cargo.toml`. Other files and stdin fall back to
`sort.method`. Schema Order does not turn sorting on by itself.

Use `version_sort` when sorting identifiers with numbers, version operators,
or `_`/`-` separators (for example, `item2` before `item10`). See
[`version_sort` vs `lexicographic`](/toml-fmt/explanation/concepts/#version_sort-vs-lexicographic)
for exact chunk ordering.

On the CLI:

```sh
toml-fmt --sort-keys --sort-method version_sort config.toml
```

## Sort specific `[[...]]` arrays

Add one or more `[[sort.array_of_tables]]` Array-of-Tables Sort Rules to
`.config/toml-fmt.toml`, scoped to files with `[override."<path-or-glob>"]`:

```toml
[[override."Cargo.toml".sort.array_of_tables]]
path = "$.dependencies"
by = "first_key"       # default; or an explicit key name
order = "ascending"    # default; or "descending"
method = "version_sort" # optional; inherits sort.method
```

Key behaviors:

- Patterns in `[override."<path-or-glob>"]` containing `/` resolve relative to
  the repository root when placed in `.config/toml-fmt.toml` (or the config
  file's directory otherwise). Patterns without `/` match the basename.
- Rules in `[default]` (or bare top-level `[[sort.array_of_tables]]`) match all
  files, including stdin.
- Later matching override rules prepend ahead of earlier matching overrides and
  `[default]` rules so the first matching rule wins.
- `by = "first_key"` records each element's first key as written in source
  before `sort_keys` runs.
- If an explicit `by` key is missing from an element, `toml-fmt` falls back to
  that element's alphabetically first key.
- Elements whose selected sort value is not a scalar, or that have no selected
  value (such as empty tables), stay at the end in source order.
- Elements with an element-scoped Comment Directive stay fixed while other
  elements sort around them.

See the [JSONPath subset](/toml-fmt/reference/configuration/#jsonpath-subset)
for supported `path` segments (`$`, `.name`, `['name']`, `[*]`, `.*`).

## Remove redundant quotes from keys

Strip quotes from bare-safe ASCII keys matching `[A-Za-z0-9_-]+`:

```toml
[quote]
keys = "remove"
```

Or on the CLI:

```sh
toml-fmt --quote-keys remove config.toml
```

Keys containing spaces, dots, or non-ASCII characters remain quoted. String
values are never unquoted.

## Normalize quote style

Convert string values and non-bare quoted keys to double quotes or single
quotes:

```toml
[quote]
keys = "remove"
style = "double" # "preserve" (default), "double", or "single"
```

When `quote.style = "single"`, a single-line basic string stays double-quoted if
it contains `'` or a control character. A multiline basic string stays
double-quoted if it contains `'''`, ends in `'`, contains a control character
other than `\n`, or has a line-ending backslash in the source.

## See also

- [Sorting keys reference](/toml-fmt/reference/configuration/#sorting-keys)
- [Quoting examples](/toml-fmt/reference/configuration-examples/quote-keys/)
