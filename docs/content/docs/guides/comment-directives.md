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
# toml-fmt: array_tables_order = "ascending", method = "version_sort"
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

## Before/After Examples

Each example shows a small input file (including directives), followed by
the exact output produced by `toml-fmt`.

Unless stated otherwise, run with:

```sh
toml-fmt --config /dev/null -
```

### `sort.array_tables_order`

Document-scoped `sort.array_tables_order` reorders `[[...]]` elements.

Before:

```toml
# toml-fmt: sort.array_tables_order = "ascending"

[[items]]
b = 2

[[items]]
a = 1
```

After:

```toml
# toml-fmt: sort.array_tables_order = "ascending"

[[items]]
a = 1

[[items]]
b = 2
```

### `sort.table_keys_order`

`sort.table_keys_order` sorts keys inside the targeted table. Placement
changes scope across `[[...]]` groups and elements:

#### Directive above the first `[[...]]` element (group scope)

Before:

```toml
# toml-fmt: sort.table_keys_order = "descending"

[[tools]]
alpha = 1
beta = 2

[[tools]]
alpha = 3
beta = 4
```

After:

```toml
# toml-fmt: sort.table_keys_order = "descending"

[[tools]]
beta = 2
alpha = 1

[[tools]]
beta = 4
alpha = 3
```

#### Directive above a later `[[...]]` element (element scope)

Before:

```toml
[[tools]]
alpha = 1
beta = 2

# toml-fmt: sort.table_keys_order = "descending"
[[tools]]
alpha = 3
beta = 4
```

After:

```toml
[[tools]]
alpha = 1
beta = 2

# toml-fmt: sort.table_keys_order = "descending"
[[tools]]
beta = 4
alpha = 3
```

### `sort.method`

`sort.method` changes the key comparison algorithm used by enabled sorting
passes.

Before:

```toml
# toml-fmt: sort.table_keys_order = "ascending", sort.method = "version_sort"

[project]
item10 = 1
item2 = 2
```

After:

```toml
# toml-fmt: sort.table_keys_order = "ascending", sort.method = "version_sort"

[project]
item2 = 2
item10 = 1
```

### `expand.table_depth`

Before:

```toml
# toml-fmt: expand.table_depth = 1

a.b = 1
a.c = 2
```

After:

```toml
# toml-fmt: expand.table_depth = 1

[a]
b = 1
c = 2
```

### `expand.inline_tables`

Before:

```toml
# toml-fmt: expand.table_depth = 2, expand.inline_tables = true

tools.rust = { components = ["clippy", "rustfmt"], mr_boxington = true, version = "1.101.0" }
```

After:

```toml
# toml-fmt: expand.table_depth = 2, expand.inline_tables = true

[tools.rust]
components = ["clippy", "rustfmt"]
mr_boxington = true
version = "1.101.0"
```

### `expand.tables`

Before:

```toml
# toml-fmt: expand.tables = ["a.b"]

a.b.c = 1
```

After:

```toml
# toml-fmt: expand.tables = ["a.b"]

[a.b]
c = 1
```

### `collapse.table_depth`

Before:

```toml
# toml-fmt: collapse.table_depth = 1

[package]
name = "demo"
[package.metadata.docs]
all-features = true
```

After:

```toml
# toml-fmt: collapse.table_depth = 1

[package]
name = "demo"
metadata.docs.all-features = true
```

### `collapse.tables`

Before:

```toml
# toml-fmt: collapse.tables = ["a.b"]

[a.b]
c = 1
```

After:

```toml
# toml-fmt: collapse.tables = ["a.b"]

[a]
b.c = 1
```

### `collapse.arrays_of_tables`

Before:

```toml
# toml-fmt: collapse.table_depth = 1, collapse.arrays_of_tables = true

[[outer]]
name = "outer1"

[[outer.inner]]
id = 1

[[outer.inner]]
id = 2
```

After:

```toml
# toml-fmt: collapse.table_depth = 1, collapse.arrays_of_tables = true

[[outer]]
name = "outer1"
inner = [{ id = 1 }, { id = 2 }]
```

### `collapse.empty_tables`

