---
description: Collapse deep table headers into dotted keys or expand dotted keys back into headers with per-table overrides and edge-case controls.
title: Reshape Tables with table_depth
---

This guide shows how to standardize table nesting using `table_depth`,
`expand_tables`, `collapse_tables`, and edge-case flags. For the definition of
Table Depth, see [Core Concepts](/toml-fmt/explanation/concepts/).

## Collapse deep headers to a target depth

Set `table_depth` in `.config/toml-fmt.toml` or pass `--table-depth`:

```toml
table_depth = 1
```

Given:

```toml
[package]
name = "demo"

[package.metadata.docs]
all-features = true
```

`toml-fmt` emits:

```toml
[package]
name = "demo"
metadata.docs.all-features = true
```

## Keep specific tables expanded

Use `expand_tables` to keep chosen paths as explicit `[table]` headers even
when their depth exceeds `table_depth`:

```toml
table_depth = 1
expand_tables = ["package.metadata.docs"]
```

On the CLI, pass repeatable flags or comma-separated paths:

```sh
toml-fmt --table-depth 1 --expand-tables package.metadata.docs Cargo.toml
toml-fmt --table-depth 1 --expand-tables "a.b,\"c,d\"" config.toml
```

Commas inside quoted key segments stay part of the key name.

## Force specific tables to collapse

Use `collapse_tables` to collapse selected paths into dotted keys even when
they are at or within `table_depth`:

```toml
table_depth = 2
collapse_tables = ["server.tls"]
```

If both `expand_tables` and `collapse_tables` match at the same depth inside
the same layer (CLI, Comment Directive, or config), `collapse_tables` wins. A
deeper match always beats a shallower ancestor.

## Control edge cases

Configure the four edge-case options in `.config/toml-fmt.toml` or on the CLI:

```toml
table_depth = 1
collapse_arrays_of_tables = false   # keep [[...]] instead of inline-table arrays
collapse_empty_tables = true        # fold empty leaf tables into name = {}
skip_collapse_on_line_width = true  # keep header if a collapsed key = value entry exceeds max_line_length
collapse_commented_only_tables = false
```

- Set `collapse_empty_tables = false` to preserve empty `[section]` headers.
- Set `skip_collapse_on_line_width = true` when deeply nested dotted keys
  would become harder to read past `max_line_length`.
- Set `collapse_commented_only_tables = true` only if you want comment-only
  tables folded into their parent table.
- Set `collapse_arrays_of_tables = true` to fold `[[...]]` blocks deeper than
  `table_depth` into inline-table arrays.

## See also

- [Table reshaping keys reference](/toml-fmt/reference/configuration/#table-reshaping-keys)
- [Override reshaping per file with Comment Directives](/toml-fmt/guides/comment-directives/)
