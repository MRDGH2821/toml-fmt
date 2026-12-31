---
description: Before/After examples for max_line_length wrapping, a tighter width, and off.
title: max_line_length examples
---

`max_line_length` wraps long arrays and inline tables. `"off"` disables wrapping.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `max_line_length = 80` (default)

Config:

```toml
respect_editorconfig = false
max_line_length = 80
```

**Before**

```toml
values = ["alpha", "beta", "gamma", "delta", "epsilon", "zeta"]
```

**After**

```toml
values = ["alpha", "beta", "gamma", "delta", "epsilon", "zeta"]
```

## `max_line_length = 20`

Config:

```toml
respect_editorconfig = false
max_line_length = 20
```

**Before**

```toml
values = ["alpha", "beta", "gamma"]
```

**After**

```toml
values = [
  "alpha",
  "beta",
  "gamma",
]
```

## `max_line_length = "off"`

Config:

```toml
respect_editorconfig = false
max_line_length = "off"
```

**Before**

```toml
values = ["alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta"]
```

**After**

```toml
values = ["alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta"]
```