Before:

```toml
# toml-fmt: collapse.table_depth = 1, collapse.empty_tables = true

[a]

[a.b]
```

After:

```toml
# toml-fmt: collapse.table_depth = 1, collapse.empty_tables = true

[a]
b = {}
```

### `collapse.commented_only_tables`

Before:

```toml
# toml-fmt: collapse.table_depth = 1, collapse.commented_only_tables = true

[a]

[a.b]
# only comment
```

After:

```toml
# toml-fmt: collapse.table_depth = 1, collapse.commented_only_tables = true

[a]
# only comment
b = {}
```

### `collapse.skip_on_max_line_length`

For this example, run with:

```sh
toml-fmt --config /dev/null --max-line-length 20 -
```

Before:

```toml
# toml-fmt: collapse.table_depth = 1, collapse.skip_on_max_line_length = true

[package]
[package.metadata.docs]
all-features = true
```

After:

```toml
# toml-fmt: collapse.table_depth = 1, collapse.skip_on_max_line_length = true

[package]

[package.metadata.docs]
all-features = true
```

### `quote.keys`

This example places `quote.keys` on a specific key (attached node scope).

Before:

```toml
# toml-fmt: quote.keys = "remove"

"alpha" = "hello"
```

After:

```toml
# toml-fmt: quote.keys = "remove"

alpha = "hello"
```

### `quote.style`

Before:

```toml
# toml-fmt: quote.style = "single"

greeting = "hello"
"with space" = "hi"
```

After:

```toml
# toml-fmt: quote.style = "single"


greeting = 'hello'
'with space' = 'hi'
```

### `disable-file`

For these examples, formatting is enabled via CLI:

```sh
toml-fmt --config /dev/null --sort-keys --quote-keys remove --quote-style single -
```

#### `disable-file = ["all"]` (disable everything)

Before:

```toml
# toml-fmt: disable-file = ["all"]

"b" = 2
"a" = 1
```

After:

```toml
# toml-fmt: disable-file = ["all"]

"b" = 2
"a" = 1
```

#### `disable-file = ["all"]` (leading block, no blank line required)

Before:

```toml
# toml-fmt: disable-file = ["all"]
"b"=2
"a"=1
```

After:

```toml
# toml-fmt: disable-file = ["all"]
"b"=2
"a"=1
```

#### `disable-file = []` (disable nothing)

Before:

```toml
# toml-fmt: disable-file = []

"b" = 2
"a" = 1
```

After:

```toml
# toml-fmt: disable-file = []

a = 1
b = 2
```

### `disable`

For these examples, formatting is enabled via CLI:

```sh
toml-fmt --config /dev/null --sort-keys --quote-keys remove --quote-style single -
```

#### `disable = ["all"]` (disable node scope)

Before:

```toml
a = 2
# toml-fmt: disable = ["all"]
"b" = 1
```

After:

```toml
a = 2
# toml-fmt: disable = ["all"]
"b" = 1
```

#### `disable = []` (disable nothing)

Before:

```toml
a = 2
# toml-fmt: disable = []
"b" = 1
```

After:

```toml
a = 2
# toml-fmt: disable = []
b = 1
```

#### `disable = ["all"]` on an `[[...]]` element (element scope, not group scope)

Before:

```toml
[[tools]]
"b" = 2
"a" = 1

# toml-fmt: disable = ["all"]
[[tools]]
"b" = 4
"a" = 3
```

After:

```toml
[[tools]]
a = 1
b = 2

# toml-fmt: disable = ["all"]
[[tools]]
"b" = 4
"a" = 3
```

## Override directives from the CLI

Explicit CLI flags override Comment Directive formatting settings. For example,
`toml-fmt --expand-table-depth 2 --collapse-table-depth 2 file.toml` overrides a
`# toml-fmt: expand.table_depth = 1, collapse.table_depth = 1` directive in
`file.toml`. Options listed in a `disable-file` or `disable` mask are the
exception: CLI flags cannot re-enable them.

See the [Comment Directives reference](/toml-fmt/reference/comment-directives/)
for every supported key and scoping rule.
