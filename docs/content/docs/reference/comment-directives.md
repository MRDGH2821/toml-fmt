---
description: "Syntax, placement, supported keys, scoping rules, and CLI override behavior for #:toml-fmt and # toml-fmt: Comment Directives."
title: Comment Directives Reference
---

## Syntax

Comment Directives use TOML inline-table syntax without the outer `{` and `}`.

| Scope           | Prefix                           | Required placement                                                                   |
| --------------- | -------------------------------- | ------------------------------------------------------------------------------------ |
| Document        | `#:toml-fmt <key = value, ...>`  | Leading comment block before any TOML content                                        |
| Value or header | `# toml-fmt: <key = value, ...>` | Contiguous comment block directly above a key, `[table]`, array, or `[[...]]` header |

Whitespace between `#` and `toml-fmt:` is optional for value/header directives.
For document directives, `#:toml-fmt` must be followed by a space or tab (or end
of line, which is rejected as empty).

Invalid syntax, unknown keys, empty directive bodies, or a `#:toml-fmt` line
after any TOML token all fail with exit code `3`.

## Supported keys

| Key                  | Type             | Valid values                         | Notes                                                                                                                                 |
| -------------------- | ---------------- | ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------- |
| `array_tables_order` | string           | `"ascending"`, `"descending"`        | Orders `[[...]]` elements.                                                                                                            |
| `table_keys_order`   | string           | `"ascending"`, `"descending"`        | Orders keys inside the target table. On a document directive, also sets `sort_keys = true` unless `--sort-keys` is passed on the CLI. |
| `sort_method`        | string           | `"lexicographic"`, `"version_sort"`  | Alias: `method`.                                                                                                                      |
| `table_depth`        | integer          | Non-negative integer (`>= 0`)        | Overrides Table Depth for the scope.                                                                                                  |
| `expand_tables`      | array of strings | Valid TOML key paths                 | Always emit these paths as `[table]` headers.                                                                                         |
| `collapse_tables`    | array of strings | Valid TOML key paths                 | Always collapse these paths into dotted keys.                                                                                         |
| `quote.keys`         | string           | `"preserve"`, `"remove"`             | Written as `quote.keys = "..."` or `quote = { keys = "..." }`.                                                                        |
| `quote.style`        | string           | `"preserve"`, `"double"`, `"single"` | Written as `quote.style = "..."` or `quote = { style = "..." }`.                                                                      |
| `disabled`           | boolean          | `true`, `false`                      | Suppresses formatting settings for the scope (see below).                                                                             |

## Scoping rules

- Multiple consecutive directive lines merge top to bottom; later lines override
  earlier ones for the same key.
- A blank line breaks attachment for `# toml-fmt:` directives.
- On `[[array_of_tables]]` blocks:
  - A `# toml-fmt:` directive directly above the **first** element (index `0`)
    applies to the entire group.
  - A `# toml-fmt:` directive directly above element index `> 0` applies only
    to that element.
- Explicit CLI flags override Comment Directives. Because CLI defaults are not
  recorded as overrides, passing `--table-depth 1` overrides a directive, while
  omitting `--table-depth` lets the directive win over `toml-fmt.toml`.

## Behavior of `disabled = true`

- **Document level (`#:toml-fmt disabled = true`):** When no explicit CLI
  override flag is passed, `toml-fmt` returns the input unchanged after parsing
  (and v1.0.0 validation, if requested) and directive validation. Invalid
  directive syntax still exits `3`.
- **With explicit CLI overrides:** When any formatting flag is passed on the
  CLI, config-file settings are suppressed and only the explicit CLI overrides
  run (alongside `end_of_line = "auto"` and existing final-newline behavior
  unless overridden on the CLI).
- **Table/entry level:** Suppresses config-file reshaping, quoting, and sorting
  for that scope while keeping explicit CLI flags active.
