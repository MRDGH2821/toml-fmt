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
