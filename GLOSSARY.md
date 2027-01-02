# toml-fmt

A general-purpose TOML formatter CLI targeting TOML v1.1.0 with depth-limited table reshaping and targeted array-of-tables sorting.

## Language

**Table Depth**:
The number of key segments in a table path counted from the document root (root is `0`, `[a]` is `1`, `[a.b]` is `2`, `[a.b.c]` is `3`).
_Avoid_: Nesting level

**Table Collapse**:
Converting an eligible table header into dotted keys inside its nearest ancestor table at or within the configured target depth, or for a path matched by `collapse.tables`.
_Avoid_: Flattening, inlining

**Table Expansion**:
Converting dotted keys — and, when opted in, inline tables — into explicit `[table]` headers at or within the configured target Table Depth, or for a path matched by `expand.tables`.
_Avoid_: Unflattening, unfolding

**File Override**:
A file-glob-scoped configuration block that layers settings on top of base configuration for matching file paths.
_Avoid_: File rule, scoped config

**Array-of-Tables Sort Rule**:
A configuration rule with a path selector that orders the elements of a `[[...]]` array by a chosen key's value, defaulting to each element's first key as written in source. It may be unscoped (in base configuration) or scoped to specific files via a File Override.
_Avoid_: Table sort rule, custom order

**Schema Order**:
A table-key order that applies built-in manifest ordering rules for `pyproject.toml` and `Cargo.toml`. Schema-defined sections place known keys first and keep unlisted keys in source order, while other sections apply their section-specific ordering or fall back to the configured sort method.
_Avoid_: Schema-aware sort, Tombi order

**Comment Directive**:
A `# toml-fmt:` comment that overrides config-file formatting and sorting settings for a document
(ordinary formatting directives apply at document scope when they sit in the leading comment block
separated by a blank line; `disable-file` applies anywhere in that leading block before the first
TOML token) or for an attached node (the immediately following key-value entry, `[table]` subtree,
or `[[...]]` element). Explicit CLI flags override Comment Directive settings, except options
listed in a Disable Mask.
_Avoid_: Pragma, magic comment

**Disable Mask**:
An array of formatter option names attached to `disable-file` or `disable`. `all` disables every formatter option in document-level `disable-file` and every node-scoped option in node-level `disable`; an empty array disables nothing.
_Avoid_: Rule list, ignore list

**Disabled Scope**:
A document or node with a Disable Mask. The formatter skips the listed options for that scope and does not let CLI flags re-enable them.
_Avoid_: Frozen scope, ignored file, off switch
