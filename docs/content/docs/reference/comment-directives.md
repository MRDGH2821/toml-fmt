---
description: Syntax, placement, supported keys, Disable Masks, scoping rules, and CLI override behavior for # toml-fmt: Comment Directives.
title: Comment Directives Reference
---

## Syntax

Comment Directives use TOML inline-table syntax without the outer `{` and `}`.

| Scope           | Prefix                           | Required placement                                                                  |
| --------------- | -------------------------------- | ----------------------------------------------------------------------------------- |
| Document        | `# toml-fmt: <key = value, ...>` | Leading comment block separated by at least one blank line from the first TOML node |
| Value or header | `# toml-fmt: <key = value, ...>` | Contiguous comment block directly above a key, `[table]`, or `[[...]]` header       |

Whitespace between `#` and `toml-fmt:` is optional.

Invalid syntax, unknown keys, empty directive bodies, invalid formatter option names,
and misplaced `disable` or `disable-next-node` fail with exit code `3`. Leading `#:`
header comments (such as `#:schema`, `#:tombi`, or `#:taplo`) are not parsed as
`toml-fmt` directives and stay anchored at the top of the file across key and
table sorting and table reshaping. Exception: a leading `#:` line directly
above the first `[[...]]` element with no blank line moves with that element
when Array-of-Tables Sort Rules reorder the group; add a blank line after the
`#:` line to keep it anchored at the top.

## Supported keys

| Key                  | Type             | Valid values                         | Notes                                                                                                                                                                              |
| -------------------- | ---------------- | ------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `array_tables_order` | string           | `"ascending"`, `"descending"`        | Orders `[[...]]` elements.                                                                                                                                                         |
| `table_keys_order`   | string           | `"ascending"`, `"descending"`        | Orders keys inside the target table. On a document directive, also sets `sort_keys = true` unless `--sort-keys` is passed on the CLI or `sort_keys` is disabled by a Disable Mask. |
| `sort_method`        | string           | `"lexicographic"`, `"version_sort"`  | Alias: `method`.                                                                                                                                                                   |
| `table_depth`        | integer          | Non-negative integer (`>= 0`)        | Overrides Table Depth for the scope.                                                                                                                                               |
| `expand_tables`      | array of strings | Valid TOML key paths                 | Always emit these paths as `[table]` headers.                                                                                                                                      |
| `collapse_tables`    | array of strings | Valid TOML key paths                 | Always collapse these paths into dotted keys.                                                                                                                                      |
| `quote.keys`         | string           | `"preserve"`, `"remove"`             | Written as `quote.keys = "..."` or `quote = { keys = "..." }`.                                                                                                                     |
| `quote.style`        | string           | `"preserve"`, `"double"`, `"single"` | Written as `quote.style = "..."` or `quote = { style = "..." }`.                                                                                                                   |
| `disable`            | array of strings | Formatter option names or `"all"`    | Document-level only. Applies a Disable Mask to the whole file.                                                                                                                     |
| `disable-next-node`  | array of strings | Formatter option names or `"all"`    | Applies a Disable Mask only to the immediately following node.                                                                                                                     |

## Scoping rules

- Multiple consecutive directive lines merge top to bottom; later lines override
  earlier ones for the same setting. Disable Masks combine by union.
- A blank line breaks attachment for `# toml-fmt:` directives.
- On `[[array_of_tables]]` blocks:
  - A `# toml-fmt:` directive directly above the **first** element (index `0`)
    applies to the entire group.
  - A `# toml-fmt:` directive directly above element index `> 0` applies only
    to that element.
  - `disable-next-node` is the exception: above a `[[...]]` element it applies
    only to that element, never the whole group.
- Directive comments stay in their original position when an Array-of-Tables
  Sort Rule reorders a group, so an element-scoped directive can end up above a
  different element on a later run. Avoid element-level directives in groups
  that are reordered.
- Explicit CLI flags override Comment Directive formatting settings, except
  options listed in a Disable Mask. Because CLI defaults are not recorded as
  overrides, passing `--table-depth 1` overrides a directive, while omitting
  `--table-depth` lets the directive win over `toml-fmt.toml`.

