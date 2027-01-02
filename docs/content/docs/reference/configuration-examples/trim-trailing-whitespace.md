---
description: Before/After examples for trim_trailing_whitespace false and true.
title: trim_trailing_whitespace examples
---

`trim_trailing_whitespace` strips trailing spaces and tabs on ordinary lines and preserves multiline strings and comment lines.

Every Before/After example pins `respect_editorconfig = false`.

`␠` marks a trailing space. The drift check restores those spaces before running `toml-fmt`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `trim_trailing_whitespace = false` (default)

Config:

```toml
respect_editorconfig = false
trim_trailing_whitespace = false
```

**Before**

```toml
a = 1␠␠␠
b = 2
```

**After**

```toml
a = 1␠␠␠
b = 2
```

## `trim_trailing_whitespace = true`

Config:

```toml
respect_editorconfig = false
trim_trailing_whitespace = true
```

**Before**

```toml
a = 1␠␠␠
b = 2
```

**After**

```toml
a = 1
b = 2
```
