---
description: Before/After examples for sort.keys false and true.
title: sort.keys examples
---

`sort.keys` sorts keys inside tables. Deprecated alias: `sort_keys`.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `sort.keys = false` (default)

Config:

```toml
respect_editorconfig = false
[sort]
keys = false
```

**Before**

```toml
b = 1
a = 2
```

**After**

```toml
b = 1
a = 2
```

## `sort.keys = true`

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
```

**Before**

```toml
b = 1
a = 2
```

**After**

```toml
a = 2
b = 1
```
