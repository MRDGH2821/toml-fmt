---
description: Command, environment, exit code, and stdout for ignore_files skip and format paths.
title: ignore_files examples
---

`ignore_files` skips matching files completely. Stdin never matches. A later `!` pattern un-ignores an earlier match.

## Matching glob skips the file

Command:

```sh
toml-fmt --config toml-fmt.toml generated.toml
```

Config:

```toml
respect_editorconfig = false
ignore_files = ["generated.toml"]
```

Environment:

No `.editorconfig`. Isolated `HOME` and `XDG_CONFIG_HOME`. Input file `generated.toml`.

```toml generated.toml
a = 1
```

Exit code: `0`

Stdout:

```toml stdout

```

## Non-matching file is formatted

Command:

```sh
toml-fmt --config toml-fmt.toml example.toml
```

Config:

```toml
respect_editorconfig = false
ignore_files = ["generated.toml"]
```

Environment:

No `.editorconfig`. Isolated `HOME` and `XDG_CONFIG_HOME`. Input file `example.toml`.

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

## Later `!` pattern un-ignores a match

Command:

```sh
toml-fmt --config toml-fmt.toml keep.toml
```

Config:

```toml
respect_editorconfig = false
ignore_files = ["*.toml", "!keep.toml"]
```

Environment:

No `.editorconfig`. Isolated `HOME` and `XDG_CONFIG_HOME`. Input file `keep.toml`.

```toml keep.toml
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
