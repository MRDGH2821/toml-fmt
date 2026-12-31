---
description: Before/After examples for collapse.arrays_of_tables false and true.
title: collapse.arrays_of_tables examples
---

`collapse.arrays_of_tables` folds `[[...]]` deeper than `collapse.table_depth` into inline-table arrays.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `collapse.arrays_of_tables = false` (default)

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
arrays_of_tables = false
```

**Before**

```toml
[package]
name = "demo"

[[package.authors]]
name = "Ada"
```

**After**

```toml
[package]
name = "demo"

[[package.authors]]
name = "Ada"
```

## `collapse.arrays_of_tables = true`

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
arrays_of_tables = true
```

**Before**

```toml
[package]
name = "demo"

[[package.authors]]
name = "Ada"
```

**After**

```toml
[package]
name = "demo"
authors = [{ name = "Ada" }]
```
