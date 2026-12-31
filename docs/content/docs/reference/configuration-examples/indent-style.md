---
description: Before/After examples for indent_style space and tab continuation indent.
title: indent_style examples
---

`indent_style` chooses spaces or tabs for continuation lines in multiline arrays and inline tables.

Every Before/After example pins `respect_editorconfig = false`.

`⇥` marks a tab. The drift check restores those tabs before running `toml-fmt`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `indent_style = "space"` (default)

Config:

```toml
respect_editorconfig = false
indent_style = "space"
```

**Before**

```toml
outer = [
  1,
  2,
]
```

**After**

```toml
outer = [
  1,
  2,
]
```

## `indent_style = "tab"`

Config:

```toml
respect_editorconfig = false
indent_style = "tab"
```

**Before**

```toml
outer = [
  1,
  2,
]
```

**After**

```toml
outer = [
⇥1,
⇥2,
]
```

## Tabs indent nested array elements

Config:

```toml
respect_editorconfig = false
indent_style = "tab"
max_line_length = 24
```

**Before**

```toml
outer = [{ alpha = "one", beta = "two" }]
```

**After**

```toml
outer = [
⇥{
⇥⇥alpha = "one",
⇥⇥beta = "two",
⇥},
]
```
