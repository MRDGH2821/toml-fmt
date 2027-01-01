---
description: Before/After examples for collapse.empty_tables true and false.
title: collapse.empty_tables examples
---

`collapse.empty_tables` folds empty leaf tables deeper than `collapse.table_depth` into `name = {}`.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `collapse.empty_tables = true` (default)

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
empty_tables = true
```

**Before**

```toml
[package]
name = "demo"

[package.metadata]
```

**After**

```toml
[package]
name = "demo"
metadata = {}
```

## `collapse.empty_tables = false`

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
empty_tables = false
```

**Before**

```toml
[package]
name = "demo"

[package.metadata]
```

**After**

```toml
[package]
name = "demo"

[package.metadata]
```
