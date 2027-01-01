---
description: Before/After examples for sort.arrays false and true.
title: sort.arrays examples
---

`sort.arrays` sorts elements inside arrays. Deprecated alias: `sort_arrays`.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `sort.arrays = false` (default)

Config:

```toml
respect_editorconfig = false
[sort]
arrays = false
```

**Before**

```toml
values = ["b", "a"]
```

**After**

```toml
values = ["b", "a"]
```

## `sort.arrays = true`

Config:

```toml
respect_editorconfig = false
[sort]
arrays = true
```

**Before**

```toml
values = ["b", "a"]
```

**After**

```toml
values = ["a", "b"]
```
