---
description: Override config-file formatting, sorting, reshaping, and quoting rules for a single file, table, key, or [[...]] block.
title: Use Comment Directives
---

Use Comment Directives when one file or section needs different formatting
than your project's `.config/toml-fmt.toml`.

## Override a whole file

Place `# toml-fmt:` in the leading comment block, separated from the first
TOML content by at least one blank line:

```toml
# toml-fmt: table_depth = 1, sort_method = "version_sort"

[package]
name = "demo"
```

Without a separating blank line, `# toml-fmt:` attaches only to the
immediately following key, table, array, or `[[...]]` header.

Leading `#:` header comments (such as `#:schema`) stay anchored at the top of
the file across sorting and table reshaping.

## Sort a single `[[...]]` array

Place `# toml-fmt:` directly above the **first** element (index `0`) with no
blank line between the directive and the header:

```toml
# toml-fmt: array_tables_order = "ascending", method = "version_sort"
[[tools]]
name = "ruff"

[[tools]]
name = "black"
```

A directive placed directly above a later element (index `> 0`) applies only
to that element, not the whole group.

## Override a table or key

Attach `# toml-fmt:` directly above a table header or key-value entry:

```toml
# toml-fmt: table_keys_order = "descending"
[features]
alpha = []
zeta = []

# toml-fmt: quote.keys = "remove", quote.style = "single"
"greeting" = "hello"
```

## Disable formatting for a file or scope

To skip formatting a generated or hand-aligned file:

```toml
# toml-fmt: disabled = true

a=1
b   =   2
```

When no formatting flags are passed on the CLI, `toml-fmt` returns the file
unchanged after validating TOML syntax (and v1.0.0 rules if requested) and
directive syntax.

To disable config-file rules for one table only:

```toml
# toml-fmt: disabled = true
[raw_data]
"keep_me" = "as-is"
```

## Override directives from the CLI

Explicit CLI flags always beat Comment Directives. For example,
`toml-fmt --table-depth 2 file.toml` overrides a `# toml-fmt: table_depth = 1`
directive in `file.toml`.

See the [Comment Directives reference](/toml-fmt/reference/comment-directives/)
for every supported key and scoping rule.
