---
description: Before/After examples for File Override expand.tables path matching.
title: expand.tables examples
---

`expand.tables` is valid only inside `[override."<path-or-glob>"]`. Matching files keep the listed paths as `[table]` headers.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml Cargo.toml
```

## Matching `Cargo.toml` keeps `package.metadata.docs` expanded

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
[override."Cargo.toml".expand]
tables = ["package.metadata.docs"]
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

## Without `expand.tables`, collapse still applies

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
