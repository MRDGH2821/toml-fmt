---
description: Before/After examples for tab_width with indent_size tab and space indentation.
title: tab_width examples
---

`tab_width` is the visual column width of a tab. When `indent_size = "tab"` and `indent_style = "space"`, continuation indent uses `tab_width` spaces.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `tab_width = 2` (default) with `indent_size = "tab"`

Config:

```toml
respect_editorconfig = false
indent_size = "tab"
tab_width = 2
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

## `tab_width = 4` with `indent_size = "tab"`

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

## `tab_width = 1` boundary with `indent_size = "tab"`

Config:

```toml
respect_editorconfig = false
indent_size = "tab"
tab_width = 1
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
