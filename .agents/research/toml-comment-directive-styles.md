# TOML comment directive styles

Date: 2026-12-23

## Scope and method

This note verifies whether both comment directive syntaxes currently implemented in `toml-fmt`—document-level `#:toml-fmt <key = value, ...>` and value/header-level `# toml-fmt: <key = value, ...>`—exist in real TOML tools, and compares consolidating `toml-fmt` onto a single syntax against keeping the split.

External sources were checked via web search against official documentation sites, specifications,
and GitHub repositories on 2026-12-23. Repository-local facts were read directly from `src/` and
`docs/` and from the pinned-commit notes in
[toml-formatter-options.md](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/.agents/research/toml-formatter-options.md).
Where search indexing did not expose exact Rust source line numbers in an upstream repo (notably
Tombi's and Taplo's directive parser internals), that limitation is noted rather than guessed.

| Source                        | Type                                                                                                                                                                                                                                                                   | Directive syntax found                                                                                   |
| ----------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| TOML spec (v1.0.0 / v1.1.0)   | Language spec ([toml.io](https://toml.io/))                                                                                                                                                                                                                            | None (`#` to end of line only)                                                                           |
| Taplo                         | Official docs & repo ([taplo.tamasfe.dev](https://taplo.tamasfe.dev/configuration/directives.html), [tamasfe/taplo](https://github.com/tamasfe/taplo))                                                                                                                 | `#:<name> <content>` header directives (`#:schema`); no `#:taplo` or `# taplo:`                          |
| Tombi                         | Official docs & repo ([comment-directive](https://tombi-toml.github.io/tombi/docs/comment-directive), [tombi-toml/tombi](https://github.com/tombi-toml/tombi))                                                                                                         | **Both**: `#:schema` and `#:tombi` (document), `# tombi:` (value)                                        |
| toml-sort                     | Pinned repo ([pappasam/toml-sort](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/README.md#L174-L243))                                                                                                                            | None; no `#:schema` handling                                                                             |
| dprint-plugin-toml            | Repo & issues ([dprint/dprint-plugin-toml](https://github.com/dprint/dprint-plugin-toml))                                                                                                                                                                              | None documented; `comment.forceLeadingSpace` interacted with `#:schema` (issue #14) and `#!` (issue #23) |
| toml-fmt (tox-dev)            | Pinned repo ([group.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/group.rs#L4-L34), [disabled.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/disabled.rs#L1-L18)) | No tool-config directive; `# Group:` barrier and `# key = value` disabled keys                           |
| prettier-plugin-toml / tombit | npm package / Tombi bridge ([toml-formatter-options.md](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/.agents/research/toml-formatter-options.md))                                                                                                               | Uses Tombi via `tombit`; disables external schema lookup for offline determinism                         |

## Direct answer

Yes, **both** `#:<tool>` and `# <tool>:` exist in real TOML tooling—specifically in **Tombi**, which
deliberately uses both forms to separate document scope from value scope. **Taplo** originated the
`#:<name> <content>` header pattern for `#:schema`, and has no `# taplo:` or `#:taplo` directive.
Outside Tombi, no other inspected TOML formatter defines tool-configuration comment directives, and
major cross-ecosystem tools almost universally use a single `# <tool>:` (or `# <tool> ...`) style
rather than splitting `#:` and `# ...:`.

## 1. TOML specification (v1.0.0 and v1.1.0)

The TOML specification ([toml.io](https://toml.io/)) defines only plain line comments starting with `#` outside strings, with control characters other than tab disallowed inside comments. It defines no block comment syntax, no `$schema` key convention, and no directive syntax (`#:` or `# tool:`). Every directive style below is a tool convention layered on top of standard TOML comments.

## 2. Taplo

Taplo documents directives at [taplo.tamasfe.dev/configuration/directives.html](https://taplo.tamasfe.dev/configuration/directives.html) (source repo: [tamasfe/taplo](https://github.com/tamasfe/taplo)).

- **General pattern:** All Taplo directive comments follow `#:<name> <content>`.
- **Header directive placement:** A header directive must appear at the very beginning of the document, preceded only by other directives or standard comments.
- **Built-in directive:** `#:schema`, accepting a relative file path (resolved against the document path) or a URL. Multiple `#:schema` directives in one document are unsupported and produce undefined behavior.

Example from Taplo's directives documentation:

```toml
#:schema ./foo-schema.json

foo = "bar"
```

And a URL example commonly used in Taplo issues:

```toml
#:schema https://json.schemastore.org/pyproject.json

[tool.ruff]
# ...
```

- **Schema priority:** Manual environment/CLI/IDE settings outrank `#:schema` header directives, which outrank `taplo.toml` associations and automatic URL/catalog matching.
- **`#:taplo` / `# taplo:`:** Neither `#:taplo` nor `# taplo:` appears in Taplo's directives documentation or indexed source results. Inline ignore comments (such as `# taplo:ignore`) have been requested in Taplo issues, while Taplo's documented scoping/exclusion mechanism remains `taplo.toml` (`exclude = [...]` and `[[rule]]`).
- **Source-level caveat:** Web search did not expose the exact line range of Taplo's directive parser under `crates/taplo` / `crates/taplo-common` / `crates/taplo-lsp`.

## 3. Tombi

Tombi documents comment directives at [tombi-toml.github.io/tombi/docs/comment-directive](https://tombi-toml.github.io/tombi/docs/comment-directive) (source repo: [tombi-toml/tombi](https://github.com/tombi-toml/tombi)). Tombi is the direct precedent for `toml-fmt`'s dual-syntax design.

Tombi splits comment directives into two explicit scopes:

1. **Document comment directives (`#:...`)** — apply to the entire document and must reside in the comment group at the very beginning of the document:
   - `#:schema <path-or-url>` (Taplo-compatible schema association)
   - `#:tombi <key = value>` (document-level configuration such as `schema.strict`, TOML version, format, or lint settings)
2. **Value comment directives (`# tombi:`)** — apply fine-grained formatting or linting overrides to a specific key, value, table, or array.

Document-level examples documented in Tombi:

```toml
#:schema https://json.schemastore.org/cargo.json
#:tombi schema.strict = false
```

Value-level examples documented in Tombi (auto-sorting and rule overrides):

```toml
# tombi: format.rules.table-keys-order = "ascending"
[my_table]
```

```toml
# tombi: format.rules.table-keys-order.disabled = true
```

Key interactions and details:

- **Precedence:** Tombi resolves comment directives above `tombi.toml` and above `x-tombi-*` JSON Schema metadata ([auto-sorting](https://tombi-toml.github.io/tombi/v1.12.2/docs/formatter/auto-sorting)). For `schema.strict`, the order is: `#:tombi schema.strict = ...` > sub-schema > root-schema > global `tombi.toml` > default `true`.
- **No `# :schema` space variant:** In [tombi-toml/tombi#1878](https://github.com/tombi-toml/tombi/issues/1878) (_"Support `# :schema`"_), the maintainer discussed `# :schema` / `$schema` and rejected `$schema` unless standardized in TOML itself, keeping `#:schema` as the comment directive form.
- **Comment normalization:** Tombi provides `format.rules.comment-style = "normalize" | "preserve"` (default `"normalize"`), which normalizes comment text spacing while handling Tombi's directive comments ([configuration#available-options](https://tombi-toml.github.io/tombi/v1.12.2/docs/configuration#available-options)).
- **Source-level caveat:** Web search did not index the exact internal constant names or line ranges of Tombi's comment-directive parser crate, so syntax claims above come from Tombi's official docs and issue #1878 rather than pinned Rust line ranges.

## 4. Other TOML formatters and linters

### 4.1 toml-sort (`pappasam/toml-sort`)

- Defines **no** comment directives and has **no** `#:schema` parsing or special-casing.
- Classifies comments purely by position: header (top of document followed by a blank line), footer (after the last item), inline (end of line), and block (standalone line attached to the item below).
- Controlled solely via CLI flags and `[tool.tomlsort]` (`--no-comments`, `--no-header-comments`, `--no-footer-comments`, `--no-inline-comments`, `--no-block-comments`; [cli.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/cli.py#L270-L302), [README.md](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/README.md#L174-L243)).
- Because header comments are only kept when header-comment preservation is enabled (the default), `--no-header-comments` drops a leading `#:schema` line just like any other header comment.

### 4.2 dprint-plugin-toml (`dprint/dprint-plugin-toml`)

- Uses Taplo under the hood and does not define TOML configuration directives of its own.
- **Issue #14** (_"Formatting files written in Taplo's schema directive inserts unwanted spaces"_, in [dprint/dprint-plugin-toml](https://github.com/dprint/dprint-plugin-toml)): `comment.forceLeadingSpace: true` rewrote `#:schema ...` into `# :schema ...`, breaking Taplo's directive matching. The documented workaround was setting `"comment.forceLeadingSpace": false` in `dprint.json`.
- **Issue #23** ([dprint/dprint-plugin-toml#23](https://github.com/dprint/dprint-plugin-toml/issues/23), resolved via PR #25): addressed the same `comment.forceLeadingSpace` collision for `#!` comments used by Cargo `document-features`, demonstrating that no-space `#<punct>` directives are fragile under generic comment-space normalizers unless explicitly special-cased.

### 4.3 toml-fmt (`tox-dev/toml-fmt`)

- Ships `pyproject-fmt` and `tox-toml-fmt`; configuration comes from CLI flags, `<prog>.toml`, and `[<prog>]` inside the formatted file—no `#:schema` or tool-config comment directive.
- Uses two plain-space comment markers:
  - `# Group:` — sorting barrier that prevents keys from crossing the marker ([group.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/group.rs#L4-L34)).
  - `# key = value` — treated as a commented-out disabled key, sorted with its table, and re-commented ([disabled.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/disabled.rs#L1-L18)).

### 4.4 prettier-plugin-toml / `tombit`

- `prettier-plugin-toml` 4.1.0 delegates formatting to Tombi via `tombit` and disables external schema lookup during formatting for offline determinism (per [toml-formatter-options.md](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/.agents/research/toml-formatter-options.md)).
- Prettier's cross-language opt-out directive convention is `prettier-ignore` (`# prettier-ignore` in hash-comment languages), not `#:`.

## 5. Cross-ecosystem precedents

Outside TOML, tools overwhelmingly use a **single** directive syntax across file-level and local scopes, almost always with a space after the comment character:

| Ecosystem / Tool               | Example syntax                                                 | Scope style                      | Source                                                                                                                                                                                                 |
| ------------------------------ | -------------------------------------------------------------- | -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| YAML Language Server           | `# yaml-language-server: $schema=<URL>`                        | Single (`# <tool>:`)             | [redhat-developer/yaml-language-server](https://github.com/redhat-developer/yaml-language-server)                                                                                                      |
| Ruff (Python)                  | `# ruff: noqa` (file), `# noqa: F841` (line)                   | Single (`# <tool>:` / `# noqa:`) | [Ruff docs](https://docs.astral.sh/ruff/linter/#error-suppression)                                                                                                                                     |
| Black / Ruff formatter         | `# fmt: off` / `# fmt: on`                                     | Single (`# <key>:`)              | [Ruff formatter](https://docs.astral.sh/ruff/formatter/#format-suppression), [Black docs](https://black.readthedocs.io/en/stable/guides/controlling_code_formatting.html#ignoring-a-section-or-a-file) |
| Python typing (PEP 484 / mypy) | `# type: ignore[operator]`                                     | Single (`# <key>:`)              | [Python typing docs](https://docs.python.org/3/library/typing.html#type-ignore-comments), [mypy docs](https://mypy.readthedocs.io/en/stable/common_issues.html#using-type-ignore-to-silence-errors)    |
| ShellCheck                     | `# shellcheck disable=SC2086` / `disable=all`                  | Single (`# <tool> key=val`)      | ShellCheck docs                                                                                                                                                                                        |
| Biome                          | `// biome-ignore lint/suspicious/noDebugger: reason`           | Single (`// <tool>-ignore`)      | Biome docs                                                                                                                                                                                             |
| ESLint                         | `// eslint-disable-next-line ...` / `/* eslint-disable ... */` | Single (`<tool>-disable`)        | ESLint docs                                                                                                                                                                                            |

Notably, in Python, `#:` already means something unrelated: **Sphinx `autodoc` documentation comments** placed above or inline with module variables and class attributes (`#: doc comment`). Outside Taplo and Tombi, `#:` is not a general convention for tool directives.

## 6. Consolidating `toml-fmt` onto a single style

### Current implementation in `toml-fmt`

In [src/directives.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/directives.rs#L181-L246):

- `is_doc_directive_line` matches `#:toml-fmt` followed by end-of-line, space, or tab, and errors if it appears after any TOML content ([src/directives.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/directives.rs#L182-L228)).
- `is_value_directive_line` matches `#` + optional spaces/tabs + `toml-fmt:` (so both `#toml-fmt:` and `# toml-fmt:` are accepted; [src/directives.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/directives.rs#L189-L195)).
- **Existing foreign-directive gap:**
  [src/sort.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/sort.rs#L795-L812)
  (`detach_root_doc_directive_prefix`) and
  [src/reshape.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/reshape.rs#L724-L756)
  (`split_header_prefix_for_collapse`) only anchor lines matching `is_doc_directive_line`
  (`#:toml-fmt`). They do **not** anchor foreign `#:schema`, `#:tombi`, or `#:taplo` header lines,
  so sorting root keys or collapsing the first table can drag a leading `#:schema` line away from
  the top of the file when no `#:toml-fmt` line follows it.
- [src/array_table_sort.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/array_table_sort.rs#L523-L548) (`split_header_prefix`) anchors lines matching `is_value_directive_line` at the `[[...]]` slot so they stay at index `0` while non-directive comments travel with the block.

### Comparison of options

| Criterion                                                                                | Keep both (`#:toml-fmt` + `# toml-fmt:`)                                                 | Option A: `#:toml-fmt` everywhere                      | Option B: `# toml-fmt:` everywhere                                                 |
| ---------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- | ------------------------------------------------------ | ---------------------------------------------------------------------------------- |
| Matches Tombi                                                                            | Exact match                                                                              | Partial (Tombi reserves `#:` for document scope)       | Partial (Tombi uses `# tombi:` for value scope, not doc scope)                     |
| Matches Taplo                                                                            | Partial (`#:<name>` only for header)                                                     | Strong (`#:<name> <content>` everywhere)               | Does not use `#:`, mirrors YAML/Ruff instead                                       |
| Matches broader ecosystem (`# yaml-language-server:`, `# ruff:`, `# fmt:`, `# type:`)    | Split                                                                                    | Weak (`#:` is Sphinx autodoc in Python)                | Strong                                                                             |
| Memorability (one syntax to recall)                                                      | Lower — users must remember which punctuation goes where                                 | High — one prefix                                      | High — one prefix                                                                  |
| Resilience to comment-space normalizers (`dprint-plugin-toml` `forceLeadingSpace`, etc.) | Doc directive fragile; value directive resilient                                         | All directives fragile (`#:toml-fmt` -> `# :toml-fmt`) | All directives resilient (already has `# `)                                        |
| Collision risk with prose comments                                                       | Low                                                                                      | Very low (`#:` rarely starts prose)                    | Low (`toml-fmt:` rarely starts prose; note current parser allows `#toml-fmt:` too) |
| Clear separation from foreign `#:...` headers (`#:schema`, `#:tombi`)                    | Mixed (`#:toml-fmt` shares prefix with foreign headers)                                  | Shares `#:` prefix (must still match exact tool name)  | Very clean (`#:...` = foreign header directive; `# toml-fmt:` = `toml-fmt`)        |
| Parser/formatter simplicity                                                              | Two predicates (`is_doc_directive_line` + `is_value_directive_line`), two error messages | One predicate, position decides doc vs attached scope  | One predicate, position decides doc vs attached scope                              |
| Migration cost                                                                           | None                                                                                     | Breaks `# toml-fmt:` in docs/tests/files               | Breaks `#:toml-fmt` in docs/tests/files                                            |

### Parser, lexer, and foreign-directive implications

1. **Position vs. prefix for scoping:** With a single prefix, document-level vs. value/header-level scope is determined by position alone, which introduces a subtle ambiguity when a file has **no blank line** between a leading directive and the very first key or `[table]` header: does that directive apply to the **whole document** or only to that **first node**?
   - Today's dual syntax (`#:toml-fmt` vs `# toml-fmt:`) solves that ambiguity syntactically even without a blank line:
     - `#:toml-fmt table_depth = 1` immediately above `[package]` is unambiguously document-level.
     - `# toml-fmt: table_keys_order = "descending"` immediately above `[package]` is unambiguously table-level.
   - If `toml-fmt` consolidates onto one prefix, it must define an explicit disambiguation rule (for
     example: require a blank line after document-level directives, or treat leading comments with
     document-only keys as doc-scoped vs node-scoped, or reserve a keyword like `doc` /
     `scope`—which adds back complexity). This is the main concrete engineering argument **for**
     keeping the dual syntax or keeping a blank-line rule.
2. **Foreign `#:...` header preservation is orthogonal:** Regardless of whether `toml-fmt` keeps
   `#:toml-fmt`, consolidates to `#:toml-fmt`, or consolidates to `# toml-fmt:`, `toml-fmt` should
   treat any leading-block `#:<name>` comment (such as `#:schema`, `#:tombi`, `#:taplo`) as
   stationary in `detach_root_doc_directive_prefix`
   ([src/sort.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/sort.rs#L795-L812)) and
   `split_header_prefix_for_collapse`
   ([src/reshape.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/reshape.rs#L724-L756))
   so it never moves off the top of the file during sorting or table collapsing.
   - If `toml-fmt` adopts `# toml-fmt:` everywhere, `is_foreign_header_directive` is simply "starts with `#:` (with no whitespace before `:`)"—no tool allowlist needed.
   - If `toml-fmt` keeps or adopts `#:toml-fmt`, `is_leading_header_directive` can still match any `#:` line in the leading block (covering both `#:toml-fmt` and foreign `#:schema` / `#:tombi` / `#:taplo`), while directive **parsing** checks `strip_prefix("#:toml-fmt")`.
3. **Comment-space normalizers:** If a repository runs `dprint-plugin-toml` with `comment.forceLeadingSpace: true` alongside `toml-fmt`, `# toml-fmt:` survives untouched while `#:toml-fmt` gets rewritten to `# :toml-fmt` (mirroring `dprint-plugin-toml` issue #14).

### Summary recommendation

- **If maximum TOML-ecosystem familiarity and zero first-node ambiguity matter most:** **Keep the dual syntax** (`#:toml-fmt` + `# toml-fmt:`). It is not an accidental inconsistency in `toml-fmt`—it mirrors Tombi's documented design verbatim and eliminates the leading-block blank-line ambiguity.
- **If single-syntax simplicity and formatter interoperability matter most:** Consolidate on **`#
toml-fmt:` everywhere** (not `#:toml-fmt`), because it aligns with `# yaml-language-server:`, `#
ruff:`, `# fmt:`, and `# type:`, cannot be broken by leading-space comment normalizers, and
  cleanly reserves `#:` for Taplo/Tombi-style header directives—paired with an explicit blank-line
  rule separating document-level directives from a first table/key directive.
- **In all cases:** Fix the existing foreign `#:...` anchoring gap in `src/sort.rs` and `src/reshape.rs` so leading `#:schema` / `#:tombi` / `#:taplo` comments stay at the top of the document.
