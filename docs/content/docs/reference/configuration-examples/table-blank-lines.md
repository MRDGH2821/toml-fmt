---
description: Before/After examples for table_blank_lines default, a wider gap, and zero.
title: table_blank_lines examples
---

`table_blank_lines` sets blank lines between table blocks. See also [`allowed_blank_lines`](/toml-fmt/reference/configuration-examples/allowed-blank-lines/).

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `table_blank_lines = 1` (default)

Config:

```toml
respect_editorconfig = false
table_blank_lines = 1
allowed_blank_lines = 2
```

**Before**

```toml
[a]
x = 1


[b]
y = 2
```

**After**

```toml
[a]
x = 1

[b]
y = 2
```

## `table_blank_lines = 2`

Config:

```toml
respect_editorconfig = false
table_blank_lines = 2
allowed_blank_lines = 2
```

**Before**

```toml
[a]
x = 1

[b]
y = 2
```

**After**

```toml
[a]
x = 1


[b]
y = 2
```

## `table_blank_lines = 0` boundary

Config:

```toml
respect_editorconfig = false
table_blank_lines = 0
allowed_blank_lines = 2
```

**Before**

```toml
[a]
x = 1

[b]
y = 2
```

**After**

```toml
[a]
x = 1
[b]
y = 2
```

## Combined with `allowed_blank_lines = 0`

Config:

```toml
respect_editorconfig = false
table_blank_lines = 1
allowed_blank_lines = 0
```

**Before**

```toml
a = 1


b = 2

[t]
x = 1
```

**After**

```toml
a = 1
b = 2

[t]
x = 1
```
