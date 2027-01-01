---
description: Before/After examples for quote.style preserve, double, and single.
title: quote.style examples
---

`quote.style` rewrites string values and non-bare keys. See also [`quote.keys`](/toml-fmt/reference/configuration-examples/quote-keys/).

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `quote.style = "preserve"` (default)

Config:

```toml
respect_editorconfig = false
[quote]
style = "preserve"
```

**Before**

```toml
a = 'hello'
b = "world"
```

**After**

```toml
a = 'hello'
b = "world"
```

## `quote.style = "double"`

Config:

```toml
respect_editorconfig = false
[quote]
style = "double"
```

**Before**

```toml
a = 'hello'
b = "world"
```

**After**

```toml
a = "hello"
b = "world"
```

## `quote.style = "single"`

Config:

```toml
respect_editorconfig = false
[quote]
style = "single"
```

**Before**

```toml
a = "hello"
b = "it's"
```

**After**

```toml
a = 'hello'
b = "it's"
```

## Combined `quote.keys = "remove"` and `quote.style = "double"`

Config:

```toml
respect_editorconfig = false
[quote]
keys = "remove"
style = "double"
```

**Before**

```toml
"bare" = 'hello'
```

**After**

```toml
bare = "hello"
```

## Comment Directive: document scope

See the [Comment Directives Reference](/toml-fmt/reference/comment-directives/).

Config:

```toml
respect_editorconfig = false
[quote]
style = "double"
```

**Before**

```toml
# toml-fmt: quote.style = "single"

a = "hello"
b = "world"
```

**After**

```toml
# toml-fmt: quote.style = "single"

a = 'hello'
b = 'world'
```

## Comment Directive: node scope

Config:

```toml
respect_editorconfig = false
[quote]
style = "double"
```

**Before**

```toml
a = 'hello'
# toml-fmt: quote.style = "single"
b = "world"
```

**After**

```toml
a = "hello"
# toml-fmt: quote.style = "single"
b = 'world'
```
