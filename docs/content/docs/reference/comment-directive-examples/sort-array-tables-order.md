---
description: Before/After examples for sort.array_tables_order document, group, and element scope.
title: sort.array_tables_order examples
---

`sort.array_tables_order` orders `[[...]]` array-of-tables elements in ascending
or descending order. Deprecated alias `array_tables_order` still works in 0.3.0
with a warning. See the
[Comment Directives Reference](/toml-fmt/reference/comment-directives/).

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## Comment Directive: document scope `"descending"`

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.bin"
order = "ascending"
```

**Before**

```toml
# toml-fmt: sort.array_tables_order = "descending"

[[bin]]
name = "alpha"

[[bin]]
name = "zeta"
```

**After**

```toml
# toml-fmt: sort.array_tables_order = "descending"

[[bin]]
name = "zeta"

[[bin]]
name = "alpha"
```

## Comment Directive: group scope above first `[[...]]` element

Placed directly above index `0`, the directive applies to the entire `[[second]]`
group while `[[first]]` keeps the configured order.

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.first"
order = "ascending"
[[sort.array_of_tables]]
path = "$.second"
order = "ascending"
```

**Before**

```toml
[[first]]
name = "zeta"

[[first]]
name = "alpha"

# toml-fmt: sort.array_tables_order = "descending"
[[second]]
name = "alpha"

[[second]]
name = "zeta"
```

**After**

```toml
[[first]]
name = "alpha"

[[first]]
name = "zeta"

# toml-fmt: sort.array_tables_order = "descending"
[[second]]
name = "zeta"

[[second]]
name = "alpha"
```

## Comment Directive: group scope `"ascending"` beats descending config

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.bin"
order = "descending"
```

**Before**

```toml
# toml-fmt: sort.array_tables_order = "ascending"
[[bin]]
name = "zeta"

[[bin]]
name = "alpha"
```

**After**

```toml
# toml-fmt: sort.array_tables_order = "ascending"
[[bin]]
name = "alpha"

[[bin]]
name = "zeta"
```

## Comment Directive: element scope above a later `[[...]]` element

Placed directly above element index `> 0`, the directive applies only to that
element and keeps it in its original position while the other elements reorder.

Config:

```toml
respect_editorconfig = false
[[sort.array_of_tables]]
path = "$.bin"
order = "ascending"
```

**Before**

```toml
[[bin]]
name = "gamma"

# toml-fmt: sort.array_tables_order = "descending"
[[bin]]
name = "alpha"

[[bin]]
name = "beta"
```

**After**

```toml
[[bin]]
name = "beta"

# toml-fmt: sort.array_tables_order = "descending"
[[bin]]
name = "alpha"

[[bin]]
name = "gamma"
```
