---
description: Before/After examples for sort.array_of_tables path selectors.
title: Array-of-Tables Sort Rule path examples
---

`path` is the required JSONPath subset that selects the `[[...]]` array to sort.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `path = "$.bin"`

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.bin"
```

**Before**

```toml
[[bin]]
name = "zeta"

[[bin]]
name = "alpha"
```

**After**

```toml
[[bin]]
name = "alpha"

[[bin]]
name = "zeta"
```

## `path = "$.package.authors"`

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.package.authors"
```

**Before**

```toml
[package]
name = "demo"

[[package.authors]]
name = "Zoe"

[[package.authors]]
name = "Ada"
```

**After**

```toml
[package]
name = "demo"

[[package.authors]]
name = "Ada"

[[package.authors]]
name = "Zoe"
```

## A non-matching path leaves order unchanged

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.other"
```

**Before**

```toml
[[bin]]
name = "zeta"

[[bin]]
name = "alpha"
```

**After**

```toml
[[bin]]
name = "zeta"

[[bin]]
name = "alpha"
```
