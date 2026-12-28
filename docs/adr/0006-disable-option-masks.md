# Use `disable` option masks and `disable-next-node`

Status: accepted

`# toml-fmt: disable = [...]` is a document-level **Comment Directive**. It applies a
**Disable Mask** to the whole file. `# toml-fmt: disable-next-node = [...]` attaches to the
immediately following node: a key-value entry, a whole `[table]` subtree, or one `[[...]]`
element without affecting the rest of the group. Each mask is an array of formatter option
names. `all` disables every formatter option in a document mask and every node-scoped
option in a node mask; an empty array disables nothing.

A disabled option takes precedence over config files and explicit CLI flags. Masks combine
by union down the scope chain. Each disabled option acts as a barrier for its matching pass.
For example, an entry with `sort_keys` disabled keeps its position while enabled siblings
sort, and a table with `table_depth` disabled is not collapsed while enabled sibling tables
still reshape. Other formatter options still run.

Validation still runs: TOML syntax, Comment Directive syntax, and the requested `toml_version` are checked. `toml_version` is validation-only and `sort_method` selects a comparison method for sorting passes, so neither is accepted in a mask. `end_of_line`, `insert_final_newline`, and `trim_trailing_whitespace` are file-level passes and are rejected as individual entries inside `disable-next-node`.

This follows the naming pattern used by other tools: ESLint and Stylelint use `disable-next-line` comments with a list of rules, and Prettier's `prettier-ignore` targets the next syntax-tree node. TOML nodes can span multiple lines and tables contain entries, so `disable-next-node` is the accurate name.

## Considered Options

- **Boolean `disabled = true` at each scope.** Rejected because it cannot skip one pass while keeping the others, and `disabled` does not match the `disable` naming used by other formatter tools.
- **A single node-level `disable` key.** Rejected because `disable` would mix file scope and node scope. `disable-next-node` makes the target explicit.
- **`disable-next-line`.** Rejected because a TOML table spans multiple lines and nested headers. The directive targets the next node, including a whole table subtree.
