---
description: Index of Before/After examples for Comment Directives and Disable Masks.
title: Comment Directive examples
---

Each example shows the config snippet, **Before** input with `# toml-fmt:` lines,
and **After** output from the current `toml-fmt` binary. For syntax, scoping
rules, and valid option names, see the
[Comment Directives Reference](/toml-fmt/reference/comment-directives/) and the
[Comment Directives guide](/toml-fmt/guides/comment-directives/).

Examples use dotted directive syntax (`expand.table_depth = 1`,
`quote.keys = "remove"`, `sort.method = "version_sort"`). The inline-table form
(`expand = { table_depth = 1 }`) sets the same directive keys.

## Document-block versus attached-node placement

- **Document block**: place an ordinary formatting `# toml-fmt:` directive in
  the leading comment block separated by at least one blank line from the first
  TOML node. `disable-file` applies to the whole file anywhere in that leading
  comment block without requiring a blank line.
- **Attached node**: place `# toml-fmt:` directly above a key, `[table]`, or
  `[[...]]` header with no blank line between the directive and the node.
  `disable` applies only to that attached node.

See the [Comment Directives Reference](/toml-fmt/reference/comment-directives/#scoping-rules)
for `[[...]]` group versus element scope and merge order.

## Directive-only keys and Disable Masks

- [`sort.array_tables_order`](/toml-fmt/reference/comment-directive-examples/sort-array-tables-order/)
- [`disable-file`](/toml-fmt/reference/comment-directive-examples/disable-file/)
- [`disable`](/toml-fmt/reference/comment-directive-examples/disable/)

## Directives matching configuration options

Comment Directives that override a configuration option have their Before/After
sections on the matching
[Configuration examples](/toml-fmt/reference/configuration-examples/) page:

- [`sort.method`](/toml-fmt/reference/configuration-examples/sort-method/#comment-directive-document-scope) (alias: `method`)
- [`sort.table_keys_order`](/toml-fmt/reference/configuration-examples/sort-table-keys-order/#comment-directive-document-scope)
- [`expand.table_depth`](/toml-fmt/reference/configuration-examples/expand-table-depth/#comment-directive-document-scope)
- [`expand.inline_tables`](/toml-fmt/reference/configuration-examples/expand-inline-tables/#comment-directive-document-scope)
- [`expand.tables`](/toml-fmt/reference/configuration-examples/expand-tables/#comment-directive-document-scope)
- [`collapse.table_depth`](/toml-fmt/reference/configuration-examples/collapse-table-depth/#comment-directive-document-scope)
- [`collapse.arrays_of_tables`](/toml-fmt/reference/configuration-examples/collapse-arrays-of-tables/#comment-directive-document-scope)
- [`collapse.empty_tables`](/toml-fmt/reference/configuration-examples/collapse-empty-tables/#comment-directive-document-scope)
- [`collapse.skip_on_max_line_length`](/toml-fmt/reference/configuration-examples/collapse-skip-on-max-line-length/#comment-directive-document-scope)
- [`collapse.commented_only_tables`](/toml-fmt/reference/configuration-examples/collapse-commented-only-tables/#comment-directive-document-scope)
- [`collapse.tables`](/toml-fmt/reference/configuration-examples/collapse-tables/#comment-directive-document-scope)
- [`quote.keys`](/toml-fmt/reference/configuration-examples/quote-keys/#comment-directive-document-scope)
- [`quote.style`](/toml-fmt/reference/configuration-examples/quote-style/#comment-directive-document-scope)
