---
description: Before/After examples for expand.inline_tables false and true.
title: expand.inline_tables examples
---

`expand.inline_tables` expands eligible inline tables when a depth or path makes them eligible.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `expand.inline_tables = false` (default)

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 2
inline_tables = false
```

**Before**

```toml
[tools]
rust = { version = "1.0", edition = "2021" }
```

**After**

```toml
[tools]
rust = { version = "1.0", edition = "2021" }
```

## `expand.inline_tables = true`

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 2
inline_tables = true
```

**Before**

```toml
[tools]
rust = { version = "1.0", edition = "2021" }
```

**After**

```toml
[tools.rust]
version = "1.0"
edition = "2021"
```
