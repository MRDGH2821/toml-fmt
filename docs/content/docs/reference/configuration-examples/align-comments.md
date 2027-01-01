---
description: Before/After examples for align_comments false, true, and combined entry alignment.
title: align_comments examples
---

`align_comments` aligns trailing `#` comments. See also [`align_entries`](/toml-fmt/reference/configuration-examples/align-entries/).

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `align_comments = false` (default)

Config:

```toml
respect_editorconfig = false
align_comments = false
```

**Before**

```toml
a = 1 # one
longer = 2 # two
```

**After**

```toml
a = 1 # one
longer = 2 # two
```

## `align_comments = true`

Config:

```toml
respect_editorconfig = false
align_comments = true
```

**Before**

```toml
a = 1 # one
longer = 2 # two
```

**After**

```toml
a = 1      # one
longer = 2 # two
```

## Combined `align_entries` and `align_comments`

Config:

```toml
respect_editorconfig = false
align_entries = true
align_comments = true
```

**Before**

```toml
a = 1 # one
longer = 2 # two
```

**After**

```toml
a      = 1 # one
longer = 2 # two
```
