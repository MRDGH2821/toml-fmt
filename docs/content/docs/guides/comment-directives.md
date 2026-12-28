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

Without a separating blank line, an ordinary `# toml-fmt:` formatting directive
attaches only to the immediately following key, table, array, or `[[...]]`
header. `disable` is document-level only and is rejected directly above a node.
`disable-next-node` is node-level only and must appear directly above a node
with no separating blank line.

Leading `#:` header comments (such as `#:schema`) stay anchored at the top of
the file across key and table sorting and table reshaping. Separate a leading
`#:` comment from the first `[[...]]` header with a blank line to keep it
anchored when Array-of-Tables Sort Rules reorder that group.

## Sort a single `[[...]]` array

Place an ordinary formatting `# toml-fmt:` directive directly above the
**first** element (index `0`) with no blank line between the directive and the
header:

```toml
# toml-fmt: array_tables_order = "ascending", method = "version_sort"
[[tools]]
name = "ruff"

[[tools]]
name = "black"
```

An ordinary formatting directive placed directly above a later element
(index `> 0`) applies only to that element, not the whole group.
`disable-next-node` never applies to the group: above any `[[...]]` element it
covers only that element.

Element-scoped directive comments stay in their original position when
Array-of-Tables Sort Rules reorder a group, so an element-level directive can
end up above a different element on a later run. Avoid element-level directives
in groups that are reordered.

## Override a table or key

Attach an ordinary `# toml-fmt:` formatting directive directly above a table
header or key-value entry:

```toml
# toml-fmt: table_keys_order = "descending"
[features]
alpha = []
zeta = []

# toml-fmt: quote.keys = "remove", quote.style = "single"
"greeting" = "hello"
```

## Disable formatting for a file or scope

To skip all formatting for a generated or hand-aligned file:

```toml
# toml-fmt: disable = ["all"]

a=1
b   =   2
```

`toml-fmt` returns the file unchanged after validating TOML syntax (and v1.0.0
rules if requested) and directive syntax. CLI formatting flags do not override
the Disable Mask.

To disable only selected formatter options for a file:

```toml
# toml-fmt: disable = ["sort_keys", "quote.style"]

z = 1
a = 2
```

To disable formatting for one table or element only, place
`disable-next-node` directly above it:

```toml
# toml-fmt: disable-next-node = ["all"]
[raw_data]
"keep_me" = "as-is"
```

Above a `[table]`, `disable-next-node` covers the whole table subtree. Above a
`[[...]]` element, it covers only that element, not the rest of the group. Use
`all` to disable every node-scoped option, or list individual option names.
File-level options such as line endings, final newlines, and trimming remain
controlled by document-level `disable`.

## Override directives from the CLI

Explicit CLI flags override Comment Directive formatting settings. For example,
`toml-fmt --table-depth 2 file.toml` overrides a `# toml-fmt: table_depth = 1`
directive in `file.toml`. Options listed in a `disable` or `disable-next-node`
mask are the exception: CLI flags cannot re-enable them.

See the [Comment Directives reference](/toml-fmt/reference/comment-directives/)
for every supported key and scoping rule.
