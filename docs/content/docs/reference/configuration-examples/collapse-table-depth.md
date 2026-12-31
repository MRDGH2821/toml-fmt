---
description: Before/After examples for unset, 1, and 0 collapse.table_depth.
title: collapse.table_depth examples
---

`collapse.table_depth` collapses tables deeper than that Table Depth into dotted keys.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## Unset `collapse.table_depth` (default) preserves shape

Config:

```toml
respect_editorconfig = false
```

**Before**

```toml
[package]
name = "demo"

[package.metadata.docs]
all-features = true
```

**After**

```toml
[package]
name = "demo"

[package.metadata.docs]
all-features = true
```

## `collapse.table_depth = 1`

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
```

**Before**

```toml
[package]
name = "demo"

[package.metadata.docs]
all-features = true
```

**After**

```toml
[package]
name = "demo"
metadata.docs.all-features = true
```

## `collapse.table_depth = 0` boundary

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 0
```

**Before**

```toml
[package]
name = "demo"
```

**After**

```toml
package.name = "demo"
```
