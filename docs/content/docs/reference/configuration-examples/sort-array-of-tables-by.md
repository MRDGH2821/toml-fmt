---
description: Before/After examples for sort.array_of_tables by first_key, an explicit key, and fallback.
title: Array-of-Tables Sort Rule by examples
---

`by` selects the element key used for ordering. Missing keys fall back to the element's alphabetically first key.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `by = "first_key"` (default)

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.bin"
by = "first_key"
```

**Before**

```toml
[[bin]]
name = "zeta"
path = "z"

[[bin]]
name = "alpha"
path = "a"
```

**After**

```toml
[[bin]]
name = "alpha"
path = "a"

[[bin]]
name = "zeta"
path = "z"
```

## `by = "name"`

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.bin"
by = "name"
```

**Before**

```toml
[[bin]]
path = "z"
name = "b"

[[bin]]
path = "a"
name = "a"
```

**After**

```toml
[[bin]]
path = "a"
name = "a"

[[bin]]
path = "z"
name = "b"
```

## Missing `by` key falls back

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.bin"
by = "name"
```

**Before**

```toml
[[bin]]
path = "z"

[[bin]]
name = "a"
path = "a"
```

**After**

```toml
[[bin]]
name = "a"
path = "a"

[[bin]]
path = "z"
```
