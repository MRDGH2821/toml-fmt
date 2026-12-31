---
description: Before/After examples for end_of_line auto, lf, and crlf.
title: end_of_line examples
---

`end_of_line` chooses LF, CRLF, or auto detection from the input majority.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `end_of_line = "auto"` (default) with LF input

Config:

```toml
respect_editorconfig = false
end_of_line = "auto"
```

**Before**

```toml
a = 1
b = 2
```

**After**

```toml
a = 1
b = 2
```

## `end_of_line = "lf"`

Config:

```toml
respect_editorconfig = false
end_of_line = "lf"
```

**Before**

```toml
a = 1
b = 2
```

**After**

```toml
a = 1
b = 2
```

## `end_of_line = "crlf"`

Config:

```toml
respect_editorconfig = false
end_of_line = "crlf"
```

**Before**

```toml
a = 1
b = 2
```

**After**

```toml
a = 1
b = 2
```

The After block is shown with LF. The binary emits CRLF line endings.

## `end_of_line = "auto"` with CRLF input

Input line endings: CRLF

Config:

```toml
respect_editorconfig = false
end_of_line = "auto"
```

**Before**

```toml
a = 1
b = 2
c = 3
```

**After**

```toml
a = 1
b = 2
c = 3
```

The After block is shown with LF. The binary emits CRLF line endings.
