---
description: Before/After examples for sort.method lexicographic and version_sort.
title: sort.method examples
---

`sort.method` chooses comparison order. It does not enable sorting by itself. Deprecated alias: `sort_method`.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `sort.method = "lexicographic"` (default)

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
method = "lexicographic"
```

**Before**

```toml
item10 = 1
item2 = 2
```

**After**

```toml
item10 = 1
item2 = 2
```

## `sort.method = "version_sort"`

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
method = "version_sort"
```

**Before**

```toml
item10 = 1
item2 = 2
```

**After**

```toml
item2 = 2
item10 = 1
```

## `version_sort` leaves already ordered keys

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
method = "version_sort"
```

**Before**

```toml
item2 = 2
item10 = 1
```

**After**

```toml
item2 = 2
item10 = 1
```

## Comment Directive: document scope

See the [Comment Directives Reference](/toml-fmt/reference/comment-directives/). `method` is an alias for `sort.method` in Comment Directives.

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
method = "lexicographic"
```

**Before**

```toml
# toml-fmt: sort.method = "version_sort"

item10 = 1
item2 = 2
```

**After**

```toml
# toml-fmt: sort.method = "version_sort"

item2 = 2
item10 = 1
```

## Comment Directive: node scope

Config:

```toml
respect_editorconfig = false
[sort]
keys = true
method = "lexicographic"
```

**Before**

```toml
[first]
item10 = 1
item2 = 2

# toml-fmt: sort.method = "version_sort"
[second]
item10 = 1
item2 = 2
```

**After**

```toml
[first]
item10 = 1
item2 = 2

# toml-fmt: sort.method = "version_sort"
[second]
item2 = 2
item10 = 1
```
