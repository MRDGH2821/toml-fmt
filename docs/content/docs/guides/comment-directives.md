---
description: Override config-file formatting, sorting, reshaping, and quoting rules for a single file, table, key, or [[...]] block.
title: Use Comment Directives
---

Use Comment Directives when one file or section needs different formatting
than your project's `.config/toml-fmt.toml`. For Before/After examples of every
Comment Directive and Disable Mask, see
[Comment Directive examples](/toml-fmt/reference/comment-directive-examples/).

## Override a whole file

Place `# toml-fmt:` in the leading comment block, separated from the first
TOML content by at least one blank line:

```toml
# toml-fmt: expand.table_depth = 1, collapse.table_depth = 1, expand.inline_tables = true, sort.method = "version_sort"

[package]
name = "demo"
```

Without a separating blank line, an ordinary `# toml-fmt:` formatting directive
attaches only to the immediately following key, table, array, or `[[...]]`
header. `disable-file` is document-level only and applies to the whole file
anywhere in the leading comment block before the first TOML content token (no
separating blank line required). `disable` is node-level only and must appear
directly above a node with no separating blank line.

Leading `#:` header comments (such as `#:schema`) stay anchored at the top of
the file across sorting and table reshaping.

## Sort a single `[[...]]` array

Place an ordinary formatting `# toml-fmt:` directive directly above the
**first** element (index `0`) with no blank line between the directive and the
header:

```toml
# toml-fmt: sort.array_tables_order = "ascending", method = "version_sort"
[[tools]]
name = "ruff"

[[tools]]
name = "black"
```

An ordinary formatting directive placed directly above a later element
(index `> 0`) applies only to that element, not the whole group.
`disable` never applies to the group: above any `[[...]]` element it
covers only that element.

An element with an element-scoped directive stays in its original position
while Array-of-Tables Sort Rules reorder the other elements. This keeps the
directive attached to its element across runs.

## Override a table or key

Attach an ordinary `# toml-fmt:` formatting directive directly above a table
header or key-value entry:

```toml
# toml-fmt: sort.table_keys_order = "descending"
[features]
alpha = []
zeta = []

# toml-fmt: quote.keys = "remove", quote.style = "single"
"greeting" = "hello"
```

## Disable formatting for a file or scope

To skip all formatting for a generated or hand-aligned file:

```toml
# toml-fmt: disable-file = ["all"]

a=1
b   =   2
```

`toml-fmt` returns the file unchanged after validating TOML syntax (and v1.0.0
rules if requested) and directive syntax. CLI formatting flags do not override
the Disable Mask.

To disable only selected formatter options for a file:

```toml
# toml-fmt: disable-file = ["sort.keys", "quote.style"]

z = 1
a = 2
```

To disable formatting for one table or element only, place
`disable` directly above it:

```toml
# toml-fmt: disable = ["all"]
[raw_data]
"keep_me" = "as-is"
```

Above a `[table]`, `disable` covers the whole table subtree. Above a
`[[...]]` element, it covers only that element, not the rest of the group. Use
`all` to disable every node-scoped option, or list individual option names.
File-level options such as line endings, final newlines, and trimming remain
controlled by `disable-file`.

## Override directives from the CLI

Explicit CLI flags override Comment Directive formatting settings. For example,
`toml-fmt --expand-table-depth 2 --collapse-table-depth 2 file.toml` overrides a
`# toml-fmt: expand.table_depth = 1, collapse.table_depth = 1` directive in
`file.toml`. Options listed in a `disable-file` or `disable` mask are the
exception: CLI flags cannot re-enable them.

See the [Comment Directives reference](/toml-fmt/reference/comment-directives/)
for every supported key and scoping rule.
