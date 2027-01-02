---
description: Before/After examples for File Override expand.tables path matching.
title: expand.tables examples
---

In config files, `expand.tables` is valid only inside `[override."<path-or-glob>"]`. Matching files keep the listed paths as `[table]` headers.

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

## Comment Directive: document scope

See the [Comment Directives Reference](/toml-fmt/reference/comment-directives/).

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
```

**Before**

```toml
# toml-fmt: expand.tables = ["package.metadata.docs"]

[package]
name = "demo"

[package.metadata.docs]
all-features = true
```

**After**

```toml
# toml-fmt: expand.tables = ["package.metadata.docs"]

[package]
name = "demo"

[package.metadata.docs]
all-features = true
```

## Comment Directive: node scope

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
```

**Before**

```toml
[first]
name = "a"

[first.metadata]
flag = true

[second]
name = "b"

# toml-fmt: expand.tables = ["second.metadata"]
[second.metadata]
flag = true
```

**After**

```toml
[first]
name = "a"
metadata.flag = true

[second]
name = "b"

# toml-fmt: expand.tables = ["second.metadata"]
[second.metadata]
flag = true
```
