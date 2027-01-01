---
description: Before/After examples for unset, 1, and 0 collapse.table_depth.
title: collapse.table_depth examples
---

`collapse.table_depth` collapses tables deeper than that Table Depth into dotted keys.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## Unset `collapse.table_depth` (default) preserves shape

Config:

```toml
respect_editorconfig = false
```

**Before**

```toml
[package]
name = "demo"

[package.metadata.docs]
all-features = true
```

**After**

```toml
[package]
name = "demo"

[package.metadata.docs]
all-features = true
```

## `collapse.table_depth = 1`

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 1
```

**Before**

```toml
[package]
name = "demo"

[package.metadata.docs]
all-features = true
```

**After**

```toml
[package]
name = "demo"
metadata.docs.all-features = true
```

## `collapse.table_depth = 0` boundary

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 0
```

**Before**

```toml
[package]
name = "demo"
```

**After**

```toml
package.name = "demo"
```

## Comment Directive: document scope

See the [Comment Directives Reference](/toml-fmt/reference/comment-directives/).

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 3
```

**Before**

```toml
# toml-fmt: collapse.table_depth = 1

[package]
name = "demo"

[package.metadata.docs]
all-features = true
```

**After**

```toml
# toml-fmt: collapse.table_depth = 1

[package]
name = "demo"
metadata.docs.all-features = true
```

## Comment Directive: node scope

Config:

```toml
respect_editorconfig = false
[collapse]
table_depth = 3
```

**Before**

```toml
[first]
name = "a"

[first.sub]
k = 1

# toml-fmt: collapse.table_depth = 1
[second]
name = "b"

[second.sub]
k = 2
```

**After**

```toml
[first]
name = "a"

[first.sub]
k = 1

# toml-fmt: collapse.table_depth = 1
[second]
name = "b"
sub.k = 2
```
