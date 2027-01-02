---
description: Syntax, placement, supported keys, Disable Masks, scoping rules, and CLI override behavior for # toml-fmt: Comment Directives.
title: Comment Directives Reference
---

For Before/After examples of every Comment Directive and Disable Mask, see
[Comment Directive examples](/toml-fmt/reference/comment-directive-examples/).

## Syntax

Comment Directives use TOML inline-table syntax without the outer `{` and `}`.

| Scope           | Prefix                           | Required placement                                                                                                                  |
| --------------- | -------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Document        | `# toml-fmt: <key = value, ...>` | Leading comment block separated by at least one blank line from the first TOML node (`disable-file` needs no separating blank line) |
| Value or header | `# toml-fmt: <key = value, ...>` | Contiguous comment block directly above a key, `[table]`, or `[[...]]` header                                                       |

Whitespace between `#` and `toml-fmt:` is optional.

Invalid syntax, unknown keys, empty directive bodies, invalid formatter option names,
and misplaced `disable-file` or `disable` fail with exit code `3`. Leading `#:`
header comments (such as `#:schema`, `#:tombi`, or `#:taplo`) are not parsed as
`toml-fmt` directives and stay anchored at the top of the file across sorting and
table reshaping.

## Supported keys

| Key                                                                                                                | Type             | Valid values                              | Notes                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| ------------------------------------------------------------------------------------------------------------------ | ---------------- | ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [`sort.array_tables_order`](/toml-fmt/reference/comment-directive-examples/sort-array-tables-order/)               | string           | `"ascending"`, `"descending"`             | Orders `[[...]]` elements. Written as `sort.array_tables_order = "..."` or `sort = { array_tables_order = "..." }`. A document directive still sorts `[[...]]` groups that have no matching rule. `array_tables_order` still works in 0.3.0 and warns.                                                                                                                                                                                                                                                                                     |
| [`sort.table_keys_order`](/toml-fmt/reference/configuration-examples/sort-table-keys-order/)                       | string           | `"ascending"`, `"descending"`, `"schema"` | Orders keys inside the target table. `schema` uses Schema Order for `pyproject.toml` and `Cargo.toml`. On a document directive, also sets `sort.keys = true` unless `--sort-keys` is passed on the CLI or `sort.keys` is disabled by a Disable Mask. On a table, the directive sorts that table even when `sort.keys` is false. On an entry, it also sorts keys inside that entry's inline tables. Written as `sort.table_keys_order = "..."` or `sort = { table_keys_order = "..." }`. `table_keys_order` still works in 0.3.0 and warns. |
| [`sort.method`](/toml-fmt/reference/configuration-examples/sort-method/)                                           | string           | `"lexicographic"`, `"version_sort"`       | Alias: `method`. `sort_method` still works in 0.3.0 and warns; 0.4.0 rejects it. Mixing `sort_method` with `sort.method` in one file exits `3`.                                                                                                                                                                                                                                                                                                                                                                                            |
| [`expand.table_depth`](/toml-fmt/reference/configuration-examples/expand-table-depth/)                             | integer          | Non-negative integer (`>= 0`)             | Overrides `expand.table_depth`. Written as `expand.table_depth = 1` or `expand = { table_depth = 1 }`. Must be `<= collapse.table_depth` when both set.                                                                                                                                                                                                                                                                                                                                                                                    |
| [`expand.inline_tables`](/toml-fmt/reference/configuration-examples/expand-inline-tables/)                         | boolean          | `true`, `false`                           | Overrides `expand.inline_tables`. Written as `expand.inline_tables = true` or `expand = { inline_tables = true }`. CLI `--expand-inline-tables` overrides this directive.                                                                                                                                                                                                                                                                                                                                                                  |
| [`collapse.table_depth`](/toml-fmt/reference/configuration-examples/collapse-table-depth/)                         | integer          | Non-negative integer (`>= 0`)             | Overrides `collapse.table_depth`. Written as `collapse.table_depth = 1` or `collapse = { table_depth = 1 }`.                                                                                                                                                                                                                                                                                                                                                                                                                               |
| [`expand.tables`](/toml-fmt/reference/configuration-examples/expand-tables/)                                       | array of strings | Valid TOML key paths                      | Always emit these paths as `[table]` headers.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| [`collapse.tables`](/toml-fmt/reference/configuration-examples/collapse-tables/)                                   | array of strings | Valid TOML key paths                      | Always collapse these paths into dotted keys.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| [`collapse.arrays_of_tables`](/toml-fmt/reference/configuration-examples/collapse-arrays-of-tables/)               | boolean          | `true`, `false`                           | Fold `[[...]]` deeper than `collapse.table_depth` into inline-table arrays.                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| [`collapse.empty_tables`](/toml-fmt/reference/configuration-examples/collapse-empty-tables/)                       | boolean          | `true`, `false`                           | Fold empty leaf tables deeper than `collapse.table_depth` into `name = {}`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| [`collapse.skip_on_max_line_length`](/toml-fmt/reference/configuration-examples/collapse-skip-on-max-line-length/) | boolean          | `true`, `false`                           | Skip collapsing a table when a collapsed `key = value` entry would exceed `max_line_length`.                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| [`collapse.commented_only_tables`](/toml-fmt/reference/configuration-examples/collapse-commented-only-tables/)     | boolean          | `true`, `false`                           | Allow collapsing tables that contain only comments.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| [`quote.keys`](/toml-fmt/reference/configuration-examples/quote-keys/)                                             | string           | `"preserve"`, `"remove"`                  | Written as `quote.keys = "..."` or `quote = { keys = "..." }`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| [`quote.style`](/toml-fmt/reference/configuration-examples/quote-style/)                                           | string           | `"preserve"`, `"double"`, `"single"`      | Written as `quote.style = "..."` or `quote = { style = "..." }`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| [`disable-file`](/toml-fmt/reference/comment-directive-examples/disable-file/)                                     | array of strings | Formatter option names or `"all"`         | Document-level only (leading comment block before any TOML content). Applies a Disable Mask to the whole file.                                                                                                                                                                                                                                                                                                                                                                                                                             |
| [`disable`](/toml-fmt/reference/comment-directive-examples/disable/)                                               | array of strings | Formatter option names or `"all"`         | Node-level only. Applies a Disable Mask only to the immediately following node.                                                                                                                                                                                                                                                                                                                                                                                                                                                            |

