---
description: Before/After examples for array_trailing_comma true and false.
title: array_trailing_comma examples
---

`array_trailing_comma` controls the trailing comma on multiline arrays.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `array_trailing_comma = true` (default)

Config:

```toml
respect_editorconfig = false
array_trailing_comma = true
max_line_length = 20
```

**Before**

```toml
values = ["alpha", "beta"]
```

**After**

```toml
values = [
  "alpha",
  "beta",
]
```

## `array_trailing_comma = false`

Config:

```toml
respect_editorconfig = false
array_trailing_comma = false
max_line_length = 20
```

**Before**

```toml
values = ["alpha", "beta"]
```

**After**

```toml
values = [
  "alpha",
  "beta"
]
```
