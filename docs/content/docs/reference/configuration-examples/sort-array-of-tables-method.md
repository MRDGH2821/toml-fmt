---
description: Before/After examples for sort.array_of_tables lexicographic and version_sort.
title: Array-of-Tables Sort Rule method examples
---

`method` overrides `sort.method` for one Array-of-Tables Sort Rule.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## Inherited lexicographic order

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.bin"
```

**Before**

```toml
[[bin]]
name = "item10"

[[bin]]
name = "item2"
```

**After**

```toml
[[bin]]
name = "item10"

[[bin]]
name = "item2"
```

## `method = "lexicographic"`

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.bin"
method = "lexicographic"
```

**Before**

```toml
[[bin]]
name = "item10"

[[bin]]
name = "item2"
```

**After**

```toml
[[bin]]
name = "item10"

[[bin]]
name = "item2"
```

## `method = "version_sort"`

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.bin"
method = "version_sort"
```

**Before**

```toml
[[bin]]
name = "item10"

[[bin]]
name = "item2"
```

**After**

```toml
[[bin]]
name = "item2"

[[bin]]
name = "item10"
```
