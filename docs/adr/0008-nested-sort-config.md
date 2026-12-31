# Nest scalar sort settings under `[sort]` and deprecate flat `sort_*` keys

Status: accepted

Scalar sort settings live in `[sort]`, `[default.sort]`, and
`[override."<path-or-glob>".sort]` as `keys`, `tables`, `arrays`,
`inline_tables`, and `method`, beside the existing `array_of_tables` rules.
Bare `[sort]` remains shorthand for `[default.sort]` when `[default]` is
absent. Mixing `[default]` with bare top-level keys stays rejected.

This supersedes the part of
[ADR 0007](./0007-file-overrides-and-editorconfig-parity.md) that describes
`[sort]` as holding only Array-of-Tables Sort Rules.

Resolved `Config` and `PartialConfig` stay flat (`sort_keys`, `sort_method`,
and the other scalar fields, plus `sort.array_of_tables`). Serde maps the
nested config keys onto those fields. Nesting the resolved Rust config is a
later refactor and is not required for the file layout.

CLI flags stay `--sort-keys`, `--sort-tables`, `--sort-arrays`,
`--sort-inline-tables`, and `--sort-method`. `--sort-table-keys-order` and
`--sort-array-tables-order` set order only.

Comment Directive and Disable Mask names are `sort.keys`, `sort.tables`,
`sort.arrays`, `sort.inline_tables`, and `sort.method`. The directive alias
`method` remains valid for `sort.method`. Comment Directive and Disable Mask
names for the order settings are `sort.table_keys_order` and
`sort.array_tables_order`. `table_keys_order` and `array_tables_order` still
parse in 0.3.0 and warn. Disabling `sort.method` ignores CLI and
directive method overrides for that scope and keeps the config-file method.
This supersedes the ADR 0006 statement that `sort_method` is not a mask name.

## Deprecation window

The crate is `0.2.1` on this change's base. In `0.3.0`, flat `sort_*` config
keys and the old directive and mask names still parse and warn on stderr.
Mixing a flat key with the matching nested key in the same table exits `3`.
Mixing an old name and the matching new name in one file's directives or
masks exits `3`. In `0.4.0`, leftover flat keys and old directive or mask
names fail with exit `3`.

`toml-fmt migrate` with no paths rewrites config files. `toml-fmt migrate
PATH...` rewrites deprecated directive and Disable Mask names in those TOML
files. Dry-run is the default. `--write` applies the rewrite. A table or file
that already has both the old name and the matching new name is a conflict:
migrate reports it and does not write.

## Considered Options

- **Keep scalar sort keys flat.** Rejected because `[quote]`, `[expand]`, and
  `[collapse]` already group related settings, and `[default]` otherwise
  splits scalar sort keys from `array_of_tables`.
- **Reject flat keys immediately.** Rejected for one minor release so existing
  configs keep working while users run `migrate`.
- **Nest scalar fields on resolved `Config`.** Rejected for this change so
  formatter internals and CLI overrides keep the current flat fields.
