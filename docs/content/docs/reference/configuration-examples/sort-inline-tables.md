---
description: Before/After examples for sort.inline_tables false and true.
title: sort.inline_tables examples
---

`sort.inline_tables` sorts keys inside inline tables. Deprecated alias: `sort_inline_tables`.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `sort.inline_tables = false` (default)

Config:

```toml
respect_editorconfig = false
[sort]
inline_tables = false
```

**Before**

```toml
t = { b = 1, a = 2 }
```

**After**

```toml
t = { b = 1, a = 2 }
```

## `sort.inline_tables = true`

Config:

```toml
respect_editorconfig = false
[sort]
inline_tables = true
```

**Before**

```toml
t = { b = 1, a = 2 }
```

**After**

```toml
t = { a = 2, b = 1 }
```
