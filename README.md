# toml-fmt

[![Copier](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/copier-org/copier/refs/heads/master/img/badge/black-badge.json)](https://github.com/copier-org/copier)

A general-purpose Rust TOML formatter CLI targeting **TOML v1.1.0** by default,
built on `toml_edit` for comment-preserving structural edits.

## CLI Usage

`toml-fmt` writes formatted TOML to **stdout** by default for both stdin and
file arguments. Pass `-i` / `--in-place` to rewrite files atomically via a
same-directory temporary file and rename.

```sh
toml-fmt config.toml                # print formatted TOML to stdout
cat config.toml | toml-fmt          # read from stdin
toml-fmt -                          # explicit stdin
toml-fmt -i config.toml             # rewrite atomically in place
toml-fmt --check .                  # exit 1 if any .toml file needs formatting
toml-fmt --diff config.toml         # print unified diff and exit 1 if changed
toml-fmt --config custom.toml .     # use an explicit config file
toml-fmt --toml-version v1.0.0 .    # validate and emit strict TOML v1.0.0
toml-fmt -- -dash-prefixed.toml     # option terminator for leading-dash paths
toml-fmt init                       # write a commented starter config file
toml-fmt migrate                    # preview sorting config/directive migration
toml-fmt completion zsh             # print a shell completion script
```

Other standard flags: `-h` / `--help` and `-V` / `--version`. Value-taking
boolean formatting flags accept `=true` / `=false` (e.g.,
`--collapse-empty-tables=false`); passing one without `=<BOOL>` sets it to
`true`. Presence-only switches such as `--check`, `--diff`, and `--in-place`
are enabled by their presence and cannot be disabled with `=false`. See the CLI
reference for the `completion`, `init`, and `migrate` subcommands.

Diagnostics are written to stderr prefixed with `toml-fmt:` (respecting
`NO_COLOR` and TTY detection).

### Exit Codes

| Code | Meaning                                                             |
| ---- | ------------------------------------------------------------------- |
| `0`  | Success, or all inputs already formatted                            |
| `1`  | One or more inputs need formatting under `--check` or `--diff`      |
| `2`  | CLI usage error (invalid flag or argument, `--in-place` with stdin) |
| `3`  | Parse, config, directive, or IO error                               |

## Configuration

### Discovery and Precedence

Without `--config`, settings resolve from lowest to highest precedence:

1. Built-in defaults
2. XDG user config (`$XDG_CONFIG_HOME/toml-fmt/config.toml`, falling back to
   `$HOME/.config/toml-fmt/config.toml`)
3. `.editorconfig` (unless `respect_editorconfig = false`; walking upward,
   supports `indent_style`, `indent_size`, `tab_width`, `end_of_line`,
   `insert_final_newline`, `trim_trailing_whitespace`, `max_line_length`,
   `root`, and `unset`)
4. Project config (walking upward: `.config/toml-fmt.toml` preferred, or
   `toml-fmt.toml`)
5. **Comment Directives** in the TOML file
6. Explicit CLI flags

Explicit CLI flags override Comment Directive settings, except options listed
in a **Disable Mask** (`disable-file` or `disable`).

When `--config <PATH>` is passed, XDG and project config discovery are skipped.
Unknown keys and invalid values in config files fail with exit code `3`.

### Core Options and Defaults

All TOML config keys use `snake_case`; matching scalar CLI flags use `kebab-case`.
Array-of-Tables Sort Rules have no CLI flag.

| Config key                 | CLI flag                     | Default    | Notes                                                       |
| -------------------------- | ---------------------------- | ---------- | ----------------------------------------------------------- |
| `toml_version`             | `--toml-version`             | `"v1.1.0"` | `"v1.0.0"` or `"v1.1.0"`                                    |
| `indent_style`             | `--indent-style`             | `"space"`  | `"space"` or `"tab"`                                        |
| `indent_size`              | `--indent-size`              | `2`        | Positive integer or `"tab"` (uses `tab_width`)              |
| `tab_width`                | `--tab-width`                | `2`        | Positive integer; defaults to numeric `indent_size`, else 2 |
| `max_line_length`          | `--max-line-length`          | `80`       | Positive integer or `"off"` (disables wrapping)             |
| `respect_editorconfig`     | `--respect-editorconfig`     | `true`     | Set `false` to ignore `.editorconfig` completely            |
| `end_of_line`              | `--end-of-line`              | `"auto"`   | `"auto"`, `"lf"`, or `"crlf"`                               |
| `insert_final_newline`     | `--insert-final-newline`     | `true`     | Single trailing newline for non-empty output                |
| `trim_trailing_whitespace` | `--trim-trailing-whitespace` | `false`    | Preserves whitespace inside multiline strings               |
| `array_trailing_comma`     | `--array-trailing-comma`     | `true`     | Trailing comma on multiline arrays                          |
| `table_blank_lines`        | `--table-blank-lines`        | `1`        | Blank lines between table blocks                            |
| `allowed_blank_lines`      | `--allowed-blank-lines`      | `2`        | Max consecutive blank lines elsewhere                       |
| `align_entries`            | `--align-entries`            | `false`    | Align `=` across consecutive entries                        |
| `align_comments`           | `--align-comments`           | `false`    | Align trailing `#` comments                                 |
| `ignore_files`             | —                            | `[]`       | Skip matching files; later `!` patterns un-ignore           |

`respect_editorconfig` resolves across `defaults -> XDG -> project (or --config) -> CLI`
before `.editorconfig` is applied, so setting it to `false` discards all
`.editorconfig` properties. Obsolete `indent_width` / `line_width` keys and
flags are rejected.

## Table Depth, Collapse, and Expansion

`expand.table_depth` and `collapse.table_depth` count key segments from the
document root (`0` is root, `[a]` is `1`, `[a.b]` is `2`, `[a.b.c]` is `3`).
When both are unset and no `expand.tables` or `collapse.tables` path overrides
apply, existing table/dotted-key shapes are preserved. When both depths are set,
`expand.table_depth <= collapse.table_depth` is required.

| Config key                         | CLI flag                             | Default | Notes                                                                           |
| ---------------------------------- | ------------------------------------ | ------- | ------------------------------------------------------------------------------- |
| `expand.table_depth`               | `--expand-table-depth`               | unset   | Expand dotted keys at or below this depth into `[table]` headers                |
| `expand.inline_tables`             | `--expand-inline-tables`             | `false` | Expand eligible inline tables into `[table]` headers                            |
| `expand.empty_inline_tables`       | `--expand-empty-inline-tables`       | `false` | Expand empty `{}` inline tables into empty `[name]` headers                     |
| `expand.nested_inline_tables`      | `--expand-nested-inline-tables`      | `true`  | Recurse nested inline tables while they remain eligible to expand               |
| `expand.explicit_inline_tables`    | `--expand-explicit-inline-tables`    | `false` | Expand `expand.tables` inline tables while `expand.inline_tables` is false      |
| `collapse.table_depth`             | `--collapse-table-depth`             | unset   | Collapse tables deeper than this depth into dotted keys                         |
| `collapse.arrays_of_tables`        | `--collapse-arrays-of-tables`        | `false` | Fold `[[...]]` beyond `collapse.table_depth` into inline-table arrays           |
| `collapse.empty_tables`            | `--collapse-empty-tables`            | `true`  | Fold empty leaf tables beyond `collapse.table_depth` into `name = {}`           |
| `collapse.skip_on_max_line_length` | `--skip-collapse-on-max-line-length` | `false` | Keep header if any collapsed `key = value` entry would exceed `max_line_length` |
| `collapse.commented_only_tables`   | `--collapse-commented-only-tables`   | `false` | Allow collapsing tables that contain only comments                              |

Path lists `expand.tables` and `collapse.tables` are allowed inside
`[override."<path-or-glob>"]` blocks, on the CLI (`--expand-tables` and
`--collapse-tables`, repeatable or comma-separated), and in Comment Directives.
They are disallowed in `[default]` and bare top-level shorthand.

Within each layer, the deepest matching ancestor path wins. Across matching
`[override."..."]` blocks and config layers, lists concatenate and exact
same-path ties favor the later override / higher layer; within a single block,
`collapse.tables` wins ties.

## Sorting

| Config key              | CLI flag                  | Default           | Notes                                        |
| ----------------------- | ------------------------- | ----------------- | -------------------------------------------- |
| `sort.keys`             | `--sort-keys`             | `false`           | Sort keys inside tables                      |
| `sort.tables`           | `--sort-tables`           | `false`           | Sort `[table]` and `[[...]]` sections        |
| `sort.arrays`           | `--sort-arrays`           | `false`           | Sort array elements                          |
| `sort.inline_tables`    | `--sort-inline-tables`    | `false`           | Sort keys inside inline tables               |
| `sort.method`           | `--sort-method`           | `"lexicographic"` | `"lexicographic"` or `"version_sort"`        |
| `sort.table_keys_order` | `--sort-table-keys-order` | `"ascending"`     | `"ascending"`, `"descending"`, or `"schema"` |
| `sort_keys`             | `--sort-keys`             | `false`           | Deprecated alias for `sort.keys`             |
| `sort_tables`           | `--sort-tables`           | `false`           | Deprecated alias for `sort.tables`           |
| `sort_arrays`           | `--sort-arrays`           | `false`           | Deprecated alias for `sort.arrays`           |
| `sort_inline_tables`    | `--sort-inline-tables`    | `false`           | Deprecated alias for `sort.inline_tables`    |
| `sort_method`           | `--sort-method`           | `"lexicographic"` | Deprecated alias for `sort.method`           |

Put these keys in `[sort]`, `[default.sort]`, or `[override."...".sort]`.
In 0.3.0 the flat aliases `sort_keys`, `sort_tables`, `sort_arrays`,
`sort_inline_tables`, and `sort_method` still parse and warn on stderr.
0.4.0 rejects those aliases. `toml-fmt migrate` rewrites them.

`sort.table_keys_order = "schema"` uses built-in Schema Order for files named
`pyproject.toml` or `Cargo.toml`. Other names and stdin fall back to
`sort.method`. The setting chooses order only; it does not enable sorting.

`version_sort` uses the `tombi` / Rust Style Guide chunk order: version
operators, separators (`_` and `-` equal, ahead of alphanumerics),
arbitrary-precision numeric chunks (leading-zero count is the final tiebreak,
with more leading zeros sorting earlier), and case-sensitive text chunks.

When sorting arrays, cross-type values sort with a deterministic, strictly
transitive order:
`Boolean < Number (Integer/Float numerically, NaN last) < Datetime < String <
Array < InlineTable`. Within Datetime, kinds sort as Local Date < Local
Date-Time < Offset Date-Time < Local Time. Values of the same kind compare
chronologically across space/`T` delimiters, and timezone offsets compare as
UTC.

### File Overrides and Array-of-Tables Sort Rules

Group defaults under `[default]` (or use bare top-level keys as shorthand, never
mixed with `[default]`) and scope per-file settings with
`[override."<path-or-glob>"]`, evaluated in top-to-bottom source order. Target
specific `[[...]]` blocks with `[[sort.array_of_tables]]`:

```toml
[[override."Cargo.toml".sort.array_of_tables]]
path = "$.dependencies"
by = "first_key" # default; or an explicit key name
order = "ascending" # default; or "descending"
method = "version_sort" # optional; inherits sort.method
```

- Patterns in `[override."<path-or-glob>"]` containing `/` resolve relative
  to the config file's directory (the parent of `.config/` when the config is
  `.config/toml-fmt.toml`); patterns without `/` match the basename. Stdin never
  matches `[override."..."]`.
