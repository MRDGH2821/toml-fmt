---
description: Command, environment, exit code, and stdout for respect_editorconfig true and false.
title: respect_editorconfig examples
---

`respect_editorconfig` decides whether `.editorconfig` settings apply. These examples use an `.editorconfig` that sets `indent_size = 4`.

## `respect_editorconfig = true` (default)

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

Config:

```toml
respect_editorconfig = true
```

Environment:

Working directory contains `.editorconfig` with `indent_size = 4`. Isolated `HOME` and `XDG_CONFIG_HOME`.

```ini .editorconfig
root = true

[*.toml]
indent_size = 4
```

```toml example.toml
outer = [
1,
]
```

Exit code: `0`

Stdout:

```toml stdout
outer = [
    1,
]
```

## `respect_editorconfig = false`

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

Config:

```toml
respect_editorconfig = false
```

Environment:

Working directory contains `.editorconfig` with `indent_size = 4`. Isolated `HOME` and `XDG_CONFIG_HOME`.

```ini .editorconfig
root = true

[*.toml]
indent_size = 4
```

```toml example.toml
outer = [
1,
]
```

Exit code: `0`

Stdout:

```toml stdout
outer = [
  1,
]
```
