# toml-fmt

A general-purpose TOML formatter CLI targeting TOML v1.1.0 with depth-limited table reshaping and targeted array-of-tables sorting.

## Language

**Table Depth**:
The number of key segments in a table path counted from the document root (root is `0`, `[a]` is `1`, `[a.b]` is `2`, `[a.b.c]` is `3`).
_Avoid_: Nesting level

**Table Collapse**:
Converting a table header whose Table Depth exceeds the configured target depth into dotted keys inside its nearest ancestor table at or within that depth.
_Avoid_: Flattening, inlining

**Table Expansion**:
Converting dotted keys whose path depth is at or within the configured target Table Depth back into explicit `[table]` headers.
_Avoid_: Unflattening, unfolding

**Array-of-Tables Sort Rule**:
A configuration rule matching files and a path selector that orders the elements of a `[[...]]` array by a chosen key's value, defaulting to each element's first key as written in source.
_Avoid_: Table sort rule, custom order

**Comment Directive**:
A `# toml-fmt:` comment that overrides config-file formatting and sorting settings for a document (when in the leading comment block separated by a blank line) or for the immediately following key, table, array, or `[[...]]` header. Explicit CLI flags override Comment Directive settings, except options listed in a Disable Mask.
_Avoid_: Pragma, magic comment

**Disable Mask**:
An array of formatter option names attached to `disable` or `disable-next-node`. `all` disables every formatter option, and an empty array disables nothing.
_Avoid_: Rule list, ignore list

**Disabled Scope**:
A document or node with a Disable Mask. The formatter skips the listed options for that scope and does not let CLI flags re-enable them.
_Avoid_: Frozen scope, ignored file, off switch
