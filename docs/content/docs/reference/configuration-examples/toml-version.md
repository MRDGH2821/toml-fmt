---
description: Command, environment, exit code, and stdout for toml_version v1.1.0 and v1.0.0.
title: toml_version examples
---

`toml_version` selects TOML validation. `v1.1.0` accepts multiline inline tables. `v1.0.0` rejects them.

## `toml_version = "v1.1.0"` (default)

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

Config:

```toml
respect_editorconfig = false
toml_version = "v1.1.0"
```

Environment:

No `.editorconfig`. Isolated `HOME` and `XDG_CONFIG_HOME`. Input file `example.toml`.

```toml example.toml
t = {
  a = 1,
}
```

Exit code: `0`

Stdout:

```toml stdout
t = {
  a = 1,
}
```

## `toml_version = "v1.0.0"` accepts a single-line inline table

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

Config:

```toml
respect_editorconfig = false
toml_version = "v1.0.0"
```

Environment:

No `.editorconfig`. Isolated `HOME` and `XDG_CONFIG_HOME`. Input file `example.toml`.

```toml example.toml
t = { a = 1, b = 2 }
```

Exit code: `0`

Stdout:

```toml stdout
t = { a = 1, b = 2 }
```

## `toml_version = "v1.0.0"` rejects a multiline inline table

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

Config:

```toml
respect_editorconfig = false
toml_version = "v1.0.0"
```

Environment:

No `.editorconfig`. Isolated `HOME` and `XDG_CONFIG_HOME`. Input file `example.toml`.

```toml example.toml
t = {
  a = 1,
}
```

Exit code: `3`

Stdout:

```toml stdout

```

Stderr:

```text stderr
toml-fmt: example.toml: multiline inline tables are not allowed in TOML v1.0.0
```
