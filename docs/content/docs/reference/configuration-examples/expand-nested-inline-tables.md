---
description: Before/After examples for expand.nested_inline_tables true and false.
title: expand.nested_inline_tables examples
---

`expand.nested_inline_tables` recurses nested inline tables while they remain eligible.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `expand.nested_inline_tables = true` (default)

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 3
inline_tables = true
nested_inline_tables = true
```

**Before**

```toml
a = { b = { c = 1 } }
```

**After**

```toml
[a]

[a.b]
c = 1
```

## `expand.nested_inline_tables = false`

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 3
inline_tables = true
nested_inline_tables = false
```

**Before**

```toml
a = { b = { c = 1 } }
```

**After**

```toml
[a]
b = { c = 1 }
```
