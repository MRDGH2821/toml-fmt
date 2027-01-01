---
description: Collapse deep table headers into dotted keys or expand dotted keys back into headers with preserve bands, per-table overrides, and edge-case controls.
title: Reshape Tables with expand and collapse
---

This guide shows how to standardize Table Depth using `[expand]`,
`[collapse]`, `expand.tables`, `collapse.tables`, and edge-case flags. For the
definition of Table Depth, see [Core Concepts](/toml-fmt/explanation/concepts/).

## Collapse deep headers to a target depth

Set `collapse.table_depth` in `.config/toml-fmt.toml` or pass
`--collapse-table-depth`:

```toml
[collapse]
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

Set `expand.table_depth` on its own for expand-only mode, or set both with
`expand.table_depth < collapse.table_depth` to leave a preserve band unchanged:

```toml
[expand]
table_depth = 1

[collapse]
table_depth = 2
```

## Keep specific tables expanded

Use `expand.tables` inside `[override."<path-or-glob>"]` to keep chosen paths
as explicit `[table]` headers even when their depth exceeds
`collapse.table_depth`:

```toml
[collapse]
table_depth = 1

[override."Cargo.toml".expand]
tables = ["package.metadata.docs"]
```

On the CLI, pass repeatable flags or comma-separated paths:

```sh
toml-fmt --collapse-table-depth 1 --expand-tables package.metadata.docs Cargo.toml
toml-fmt --collapse-table-depth 1 --expand-tables "a.b,\"c,d\"" config.toml
```

Commas inside quoted key segments stay part of the key name.

## Force specific tables to collapse

Use `collapse.tables` inside `[override."<path-or-glob>"]` to collapse selected
paths into dotted keys even when they are at or within `expand.table_depth`:

```toml
[expand]
table_depth = 2

[collapse]
table_depth = 2

[override."*.toml".collapse]
tables = ["server.tls"]
```

If both `expand.tables` and `collapse.tables` match at the same depth inside
the same override block (or CLI / Comment Directive layer), `collapse.tables`
wins. A deeper match always beats a shallower ancestor, and across matching
overrides or config layers, later overrides / higher layers break exact
same-path ties.

## Expand inline tables

Inline tables stay inline unless you opt in. Set `expand.inline_tables = true`
together with `expand.table_depth` or an `expand.tables` path:

```toml
[expand]
table_depth = 2
inline_tables = true
```

Given:

```toml
[tools]
rust = { components = ["clippy", "rustfmt"], mr_boxington = true, version = "1.101.0" }
```

`toml-fmt` emits `[tools.rust]`. Inline tables inside arrays stay inline.
Expanded headers move after any remaining direct keys in the parent table.

- `expand.empty_inline_tables` (default `false`) expands `{}` into an empty
  `[name]` header. An empty header deeper than `collapse.table_depth` still
  folds back to `{}` when `collapse.empty_tables` is true.
- `expand.nested_inline_tables` (default `true`) recurses nested inline tables
  while they stay eligible. When `false`, a root inline table such as
  `a = { b = { c = 1 } }` becomes `[a]` with `b` left inline. An inline table
  that already sits under a `[table]` header stays inline unless `expand.tables`
  selects it, so that outer-only result stays stable on the next format.
- `expand.explicit_inline_tables` (default `false`) lets an `expand.tables`
  path expand an inline table while `expand.inline_tables` is `false`.

`# toml-fmt: expand.inline_tables = true` is a soft Comment Directive.
`--expand-inline-tables` overrides it. Listing `expand.inline_tables` in
`disable-file` or `disable` beats the CLI flag. The other three inline-table
booleans are Disable Mask names only.

## Control edge cases

Configure the four edge-case options under `[collapse]` in
`.config/toml-fmt.toml` or on the CLI:

```toml
[collapse]
table_depth = 1
arrays_of_tables = false         # keep [[...]] instead of inline-table arrays
empty_tables = true              # fold empty leaf tables into name = {}
skip_on_max_line_length = true   # keep header if a collapsed key = value entry exceeds max_line_length
commented_only_tables = false
```

- Set `collapse.empty_tables = false` to preserve empty `[section]` headers.
- Set `collapse.skip_on_max_line_length = true` when deeply nested dotted keys
  would become harder to read past `max_line_length`.
- Set `collapse.commented_only_tables = true` only if you want comment-only
  tables folded into their parent table.
- Set `collapse.arrays_of_tables = true` to fold `[[...]]` blocks deeper than
  `collapse.table_depth` into inline-table arrays.

## See also

- [Table reshaping keys reference](/toml-fmt/reference/configuration/#table-reshaping-keys)
- [Table reshaping examples](/toml-fmt/reference/configuration-examples/collapse-table-depth/)
- [Override reshaping per file with Comment Directives](/toml-fmt/guides/comment-directives/)