- `files` is disallowed inside `[override."..."]` and `sort.array_of_tables`.
- `ignore_files` concatenates across `[default]`, matching overrides, and
  XDG -> project (or explicit `--config`) layers. Stdin is never ignored.
  Matching files are skipped completely in stdout, `--check`, `--diff`, and `-i`.
- `path`: JSONPath subset supporting `$`, `.name`, `['name']`, `[*]`, and `.*`.
- `by`: defaults to `"first_key"`, capturing each element's first key as
  written in source before `sort_keys` runs. Missing explicit keys fall back to
  the block's alphabetically first key; non-scalars and empty tables trail in
  source order.
- Later matching override rules prepend ahead of earlier matching overrides and
  `[default]` rules so the first matching rule wins.

## Quoting

| Config key    | CLI flag        | Default      | Notes                                                                       |
| ------------- | --------------- | ------------ | --------------------------------------------------------------------------- |
| `quote.keys`  | `--quote-keys`  | `"preserve"` | `"preserve"` or `"remove"` bare-safe ASCII keys (`[A-Za-z0-9_-]+`)          |
| `quote.style` | `--quote-style` | `"preserve"` | `"preserve"`, `"double"`, or `"single"` for string values and non-bare keys |

String values are never unquoted.

## Comment Directives

Override config files per document or scope using **Comment Directives**
(`# toml-fmt: <key = value, ...>`):

