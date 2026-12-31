---
description: Before/After examples for ascending, descending, and Schema Order.
title: sort.table_keys_order examples
---

`sort.table_keys_order` chooses order only. Enable `sort.keys` or `sort.tables` to apply it. `schema` uses Schema Order for `pyproject.toml` and `Cargo.toml`.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `sort.table_keys_order = "ascending"` (default)

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
table_keys_order = "ascending"
```

**Before**

```toml
b = 2
a = 1
```

**After**

```toml
a = 1
b = 2
```

## `sort.table_keys_order = "descending"`

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
table_keys_order = "descending"
```

**Before**

```toml
a = 1
b = 2
```

**After**

```toml
b = 2
a = 1
```

## `sort.table_keys_order = "schema"` on pyproject.toml

Command:

```sh
toml-fmt --config toml-fmt.toml pyproject.toml
```

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
table_keys_order = "schema"
```

**Before**

```toml
[project]
dependencies = ["x"]
name = "demo"
version = "0.1.0"
```

**After**

```toml
[project]
name = "demo"
version = "0.1.0"
dependencies = ["x"]
```
