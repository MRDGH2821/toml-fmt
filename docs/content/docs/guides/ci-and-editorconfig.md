---
description: Check TOML formatting in CI with --check and --diff, and share indentation and whitespace settings through .editorconfig.
title: CI and .editorconfig
---

## Check formatting in CI

Run `--check` against the repository root to verify every `.toml` file
without modifying disk state:

```sh
toml-fmt --check .
```

- Exits `0` when all files are already formatted.
- Prints `toml-fmt: <path>: would reformat` on stderr and exits `1` when any
  file needs formatting.
- Exits `3` if a file fails to parse or a config/directive error occurs.

To show the exact changes in CI logs, combine `--check` with `--diff`:

```sh
toml-fmt --check --diff .
```

When discovering files in a directory, `toml-fmt` skips `.git`, follows symlinks
to regular files, and checks only files ending in `.toml`. Explicit file
arguments are checked regardless of extension. Files matching `ignore_files`
from project, XDG, or explicit config are skipped completely, including
`--check`, `--diff`, `-i`, and explicit file arguments. Stdin is never ignored.

### GitHub Actions example

```yaml
- name: Check TOML formatting
  run: toml-fmt --check --diff .
```

Set `NO_COLOR=1` if your log viewer does not strip ANSI escape codes.

## Integrate with `.editorconfig`

`toml-fmt` automatically reads `.editorconfig` files walking upward from each
input file until `root = true`. Place your shared editor rules in
`.editorconfig`:

```ini
root = true

[*.toml]
indent_style = space
indent_size = 2
end_of_line = lf
insert_final_newline = true
trim_trailing_whitespace = true
max_line_length = 80
```

Precedence order:

```text
defaults -> XDG config -> .editorconfig -> project config -> Comment Directives -> CLI flags
```

Explicit CLI flags override Comment Directive settings except options in a Disable Mask (`disable-file` or `disable`).

Important notes:

- `trim_trailing_whitespace` defaults to `false` and can be set in
  `.editorconfig`, `toml-fmt.toml`, or with `--trim-trailing-whitespace`.
  Document-level `# toml-fmt: disable-file = ["trim_trailing_whitespace"]`
  suppresses trimming for a file. Whitespace inside multiline strings is
  preserved.
- Set `respect_editorconfig = false` (or pass `--respect-editorconfig=false`) to
  disable `.editorconfig` discovery completely. It resolves across
  `defaults (true) -> XDG -> project (or explicit --config) -> CLI` before
  `.editorconfig` is applied.
- Bare `end_of_line = cr` is ignored because CR alone is not a valid TOML
  newline.
- `max_line_length = off` sets `max_line_length = "off"` (disabling wrapping);
  `unset` clears an inherited `.editorconfig` limit.
- Passing `--config <PATH>` skips XDG and project configs, but `.editorconfig`
  still runs below the explicit config file unless `respect_editorconfig = false`.

See [Supported `.editorconfig` properties](/toml-fmt/reference/configuration/#supported-editorconfig-properties)
for the complete mapping table.
