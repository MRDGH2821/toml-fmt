# Use `[default]` + `[override."<path-or-glob>"]` File Overrides and 1:1 `.editorconfig` key parity

Status: accepted

`toml-fmt` structures configuration files around `[default]` and
`[override."<path-or-glob>"]` (**File Override**) tables, while still allowing
bare top-level keys (plus `[quote]`, `[sort]`, and `[[sort.array_of_tables]]`)
as shorthand for `[default]`. Scalar sort settings later moved into
`[sort]` / `[default.sort]`; see
[ADR 0008](./0008-nested-sort-config.md). Mixing `[default]` with bare top-level
keys/tables in the same file is rejected.

Each `[override."<path-or-glob>"]` key is a single non-empty path or glob
pattern (resolved against the config directory, or parent of `.config/` for
`.config/toml-fmt.toml`, with basename matching when a pattern has no `/`).
There is no `files` field inside an override table and no `!` negation inside
the key itself; narrower overrides are placed below broader globs. TOML
forbids duplicate keys. `expand.tables` and `collapse.tables` are disallowed in
`[default]` (and bare top-level shorthand) because they have no filename
context; they live in `[override."...".expand]` / `[override."...".collapse]`,
on the CLI, and in Comment Directives. Both `[default]` and `[override."..."]`
support `ignore_files` glob lists (supporting `!` negation) to skip formatting
matching files.

Reshape options are grouped under dedicated `[expand]` and `[collapse]` tables
(matching `[quote]` and `[sort]`), with bare top-level `[expand]` / `[collapse]`
allowed as shorthand when not using `[default]`. Single top-level `table_depth`
is replaced by optional `expand.table_depth` and `collapse.table_depth` (both
`>= 0`; must satisfy `expand.table_depth <= collapse.table_depth` when both are
set), enabling expand-only, collapse-only, and preserve-band modes without
shorthand-override ambiguities. `skip_collapse_on_line_width` becomes
`collapse.skip_on_max_line_length`, and Comment Directive / **Disable Mask**
names use matching dotted paths (`expand.table_depth`, `collapse.table_depth`,
`expand.inline_tables`, `collapse.empty_tables`, etc.).

Matching `[override."..."]` tables merge in source document order (not
alphabetical order and not glob-specificity order): scalar options use
later-wins replacement, `ignore_files` and `expand.tables` / `collapse.tables`
concatenate in document order (for reshape lists, deepest ancestor wins and
later override / higher layer wins exact same-path ties, while within a single
block `collapse.tables` wins ties), and **Array-of-Tables Sort Rules** drop
their own `files` field and prepend later matching override rules ahead of
earlier overrides and `[default]` so first-matching-rule-wins respects override
precedence.

Config keys match `.editorconfig` 1:1 in name and value domain: `indent_style`,
`indent_size` (positive integer or `"tab"`), `tab_width` (positive integer,
defaulting to `indent_size` when numeric or `2`), `max_line_length` (positive
integer or `"off"`), `end_of_line` (`"auto"`, `"lf"`, or `"crlf"`),
`insert_final_newline`, and `trim_trailing_whitespace` (replacing
`indent_width` / `line_width` and superseding the `trim_trailing_whitespace`
exclusion in [ADR 0004](./0004-serde-config-and-json-schema.md)).
`respect_editorconfig` (default `true`) resolves across
`defaults -> XDG -> project (or explicit --config) -> CLI` before `.editorconfig`
is applied, so disabling it discards `.editorconfig` entirely rather than
letting unset keys leak through.

## Considered Options

- **Keep flat unscoped `expand_tables` / `collapse_tables` or add `[[reshape.tables]]` separately.** Rejected because `[[sort.array_of_tables]]` already had its own `files` selector; consolidating file scoping into `[override."..."]` avoids multiple competing glob mechanisms.
- **`[[override]]` array of tables with `files = [...]`.** Rejected in favor of `[override."<path-or-glob>"]` map tables for cleaner syntax, single-pattern clarity, and duplicate-key prevention.
- **Forbid bare top-level keys in `toml-fmt.toml`.** Rejected in favor of allowing bare top-level shorthand for `[default]` while banning mixed files.
- **Keep `indent_width` / `line_width` and exclude `trim_trailing_whitespace`.** Rejected so `toml-fmt.toml` mirrors `.editorconfig` 1:1 without translation or missing knobs.
- **Replace `expand_tables` / `collapse_tables` per override.** Rejected in favor of concatenating matching blocks so layered overrides compose cleanly.
- **Keep single top-level `table_depth` or add it as a shorthand beside `expand.table_depth` / `collapse.table_depth`.** Rejected because splitting gives expand-only, collapse-only, and preserve-band modes without shorthand-conflict, band-reset, or `DisableMask`-overlap edge cases.
