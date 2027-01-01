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

## Comment Directive: document scope

See the [Comment Directives Reference](/toml-fmt/reference/comment-directives/).

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
empty_tables = true
```

**Before**

```toml
# toml-fmt: collapse.empty_tables = false

[package]
name = "demo"

[package.metadata]
```

**After**

```toml
# toml-fmt: collapse.empty_tables = false

[package]
name = "demo"

[package.metadata]
```

## Comment Directive: node scope

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
empty_tables = true
```

**Before**

```toml
[first]
name = "a"

[first.metadata]

# toml-fmt: collapse.empty_tables = false
[second]
name = "b"

[second.metadata]
```

**After**

```toml
[first]
name = "a"
metadata = {}

# toml-fmt: collapse.empty_tables = false
[second]
name = "b"

[second.metadata]
```
