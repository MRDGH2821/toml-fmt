---
description: Before/After examples for node-level disable Disable Masks and barriers.
title: disable examples
---

`disable` applies a node-level Disable Mask to the immediately following key,
`[table]`, or `[[...]]` element. File-only options (`end_of_line`,
`insert_final_newline`, and `trim_trailing_whitespace`) are rejected in
node-level `disable`; use
[`disable-file`](/toml-fmt/reference/comment-directive-examples/disable-file/)
for those. See the
[Comment Directives Reference](/toml-fmt/reference/comment-directives/).

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## Comment Directive: `disable = ["all"]` on a table

`all` disables every node-scoped option on `[raw]` while `[enabled]` formats
normally.

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
[quote]
style = "double"
```

**Before**

```toml
[enabled]
b = 'two'
a = 'one'

# toml-fmt: disable = ["all"]
[raw]
b   =   'two'
a = 'one'
```

**After**

```toml
[enabled]
a = "one"
b = "two"

# toml-fmt: disable = ["all"]
[raw]
b   =   'two'
a = 'one'
```

## Comment Directive: `disable = []`

An empty array disables nothing, so the enabled config runs on the attached
table.

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
```

**Before**

```toml
# toml-fmt: disable = []
[items]
b = 2
a = 1
```

**After**

```toml
# toml-fmt: disable = []
[items]
a = 1
b = 2
```

## Comment Directive: partial Disable Mask

`quote.style` is skipped on `[items]`, while `sort.keys` still sorts the table.

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
[quote]
style = "double"
```

**Before**

```toml
# toml-fmt: disable = ["quote.style"]
[items]
b = 'two'
a = 'one'
```

**After**

```toml
# toml-fmt: disable = ["quote.style"]
[items]
a = 'one'
b = 'two'
```

## Comment Directive: disabled entry acts as a barrier

An entry with `sort.keys` disabled keeps its original slot as a barrier while
enabled sibling keys sort around it.

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
```

**Before**

```toml
c = 3
# toml-fmt: disable = ["sort.keys"]
z = 9
b = 2
a = 1
```

**After**

```toml
a = 1
# toml-fmt: disable = ["sort.keys"]
z = 9
b = 2
c = 3
```
