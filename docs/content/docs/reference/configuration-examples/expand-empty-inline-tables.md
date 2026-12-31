---
description: Before/After examples for expand.empty_inline_tables false and true.
title: expand.empty_inline_tables examples
---

`expand.empty_inline_tables` expands `{}` into an empty `[name]` header. Empty headers still follow `collapse.empty_tables`.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `expand.empty_inline_tables = false` (default)

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 2
inline_tables = true
empty_inline_tables = false
[collapse]
empty_tables = false
```

**Before**

```toml
[tools]
rust = {}
```

**After**

```toml
[tools]
rust = {}
```

## `expand.empty_inline_tables = true`

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 2
inline_tables = true
empty_inline_tables = true
[collapse]
empty_tables = false
```

**Before**

```toml
[tools]
rust = {}
```

**After**

```toml
[tools.rust]
```
