---
description: Before/After examples for ascending, descending, and Schema Order.
title: sort.table_keys_order examples
---

In config files, `sort.table_keys_order` chooses order only (enable `sort.keys` or `sort.tables` to apply it); as a Comment Directive it also enables sorting for that scope. `schema` uses Schema Order for `pyproject.toml` and `Cargo.toml`.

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

## Comment Directive: document scope

See the [Comment Directives Reference](/toml-fmt/reference/comment-directives/). Deprecated alias `table_keys_order` still works in 0.3.0 with a warning.

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
table_keys_order = "ascending"
```

**Before**

```toml
# toml-fmt: sort.table_keys_order = "descending"

a = 1
b = 2
```

**After**

```toml
# toml-fmt: sort.table_keys_order = "descending"

b = 2
a = 1
```

## Comment Directive: node scope above `[table]`

Place the directive directly above the `[table]` header with no blank line.

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
table_keys_order = "ascending"
```

**Before**

```toml
[first]
b = 2
a = 1

# toml-fmt: sort.table_keys_order = "descending"
[second]
a = 1
b = 2
```

**After**

```toml
[first]
a = 1
b = 2

# toml-fmt: sort.table_keys_order = "descending"
[second]
b = 2
a = 1
```

## Comment Directive: Schema Order on pyproject.toml

Command:

```sh
toml-fmt --config toml-fmt.toml pyproject.toml
```

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
table_keys_order = "ascending"
```

**Before**

```toml
# toml-fmt: sort.table_keys_order = "schema"
[project]
dependencies = ["x"]
name = "demo"
version = "0.1.0"
```

**After**

```toml
# toml-fmt: sort.table_keys_order = "schema"
[project]
name = "demo"
version = "0.1.0"
dependencies = ["x"]
```