- **Document level:** in the leading comment block separated from the first
  TOML content by at least one blank line. `disable-file` is document-level only
  and is valid anywhere in the leading comment block before the first TOML
  content token (no separating blank line required), and rejected after TOML
  content.
- **Value/header level:** directly above a key, table, array, or `[[...]]`
  header with no separating blank line. For ordinary formatting directives,
  placing one directly above the first `[[...]]` element applies to the group,
  and placing one above element index `> 0` applies only to that element.
  `disable` is node-level only: above a `[table]` it covers the table
  subtree, and above a `[[...]]` element it covers only that element (never the
  group), with no blank line between them.

An element with an element-scoped directive stays in its original position
while Array-of-Tables Sort Rules reorder the other elements.

Leading `#:` header comments (such as `#:schema`) stay anchored at the top of
the file across sorting and table reshaping.

Supported keys: `sort.array_tables_order`, `sort.table_keys_order` (`schema`
is valid here), `sort.method` (alias
`method`; `sort_method` warns in 0.3.0), `expand.table_depth`, `collapse.table_depth`, `expand.tables`,
`collapse.tables`, `expand.inline_tables`, `collapse.arrays_of_tables`,
`collapse.empty_tables`, `collapse.skip_on_max_line_length`,
`collapse.commented_only_tables`, `quote.keys`, `quote.style`, `disable-file`,
and `disable`. Explicit CLI flags override matching directive settings.
`expand.empty_inline_tables`, `expand.nested_inline_tables`, and
`expand.explicit_inline_tables` are Disable Mask names only.

`disable-file = ["sort.keys", "quote.style"]` in the leading comment block before
the first TOML content token applies a **Disable Mask** to the whole
file. `disable = [...]` directly above a key, `[table]`, or `[[...]]`
element applies the mask only to that node: one entry, a whole table subtree,
or one element of an array-of-tables group. See the Comment Directives reference
for the valid option names. `all` disables every formatter option in
document-level `disable-file`; in node-level `disable`, it disables every node-scoped
option, while file-level options (`end_of_line`, `insert_final_newline`, and
`trim_trailing_whitespace`) remain controlled only by `disable-file`.
Masks combine by union down child scopes, and explicit CLI flags cannot
re-enable a disabled option. TOML syntax, Comment Directive syntax, and the
requested TOML version are still validated.

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md) for setup, checks, and the contribution workflow.
