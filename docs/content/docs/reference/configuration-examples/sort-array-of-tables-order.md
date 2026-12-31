---
description: Before/After examples for sort.array_of_tables ascending and descending order.
title: Array-of-Tables Sort Rule order examples
---

`order` chooses ascending or descending Array-of-Tables Sort Rule order.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `order = "ascending"` (default)

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.bin"
order = "ascending"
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

## `order = "descending"`

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.bin"
order = "descending"
```

**Before**

```toml
[[bin]]
name = "alpha"

[[bin]]
name = "zeta"
```

**After**

```toml
[[bin]]
name = "zeta"

[[bin]]
name = "alpha"
```

## Omitted `order` stays ascending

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
