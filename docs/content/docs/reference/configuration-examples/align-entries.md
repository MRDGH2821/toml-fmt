---
description: Before/After examples for align_entries false, true, and combined comment alignment.
title: align_entries examples
---

`align_entries` aligns `=` across consecutive key-value entries. See also [`align_comments`](/toml-fmt/reference/configuration-examples/align-comments/).

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `align_entries = false` (default)

Config:

```toml
respect_editorconfig = false
align_entries = false
```

**Before**

```toml
short = 1
longer_key = 2
```

**After**

```toml
short = 1
longer_key = 2
```

## `align_entries = true`

Config:

```toml
respect_editorconfig = false
align_entries = true
```

**Before**

```toml
short = 1
longer_key = 2
```

**After**

```toml
short      = 1
longer_key = 2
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
