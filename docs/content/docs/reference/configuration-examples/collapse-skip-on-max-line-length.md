---
description: Before/After examples for collapse.skip_on_max_line_length false and true.
title: collapse.skip_on_max_line_length examples
---

`collapse.skip_on_max_line_length` keeps a header when a collapsed `key = value` entry would exceed `max_line_length`.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `collapse.skip_on_max_line_length = false` (default)

Config:

```toml
respect_editorconfig = false
max_line_length = 20
[collapse]
table_depth = 1
skip_on_max_line_length = false
```

**Before**

```toml
[package]
name = "demo"

[package.metadata]
long_key_name = "value"
```

**After**

```toml
[package]
name = "demo"
metadata.long_key_name = "value"
```

## `collapse.skip_on_max_line_length = true`

Config:

```toml
respect_editorconfig = false
max_line_length = 20
[collapse]
table_depth = 1
skip_on_max_line_length = true
```

**Before**

```toml
[package]
name = "demo"

[package.metadata]
long_key_name = "value"
```

**After**

```toml
[package]
name = "demo"

[package.metadata]
long_key_name = "value"
```

## Comment Directive: document scope

See the [Comment Directives Reference](/toml-fmt/reference/comment-directives/).

Config:

```toml
respect_editorconfig = false
max_line_length = 20
[collapse]
table_depth = 1
skip_on_max_line_length = false
```

**Before**

```toml
# toml-fmt: collapse.skip_on_max_line_length = true

[package]
name = "demo"

[package.metadata]
long_key_name = "value"
```

**After**

```toml
# toml-fmt: collapse.skip_on_max_line_length = true

[package]
name = "demo"

[package.metadata]
long_key_name = "value"
```

## Comment Directive: node scope

Config:

```toml
respect_editorconfig = false
max_line_length = 20
[collapse]
table_depth = 1
skip_on_max_line_length = false
```

**Before**

```toml
[first]
name = "a"

[first.metadata]
long_key_name = "value"

# toml-fmt: collapse.skip_on_max_line_length = true
[second]
name = "b"

[second.metadata]
long_key_name = "value"
```

**After**

```toml
[first]
name = "a"
metadata.long_key_name = "value"

# toml-fmt: collapse.skip_on_max_line_length = true
[second]
name = "b"

[second.metadata]
long_key_name = "value"
```
