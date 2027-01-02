---
description: Upgrade configuration files, Comment Directives, and Disable Masks to the nested [sort] layout in toml-fmt 0.3.0.
title: Migrate to 0.3.0
---

`toml-fmt` `0.3.0` nests scalar sorting settings under `[sort]` and standardizes
the `sort.*` names for Comment Directives and Disable Masks. Deprecated flat
names still parse with a warning on stderr in `0.3.0` and will be rejected with
exit code `3` in `0.4.0`.

## Config file layout

Move scalar sort settings under `[sort]`, `[default.sort]`, or
`[override."<path-or-glob>".sort]`:

| Deprecated flat key  | New nested key       |
| -------------------- | -------------------- |
| `sort_keys`          | `sort.keys`          |
| `sort_tables`        | `sort.tables`        |
| `sort_arrays`        | `sort.arrays`        |
| `sort_inline_tables` | `sort.inline_tables` |
| `sort_method`        | `sort.method`        |

`sort.table_keys_order` also lives under `[sort]`. Setting
`sort.table_keys_order = "schema"` uses built-in Schema Order for
`pyproject.toml` and `Cargo.toml`; the default remains `ascending`, and
detecting those filenames does not enable sorting.

```toml
# Before
sort_keys = true
sort_method = "version_sort"

# After
[sort]
keys = true
method = "version_sort"
```

Mixing a deprecated flat key with its matching nested key in the same table
exits `3`.

## Comment Directives and Disable Masks

- **Disable Mask names** (for `disable-file` and `disable`): `sort.keys`,
  `sort.tables`, `sort.arrays`, `sort.inline_tables`, `sort.method`,
  `sort.table_keys_order`, and `sort.array_tables_order`.
- **Comment Directive keys**: `sort.method`, `sort.table_keys_order`, and
  `sort.array_tables_order` (the boolean sort passes remain config- and
  CLI-only). The directive alias `method` still means `sort.method`.
- Deprecated directive names `table_keys_order`, `array_tables_order`, and
  `sort_method` (plus deprecated mask names `sort_keys`, `sort_tables`,
  `sort_arrays`, `sort_inline_tables`, and `sort_method`) warn in `0.3.0`.
- Mixing an old name and its matching new name in one file's directives or
  masks exits `3`.

## Run `toml-fmt migrate`

Dry-run is the default for both config files and `PATH...` arguments; pass
`--write` to apply changes on disk:

```sh
# Preview and apply the resolved config file rewrite
toml-fmt migrate
toml-fmt migrate --write

# Preview and apply directive/mask rewrites in TOML files
toml-fmt migrate path/to/file.toml
toml-fmt migrate --write .
```

If any file or table in a `migrate` run already sets both an old name and its
matching new name, `migrate` reports the conflict and writes no files.
`toml-fmt migrate` leaves the current nested form
`sort = { table_keys_order = "..." }` unchanged.

See the [CLI reference](/toml-fmt/reference/cli/#migrate-sort-keys-and-directives-toml-fmt-migrate) for `--config`,
`--xdg`, and directory-walking details.
