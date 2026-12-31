---
description: Before/After examples for insert_final_newline true and false.
title: insert_final_newline examples
---

`insert_final_newline` adds one trailing newline to non-empty output when true.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `insert_final_newline = true` (default)

Config:

```toml
respect_editorconfig = false
insert_final_newline = true
```

**Before**

```toml
a = 1
```

**After**

```toml
a = 1
```

## `insert_final_newline = false`

Config:

```toml
respect_editorconfig = false
insert_final_newline = false
```

**Before**

```toml
a = 1
```

**After**

```toml
a = 1
```

Markdown fences keep a trailing newline. The binary omits the final newline.
