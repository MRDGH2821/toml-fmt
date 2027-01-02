# Use `disable-file` and node-level `disable` option masks

Status: accepted

`# toml-fmt: disable-file = [...]` is a document-level **Comment Directive**
that applies a **Disable Mask** to the whole file. It is valid anywhere in the
leading comment block before the first TOML content token (no separating blank
line required) and rejected after TOML content. `# toml-fmt: disable = [...]`
is always node-level and attaches to the immediately following node: a key-value
entry, a whole `[table]` subtree, or one `[[...]]` element without affecting the
rest of the group. Placing `disable` with a separating blank line or at EOF is
an error pointing to `disable-file`. Each mask is an array of formatter option
names. `all` disables every formatter option in `disable-file` and every
node-scoped option in `disable`; an empty array disables nothing.

A disabled option takes precedence over config files and explicit CLI flags.
Masks combine by union down the scope chain. Each disabled option acts as a
barrier for its matching pass. For example, an entry with `sort.keys` disabled
keeps its position while enabled siblings sort, and a table with
`collapse.table_depth` disabled is not collapsed while enabled sibling tables
still reshape. Other formatter options still run.

Validation still runs: TOML syntax, Comment Directive syntax, and the requested
`toml_version` are checked. `toml_version` is validation-only and is not accepted in a mask.
Mask names for sort options are `sort.keys`, `sort.tables`, `sort.arrays`,
`sort.inline_tables`, `sort.method`, `sort.table_keys_order`, and
`sort.array_tables_order`; see
[ADR 0008](./0008-nested-sort-config.md). `end_of_line`, `insert_final_newline`, and `trim_trailing_whitespace` are
file-level passes and are rejected as individual entries inside node-level
`disable`.

Separating `disable-file` from `disable` avoids any scope collision while
keeping the common node-level directive concise. This follows the naming
pattern of `ryl`/`yamllint` (`disable-file`) and AST-scoped tools such as
Prettier, Biome, `rustc`/`rustfmt`, and ShellCheck.

## Considered Options

- **Boolean `disabled = true` at each scope.** Rejected because it cannot skip one pass while keeping the others, and `disabled` does not match the `disable` naming used by other formatter tools.
- **`disable` for file scope and `disable-next-node` for node scope.** Revised before shipping: `disable-file` makes file scope explicit and leaves shorter `disable` for the attached node scope.
- **`disable-next-line`.** Rejected because a TOML table spans multiple lines and nested headers. The directive targets the next node, including a whole table subtree.
- **Allow `disable-file` anywhere after TOML content.** Rejected to keep document-level directives anchored in the leading comment block like `ryl`/`yamllint`, Biome, and ShellCheck.
