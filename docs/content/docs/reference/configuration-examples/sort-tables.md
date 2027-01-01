---
description: Before/After examples for sort.tables false and true.
title: sort.tables examples
---

`sort.tables` sorts `[table]` and `[[...]]` sections by header name. Deprecated alias: `sort_tables`.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `sort.tables = false` (default)

Config:

```toml
respect_editorconfig = false
[sort]
tables = false
```

**Before**

```toml
[b]
x = 1

[a]
y = 2
```

**After**

```toml
[b]
x = 1

[a]
y = 2
```

## `sort.tables = true`

Config:

```toml
respect_editorconfig = false
[sort]
tables = true
```

**Before**

```toml
[b]
x = 1

[a]
y = 2
```

**After**

```toml
[a]
y = 2

[b]
x = 1
```
