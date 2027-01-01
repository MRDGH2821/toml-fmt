---
description: Before/After examples for unset, 1, 2, and 0 expand.table_depth.
title: expand.table_depth examples
---

`expand.table_depth` expands dotted keys at or within that Table Depth into `[table]` headers.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## Unset `expand.table_depth` (default) preserves shape

Config:

```toml
respect_editorconfig = false
```

**Before**

```toml
package.metadata.docs.all-features = true
```

**After**

```toml
package.metadata.docs.all-features = true
```

## `expand.table_depth = 1`

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 1
```

**Before**

```toml
package.metadata.docs.all-features = true
```

**After**

```toml
[package]
metadata.docs.all-features = true
```

## `expand.table_depth = 2`

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 2
```

**Before**

```toml
package.metadata.docs.all-features = true
```

**After**

```toml
[package.metadata]
docs.all-features = true
```

## `expand.table_depth = 0` boundary

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 0
```

**Before**

```toml
package.name = "demo"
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
[expand]
table_depth = 0
```

**Before**

```toml
# toml-fmt: expand.table_depth = 1

package.metadata.docs.all-features = true
```

**After**

```toml
# toml-fmt: expand.table_depth = 1

[package]
metadata.docs.all-features = true
```

## Comment Directive: node scope

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 0
```

**Before**

```toml
[first]
a.b = 1

# toml-fmt: expand.table_depth = 2
[second]
a.b = 1
```

**After**

```toml
[first]
a.b = 1

# toml-fmt: expand.table_depth = 2
[second.a]
b = 1
```

## Comment Directive: CLI override

An explicit CLI flag overrides a Comment Directive formatting setting.

Invocation:

```sh
toml-fmt --config toml-fmt.toml --expand-table-depth 2 example.toml
```

Config:

```toml
respect_editorconfig = false
[expand]
table_depth = 0
```

**Before**

```toml
# toml-fmt: expand.table_depth = 1

package.metadata.docs.all-features = true
```

**After**

```toml
# toml-fmt: expand.table_depth = 1

[package.metadata]
docs.all-features = true
```
