---
description: Before/After examples for expand.explicit_inline_tables false and true.
title: expand.explicit_inline_tables examples
---

`expand.explicit_inline_tables` lets an `expand.tables` path expand an inline table while `expand.inline_tables` is false.

Every Before/After example pins `respect_editorconfig = false`.

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

## `expand.explicit_inline_tables = false` (default)

Config:

```toml
respect_editorconfig = false
[expand]
inline_tables = false
explicit_inline_tables = false
[override."example.toml".expand]
tables = ["tools.rust"]
```

**Before**

```toml
[tools]
rust = { version = "1.0" }
```

**After**

```toml
[tools]
rust = { version = "1.0" }
```

## `expand.explicit_inline_tables = true`

Config:

```toml
respect_editorconfig = false
[expand]
inline_tables = false
explicit_inline_tables = true
[override."example.toml".expand]
tables = ["tools.rust"]
```

**Before**

```toml
[tools]
rust = { version = "1.0" }
```

**After**

```toml
[tools.rust]
version = "1.0"
```
