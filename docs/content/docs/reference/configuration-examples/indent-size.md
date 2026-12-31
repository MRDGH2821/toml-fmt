---
description: Before/After examples for indent_size default, a wider indent, the minimum width, and tab.
title: indent_size examples
---

`indent_size` sets the continuation indent width. `"tab"` uses `tab_width`.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `indent_size = 2` (default)

Config:

```toml
respect_editorconfig = false
indent_size = 2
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

## `indent_size = 4`

Config:

```toml
respect_editorconfig = false
indent_size = 4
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

## `indent_size = 1` boundary

Config:

```toml
respect_editorconfig = false
indent_size = 1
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

## `indent_size = "tab"` with `tab_width = 4`

Config:

```toml
respect_editorconfig = false
indent_size = "tab"
tab_width = 4
```

**Before**

```toml
outer = [
  1,
]
```

**After**

```toml
outer = [
    1,
]
```
