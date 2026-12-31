---
description: Before/After examples for allowed_blank_lines default, a tighter cap, and zero.
title: allowed_blank_lines examples
---

`allowed_blank_lines` caps consecutive blank lines outside table-block gaps. See also [`table_blank_lines`](/toml-fmt/reference/configuration-examples/table-blank-lines/).

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `allowed_blank_lines = 2` (default)

Config:

```toml
respect_editorconfig = false
allowed_blank_lines = 2
```

**Before**

```toml
a = 1


b = 2
```

**After**

```toml
a = 1


b = 2
```

## `allowed_blank_lines = 1`

Config:

```toml
respect_editorconfig = false
allowed_blank_lines = 1
```

**Before**

```toml
a = 1


b = 2
```

**After**

```toml
a = 1

b = 2
```

## `allowed_blank_lines = 0` boundary

Config:

```toml
respect_editorconfig = false
allowed_blank_lines = 0
```

**Before**

```toml
a = 1


b = 2
```

**After**

```toml
a = 1
b = 2
```

## Combined with `table_blank_lines = 2`

Config:

```toml
respect_editorconfig = false
table_blank_lines = 2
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
