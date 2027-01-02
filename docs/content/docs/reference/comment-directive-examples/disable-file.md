---
description: Before/After examples for document-level disable-file Disable Masks.
title: disable-file examples
---

`disable-file` applies a document-level Disable Mask from the leading comment
block. See the
[Comment Directives Reference](/toml-fmt/reference/comment-directives/).

Every Before/After example pins `respect_editorconfig = false`.

`␠` marks a trailing space. The drift check restores those spaces before running `toml-fmt`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## Comment Directive: `disable-file = ["all"]`

`all` disables every formatter option and leaves the file unchanged after TOML parsing, `v1.0.0` validation (when enabled), and Comment Directive validation.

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
# toml-fmt: disable-file = ["all"]

z   =   'one'
a = 'two'
```

**After**

```toml
# toml-fmt: disable-file = ["all"]

z   =   'one'
a = 'two'
```

## Comment Directive: `disable-file = []`

An empty array disables nothing, so the enabled config runs.

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
```

**Before**

```toml
# toml-fmt: disable-file = []

b = 2
a = 1
```

**After**

```toml
# toml-fmt: disable-file = []

a = 1
b = 2
```

## Comment Directive: partial Disable Mask

Only listed options are skipped; other enabled options still run.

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
# toml-fmt: disable-file = ["sort.keys"]

z = 'one'
a = 'two'
```

**After**

```toml
# toml-fmt: disable-file = ["sort.keys"]

z = "one"
a = "two"
```

## Comment Directive: file-only `trim_trailing_whitespace`

File-only options (`end_of_line`, `insert_final_newline`, and
`trim_trailing_whitespace`) are valid in `disable-file` and rejected in
node-level `disable`.

Config:

```toml
respect_editorconfig = false
trim_trailing_whitespace = true
```

**Before**

```toml
# toml-fmt: disable-file = ["trim_trailing_whitespace"]

a = 1␠␠␠
b = 2
```

**After**

```toml
# toml-fmt: disable-file = ["trim_trailing_whitespace"]

a = 1␠␠␠
b = 2
```

## Comment Directive: CLI cannot re-enable a Disable Mask

Explicit CLI flags cannot re-enable an option listed in a Disable Mask.

Invocation:

```sh
toml-fmt --config toml-fmt.toml --sort-keys example.toml
```

Config:

```toml
respect_editorconfig = false
[sort]
keys = false
```

**Before**

```toml
# toml-fmt: disable-file = ["sort.keys"]

b = 2
a = 1
```

**After**

```toml
# toml-fmt: disable-file = ["sort.keys"]

b = 2
a = 1
```