## Scoping rules

- Multiple consecutive directive lines merge top to bottom; later lines override
  earlier ones for the same setting. Disable Masks combine by union.
- A blank line breaks attachment for `# toml-fmt:` directives.
- On `[[array_of_tables]]` blocks:
  - A `# toml-fmt:` directive directly above the **first** element (index `0`)
    applies to the entire group.
  - A `# toml-fmt:` directive directly above element index `> 0` applies only
    to that element.
  - `disable` is the exception: above a `[[...]]` element it applies
    only to that element, never the whole group.
- An element with an element-scoped directive (`disable` or an
  ordinary directive above element index `> 0`) stays in its original position
  while an Array-of-Tables Sort Rule reorders the other elements. This keeps the
  directive attached to its element across runs.
- Explicit CLI flags override Comment Directive formatting settings, except
  options listed in a Disable Mask. Because CLI defaults are not recorded as
  overrides, passing `--expand-table-depth 1` or `--collapse-table-depth 1`
  overrides a directive, while omitting those flags lets the directive win over
  `toml-fmt.toml`.

## Disable Mask option names

`disable-file` and `disable` take an array of formatter option names.
In `disable-file`, `all` disables every formatter option. In node-level
`disable`, it disables every node-scoped option. An empty array
disables nothing.
`toml_version` is always validated, so it is not accepted in a mask.
`sort.method` selects the comparison method for active sorting passes.
Disabling it ignores CLI and directive method overrides for that scope: table
and entry scopes keep the config-file `sort.method`, while an array-of-tables
group keeps the matched rule's `method` when set or falls back to the
config-file `sort.method`.
`end_of_line`, `insert_final_newline`, and `trim_trailing_whitespace` apply to
the whole file and are rejected as individual entries inside node-level `disable`.

