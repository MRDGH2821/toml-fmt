---
description: Before/After examples for collapse.commented_only_tables false and true.
title: collapse.commented_only_tables examples
---

`collapse.commented_only_tables` allows tables that contain only comments to collapse.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `collapse.commented_only_tables = false` (default)

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
commented_only_tables = false
```

**Before**

```toml
[package]
name = "demo"

[package.metadata]
# note
```

**After**

```toml
[package]
name = "demo"

[package.metadata]
# note
```

## `collapse.commented_only_tables = true`

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
commented_only_tables = true
```

**Before**

```toml
[package]
name = "demo"

[package.metadata]
# note
```

**After**

```toml
[package]
name = "demo"
# note
metadata = {}
```

## Comment Directive: document scope

See the [Comment Directives Reference](/toml-fmt/reference/comment-directives/).

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
commented_only_tables = false
```

**Before**

```toml
# toml-fmt: collapse.commented_only_tables = true

[package]
name = "demo"

[package.metadata]
# note
```

**After**

```toml
# toml-fmt: collapse.commented_only_tables = true

[package]
name = "demo"
# note
metadata = {}
```

## Comment Directive: node scope

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
commented_only_tables = false
```

**Before**

```toml
[first]
name = "a"

[first.metadata]
# keep

# toml-fmt: collapse.commented_only_tables = true
[second]
name = "b"

[second.metadata]
# fold
```

**After**

```toml
[first]
name = "a"

[first.metadata]

# keep

# toml-fmt: collapse.commented_only_tables = true
[second]
name = "b"
# fold
metadata = {}
```
