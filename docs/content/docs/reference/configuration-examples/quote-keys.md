---
description: Before/After examples for quote.keys preserve and remove.
title: quote.keys examples
---

`quote.keys` keeps key quotes or strips them from bare-safe ASCII keys. See also [`quote.style`](/toml-fmt/reference/configuration-examples/quote-style/).

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `quote.keys = "preserve"` (default)

Config:

```toml
respect_editorconfig = false
[quote]
keys = "preserve"
```

**Before**

```toml
"bare" = 1
"needs space" = 2
```

**After**

```toml
"bare" = 1
"needs space" = 2
```

## `quote.keys = "remove"`

Config:

```toml
respect_editorconfig = false
[quote]
keys = "remove"
```

**Before**

```toml
"bare" = 1
"needs space" = 2
```

**After**

```toml
bare = 1
"needs space" = 2
```

## `quote.keys = "remove"` leaves non-bare keys quoted

Config:

```toml
respect_editorconfig = false
[quote]
keys = "remove"
style = "preserve"
```

**Before**

```toml
"already_bare" = 1
"dot.key" = 2
```

**After**

```toml
already_bare = 1
"dot.key" = 2
```

## Comment Directive: document scope

See the [Comment Directives Reference](/toml-fmt/reference/comment-directives/).

Config:

```toml
respect_editorconfig = false
[quote]
keys = "preserve"
```

**Before**

```toml
# toml-fmt: quote.keys = "remove"

"bare" = 1
"needs space" = 2
```

**After**

```toml
# toml-fmt: quote.keys = "remove"

bare = 1
"needs space" = 2
```

## Comment Directive: node scope

Config:

```toml
respect_editorconfig = false
[quote]
keys = "preserve"
```

**Before**

```toml
"keep" = 1
# toml-fmt: quote.keys = "remove"
"strip" = 2
```

**After**

```toml
"keep" = 1
# toml-fmt: quote.keys = "remove"
strip = 2
```