| Option                                                                           | Effect when disabled                                                                                                                   |
| -------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `indent_style`, `indent_size`, `tab_width`                                       | Preserve existing indentation on multiline arrays and inline tables. Newly wrapped values fall back to the configured style and width. |
| `max_line_length`                                                                | Keep the existing single-line or multiline layout of arrays and inline tables; do not wrap or collapse by width.                       |
| `end_of_line`                                                                    | Preserve the input line ending style detected from the source. `disable-file` only.                                                    |
| `insert_final_newline`                                                           | Preserve whether the input ended with a newline. `disable-file` only.                                                                  |
| `array_trailing_comma`                                                           | Keep the source trailing-comma state when an array is multiline.                                                                       |
| `table_blank_lines`                                                              | Preserve existing blank lines before table headers.                                                                                    |
| `allowed_blank_lines`                                                            | Preserve consecutive blank lines.                                                                                                      |
| `align_entries`, `align_comments`                                                | Skip that alignment. A disabled entry breaks alignment groups for that option.                                                         |
| `expand.table_depth`, `collapse.table_depth`, `expand.tables`, `collapse.tables` | Ignore that reshape trigger at the scope.                                                                                              |
| `expand.inline_tables`                                                           | Do not expand inline tables. A Disable Mask beats `--expand-inline-tables`.                                                            |
| `expand.empty_inline_tables`                                                     | Do not expand empty `{}` inline tables. Disable Mask only.                                                                             |
| `expand.nested_inline_tables`                                                    | Do not recurse nested inline tables. Disable Mask only.                                                                                |
| `expand.explicit_inline_tables`                                                  | Do not expand `expand.tables` inline tables while inline expansion is off. Disable Mask only.                                          |
| `collapse.arrays_of_tables`                                                      | Do not fold `[[...]]` blocks into inline-table arrays.                                                                                 |
| `collapse.empty_tables`                                                          | Do not fold empty leaf tables into `name = {}`.                                                                                        |
| `collapse.commented_only_tables`                                                 | Do not collapse tables that contain only comments.                                                                                     |
| `collapse.skip_on_max_line_length`                                               | Turn off the line-width skip rule so collapse can proceed.                                                                             |
| `sort.keys`, `sort.tables`, `sort.arrays`, `sort.inline_tables`                  | Skip that sorting pass for the scope.                                                                                                  |
| `sort.table_keys_order`                                                          | Keep ascending order for that scope, ignoring `schema`, `descending`, and CLI or directive overrides.                                  |
| `sort.array_tables_order`                                                        | Skip reordering the `[[...]]` group completely (preserving source order).                                                              |
| `sort.method`                                                                    | Ignore CLI and directive `sort.method` overrides for the scope (table/entry keep config `sort.method`; AOT keeps rule or config).      |
| `quote.keys`, `quote.style`                                                      | Preserve key quoting or quote style for the scope.                                                                                     |
| `trim_trailing_whitespace`                                                       | Skip trailing-whitespace trimming. `disable-file` only.                                                                                |
| `all`                                                                            | Disable every option listed above in `disable-file`; in node-level `disable`, disable every node-scoped option.                        |

## Behavior of `disable-file` and `disable`

`disable-file = ["all"]` in the leading comment block returns the input unchanged
after parsing, v1.0.0 validation (when requested), and Comment Directive
validation. `--check` and `--diff` report no changes, and `--in-place` writes
nothing. Invalid TOML syntax, v1.0.0 violations, and invalid Comment Directives
still exit `3`.

A partial mask disables only the listed transformations. Enabled options still
run for the same scope and for sibling nodes. Masks combine by union down child
scopes, and there is no re-enable syntax. Explicit CLI flags cannot re-enable a
disabled option.

Each disabled option acts as a barrier for its matching pass. For example, an
entry with `sort.keys` disabled keeps its position while enabled siblings sort,
and a table with `collapse.table_depth` disabled is not collapsed while enabled
sibling tables still reshape. Alignment groups break at a disabled entry.

- **`disable-file` (whole file):** valid anywhere in the leading comment block
  before the first TOML content token (no separating blank line required).
  Placing `disable-file` after any TOML content token fails with exit code `3`.
- **`disable` (next node):** must be directly above a key-value entry,
  `[table]`, or `[[...]]` element. It covers the entry, the whole table subtree,
  or only that array-of-tables element. A blank line between the directive and
  the node, or placing `disable` at EOF, fails with exit code `3` and points to
  `disable-file`.