## Disable Mask option names

`disable` and `disable-next-node` take an array of formatter option names.
In document-level `disable`, `all` disables every formatter option. In
`disable-next-node`, it disables every node-scoped option. An empty array
disables nothing.
`toml_version` is always validated and `sort_method` only selects the comparison
method for active sorting passes, so neither is accepted in a mask.
`end_of_line`, `insert_final_newline`, and `trim_trailing_whitespace` apply to
the whole file and are rejected as individual entries inside `disable-next-node`.

| Option                                                                                | Effect when disabled                                                                                                                   |
| ------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `indent_style`, `indent_width`                                                        | Preserve existing indentation on multiline arrays and inline tables. Newly wrapped values fall back to the configured style and width. |
| `line_width`                                                                          | Keep the existing single-line or multiline layout of arrays and inline tables; do not wrap or collapse by width.                       |
| `end_of_line`                                                                         | Preserve the input line ending style detected from the source. Document-level `disable` only.                                          |
| `insert_final_newline`                                                                | Preserve whether the input ended with a newline. Document-level `disable` only.                                                        |
| `array_trailing_comma`                                                                | Keep the source trailing-comma state when an array is multiline.                                                                       |
| `table_blank_lines`                                                                   | Preserve existing blank lines before table headers.                                                                                    |
| `allowed_blank_lines`                                                                 | Preserve consecutive blank lines.                                                                                                      |
| `align_entries`, `align_comments`                                                     | Skip that alignment. A disabled entry breaks alignment groups for that option.                                                         |
| `table_depth`, `expand_tables`, `collapse_tables`                                     | Ignore that reshape trigger at the scope.                                                                                              |
| `collapse_arrays_of_tables`                                                           | Do not fold `[[...]]` blocks into inline-table arrays.                                                                                 |
| `collapse_empty_tables`                                                               | Do not fold empty leaf tables into `name = {}`.                                                                                        |
| `collapse_commented_only_tables`                                                      | Do not collapse tables that contain only comments.                                                                                     |
| `skip_collapse_on_line_width`                                                         | Turn off the line-width skip rule so collapse can proceed.                                                                             |
| `sort_keys`, `sort_tables`, `sort_arrays`, `sort_inline_tables`, `array_tables_order` | Skip that sorting pass for the scope.                                                                                                  |
| `quote.keys`, `quote.style`                                                           | Preserve key quoting or quote style for the scope.                                                                                     |
| `trim_trailing_whitespace`                                                            | Skip trailing-whitespace trimming. Document-level `disable` only.                                                                      |
| `all`                                                                                 | Disable every option listed above in `disable`; in `disable-next-node`, disable every node-scoped option.                              |

## Behavior of `disable` and `disable-next-node`

`disable = ["all"]` in the document directive block returns the input unchanged
after parsing, v1.0.0 validation (when requested), and Comment Directive
validation. `--check` and `--diff` report no changes, and `--in-place` writes
nothing. Invalid TOML syntax, v1.0.0 violations, and invalid Comment Directives
still exit `3`.

A partial mask disables only the listed transformations. Enabled options still
run for the same scope and for sibling nodes. Masks combine by union down child
scopes, and there is no re-enable syntax. Explicit CLI flags cannot re-enable a
disabled option.

Each disabled option acts as a barrier for its matching pass. For example, an
entry with `sort_keys` disabled keeps its position while enabled siblings sort,
and a table with `table_depth` disabled is not collapsed while enabled sibling
tables still reshape. Alignment groups break at a disabled entry.

- **`disable` (whole file):** must be in the leading comment block separated
  from the first TOML node by at least one blank line. Placing `disable`
  directly above a node is an error; use `disable-next-node` instead.
- **`disable-next-node` (next node):** must be directly above a key-value entry,
  `[table]`, or `[[...]]` element. It covers the entry, the whole table subtree,
  or only that array-of-tables element. A blank line between the directive and
  the node, or placing it in the document block, is an error.
