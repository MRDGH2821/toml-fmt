# Linter and formatter disable directives

Date: 2026-12-29

## Scope and method

This note compares inline **disable / ignore directives**—both file-level (global) and local
(next-node, next-line, same-line, and range)—across 14 linters, formatters, and duplicate
detectors, and evaluates `toml-fmt`'s current `# toml-fmt: disable = [...]` and
`disable-next-node = [...]` design against those primary-source conventions.

It builds on [toml-comment-directive-styles.md](./toml-comment-directive-styles.md) without
repeating its TOML comment-prefix history. Note one codebase change since that earlier note
(2026-12-23): `toml-fmt` has since consolidated onto `# toml-fmt:` for both document-level and
attached directives in [src/directives.rs](../../src/directives.rs#L369-L428); `#:` is now used
only to anchor foreign header directives such as `#:schema`, `#:tombi`, and `#:taplo`
([src/directives.rs](../../src/directives.rs#L343-L366)).

External facts were gathered via web search on 2026-12-29 prioritizing official documentation sites
and upstream GitHub repositories. Because this sandboxed session could not fetch raw upstream
source files over HTTP directly, **upstream commit SHAs and exact upstream Rust/JS/Python line
numbers are not cited**, and any behavior not confirmed from an official doc page or upstream repo
excerpt is explicitly marked **unverified** rather than guessed. Local `toml-fmt` facts were read
directly from [src/directives.rs](../../src/directives.rs), [src/config.rs](../../src/config.rs),
[src/main.rs](../../src/main.rs), [docs/adr/0006-disable-option-masks.md](../../docs/adr/0006-disable-option-masks.md),
[GLOSSARY.md](../../GLOSSARY.md), and [README.md](../../README.md).

## At-a-glance comparison matrix

| Tool                     | Prefix / Form                                    | File-level                                     | Range / block                                   | Next-node / next-line                                   | Same-line                           | Per-rule vs blanket                               | Reason comment                                           | Unused disable check                          | Unknown rule handling                       | CLI / config override over inline                     |
| ------------------------ | ------------------------------------------------ | ---------------------------------------------- | ----------------------------------------------- | ------------------------------------------------------- | ----------------------------------- | ------------------------------------------------- | -------------------------------------------------------- | --------------------------------------------- | ------------------------------------------- | ----------------------------------------------------- |
| **ryl**                  | `# ryl ...` (compat: `# yamllint ...`)           | `# ryl disable-file` (line 1 only)             | `# ryl disable` / `enable`                      | `# ryl disable-line` on own line above                  | Trailing `# ryl disable-line`       | `rule:<id>` list or blanket (except file)         | Unverified                                               | Unverified                                    | Unverified                                  | Unverified                                            |
| **yamllint**             | `# yamllint ...`                                 | `# yamllint disable-file` (line 1 only)        | `# yamllint disable` / `enable`                 | `# yamllint disable-line` on own line above             | Trailing `# yamllint disable-line`  | `rule:<id>` list or blanket                       | Unverified                                               | Unverified                                    | Errors on unknown rule                      | Unverified                                            |
| **rumdl**                | `<!-- rumdl-... -->` (compat: `markdownlint-`)   | `rumdl-disable-file` (anywhere)                | `rumdl-disable` / `enable`; `capture`/`restore` | `rumdl-disable-next-line` (next physical line)          | `rumdl-disable-line`                | Rule IDs/aliases or blanket (`MD098` flags)       | Unverified                                               | `MD087` (`unused-disable-comment`, opt-in)    | Stderr warning + typo suggestion            | Unverified                                            |
| **markdownlint**         | `<!-- markdownlint-... -->`                      | `disable-file` / `enable-file` (anywhere)      | `disable` / `enable`; `capture` / `restore`     | `disable-next-line` (next physical line)                | `disable-line`                      | Rule IDs/aliases or blanket                       | Unverified                                               | Unverified                                    | Unverified                                  | `noInlineConfig: true`                                |
| **jscpd**                | `<comment> jscpd:ignore-start` / `ignore-end`    | Config/CLI `ignore` globs (no directive)       | `jscpd:ignore-start` / `jscpd:ignore-end`       | None (wrap line with start/end)                         | None (use `--ignore-pattern` regex) | Blanket only (no rules)                           | Unverified                                               | Unverified                                    | N/A (no rules)                              | Unverified                                            |
| **ESLint**               | `/* eslint-... */` / `// eslint-...`             | `/* eslint-disable ... */`                     | `/* eslint-disable */` / `/* eslint-enable */`  | `// eslint-disable-next-line` (next line)               | `// eslint-disable-line`            | Comma list or blanket                             | Optional `-- <description>`                              | `reportUnusedDisableDirectives` / CLI flag    | `Definition for rule '...' was not found`   | `--no-inline-config` / `noInlineConfig: true`         |
| **Prettier**             | `<comment> prettier-ignore`                      | `.prettierignore` (no directive)               | `prettier-ignore-start`/`end` (Markdown only)   | Next AST node                                           | No (node-targeted)                  | Blanket only (no per-option keys)                 | Unverified                                               | Unverified                                    | N/A (no rules)                              | Unverified                                            |
| **Ruff** (linter)        | `# noqa` / `# ruff: noqa` / `# ruff: disable[]`  | `# ruff: noqa[: ...]` (also `# flake8: noqa`)  | `# ruff: disable[...]` / `enable[...]`          | None (line / range / file)                              | Trailing `# noqa[: ...]`            | Comma list or blanket (`disable[]` explicit)      | Trailing text after codes (unverified exact)             | `RUF100` (default-enabled)                    | `RUF102` (+ `lint.external` allowlist)      | `--ignore-noqa`                                       |
| **Ruff** (formatter)     | `# fmt: off` / `on` / `skip` (compat: `yapf:`)   | Config exclude (no directive)                  | `# fmt: off` / `# fmt: on`                      | None (line skip / range)                                | Trailing `# fmt: skip`              | Blanket only                                      | Unverified                                               | Unverified                                    | N/A (no rules)                              | Unverified                                            |
| **Biome**                | `// biome-ignore[-all\|-start\|-end]`            | `biome-ignore-all` (top of file)               | `biome-ignore-start` / `biome-ignore-end`       | Next node/statement (`biome-ignore`)                    | No (preceding comment)              | Tool/category/group/rule (`format`, `lint/...`)   | **Required** `: <explanation>`                           | `suppressions/unused` diagnostic              | Unverified                                  | Unverified (has `--suppress` to _add_ ignores)        |
| **Stylelint**            | `/* stylelint-disable... */`                     | `/* stylelint-disable ... */`                  | `/* stylelint-disable */` / `enable`            | `/* stylelint-disable-next-line */`                     | `/* stylelint-disable-line */`      | Comma list or blanket                             | Optional `-- <reason>` (`reportDescriptionlessDisables`) | `reportNeedlessDisables` / `--rd`             | `reportInvalidScopeDisables`                | `ignoreDisables` / `--ignore-disables`                |
| **rustc / Clippy**       | `#![allow/expect(...)]` / `#[allow/expect(...)]` | Inner `#![allow(...)]` / `#![expect(...)]`     | Item/module/block/expr attribute scope          | Outer `#[allow(...)]` / `#[expect(...)]`                | Attribute on item/stmt              | Lint path list (group or individual)              | Optional `reason = "..."` (Rust 1.81)                    | `#[expect]` (`unfulfilled_lint_expectations`) | `unknown_lints` lint                        | `-F`/`--forbid` beats `allow`; `--cap-lints` caps all |
| **rustfmt**              | `#[rustfmt::skip]`                               | `rustfmt.toml` `ignore` (unstable)             | Outer `#[rustfmt::skip]` on item/mod/block      | Next item/stmt (`#[rustfmt::skip]`)                     | No (attribute)                      | Blanket only                                      | None                                                     | None                                          | Compiler/attr error (inner `#![...]` E0658) | Unverified                                            |
| **ShellCheck**           | `# shellcheck disable=...`                       | Before any commands (after shebang)            | Preceding compound block or function            | Preceding command/function/compound block               | Disallowed (`SC1126`)               | `SC<code>`, ranges `SC3000-SC4000`, or `all`      | Inline `# <reason>` after directive                      | Unverified                                    | `SC1107` (unknown directive key)            | Unverified (`--exclude` / `--severity` exist)         |
| **Tombi**                | `#:tombi ...` / `# tombi: ...`                   | `#:tombi <k = v>` in leading comment block     | None documented                                 | `# tombi: <k = v>` above key/value/table                | Unverified                          | Per-rule config override (`.disabled`/`.enabled`) | Unverified                                               | Unverified                                    | Unverified                                  | Unverified                                            |
| **Taplo**                | None (`#:schema` only)                           | `taplo.toml` `exclude`                         | None                                            | None                                                    | None                                | N/A (config `[[rule]]` only)                      | N/A                                                      | N/A                                           | N/A                                         | N/A                                                   |
| **`toml-fmt`** (current) | `# toml-fmt: ...`                                | Leading block + blank line (`disable = [...]`) | None                                            | `disable-next-node = [...]` (entry/`[table]`/`[[...]]`) | None                                | Array of option names, `all`, or `[]`             | None (inline `#` breaks parser)                          | None                                          | Hard error (exit 3)                         | **None** (`DisableMask` beats CLI flags)              |

---

## Tool-by-tool findings

### 1. ryl (`owenlamont/ryl`)

- **Sources:** [github.com/owenlamont/ryl](https://github.com/owenlamont/ryl), [ryl-docs.pages.dev](https://ryl-docs.pages.dev/)
- **Native directive syntax:** `# ryl <action> [rule:<id> ...]`.
  - **File-level:** `# ryl disable-file` must appear on **line 1** and cannot include `rule:<id>` tokens. It skips the entire file, including syntax errors, and `ryl check --fix` leaves the file untouched.
  - **Single line:** `# ryl disable-line` (optional `rule:<id>` tokens). As a trailing comment it suppresses its own line; placed on its own line it suppresses the line immediately below it.
  - **Block range:** `# ryl disable [rule:<id> ...]` through `# ryl enable [rule:<id> ...]`.
  - **Blanket vs selective:** Omitting `rule:<id>` tokens targets all rules (except `disable-file`, which is always blanket).
- **Compatibility with `yamllint`:** `ryl` still parses legacy `# yamllint ...` comments and emits a migration notice. It ships an automated migration CLI:
  `ryl --migrate-directives --migrate-from yamllint --migrate-write`.
- **Unverified:** Whether `ryl` offers a `--no-inline-config`-style flag, whether unused disables or unknown `rule:<id>` tokens produce diagnostics, and whether trailing reason text is supported.

### 2. yamllint (`adrienverge/yamllint`)

- **Sources:** [yamllint.readthedocs.io](https://yamllint.readthedocs.io/)
- **Directive syntax:** `# yamllint <action> [rule:<id> ...]`.
  - **File-level:** `# yamllint disable-file` must be placed on the **very first line** of the file.
  - **Single line:** `# yamllint disable-line [rule:<id> ...]` applies to the same line (trailing) or the line directly below it (standalone). Omitting `rule:<id>` disables all rules for that line.
  - **Block range:** `# yamllint disable [rule:<id> ...]` and `# yamllint enable [rule:<id> ...]`.
- **Config-level ignores:** `.yamllint` supports global `ignore:` and per-rule `ignore:` using `.gitignore`-style patterns.
- **Unknown rules:** Misspelled or unknown rule names in inline comments or configuration raise an error.
- **Unverified:** Unused disable directive reporting, reason-comment syntax, and whether any CLI flag ignores inline `# yamllint` comments.

### 3. rumdl (`rvben/rumdl`)

- **Sources:** [github.com/rvben/rumdl](https://github.com/rvben/rumdl), [rumdl.dev](https://rumdl.dev/)
- **Directive syntax:** HTML comments `<!-- rumdl-<action> [RULE...] -->`; `markdownlint-<action>` prefixes are also accepted for compatibility. Rules may be named by ID (`MD013`) or case-insensitive alias (`line-length`).
  - **File-level:** `<!-- rumdl-disable-file [RULE...] -->` applies to the whole document regardless of placement.
  - **Range / stateful:** `rumdl-disable` / `rumdl-enable`, plus stack-based `rumdl-capture` / `rumdl-restore` (pushes and pops the active rule-enablement state, supporting nesting).
  - **Next physical line:** `<!-- rumdl-disable-next-line [RULE...] -->`.
  - **Same line:** `<!-- rumdl-disable-line [RULE...] -->`.
- **Blanket-disable lint (`MD098`):** Flags blanket inline disables that omit explicit rule names (including bare `<!-- rumdl-disable -->` and `<!-- rumdl-disable-file -->`). `MD098` cannot be suppressed inline for itself; it must be configured via `.rumdl.toml` / `[per-file-ignores]`.
- **Unused disables (`MD087`, alias `unused-disable-comment` / `unused-disable`):** Disabled by default; enabled via `extend-enable = ["MD087"]` in `[global]`. Only evaluates rules active in the current run, ignores empty blanket disables, and flags redundant disables nested inside an already-disabled range.
- **Unknown rules:** Emits an `[inline config warning]` to stderr with a typo suggestion (e.g., `did you mean: MD050?`).
- **Config-level ignores:** `[per-file-ignores]` in `.rumdl.toml` maps globs to rule arrays or `["ALL"]`.
- **Unverified:** Whether `rumdl` implements a `--no-inline-config` flag or `rumdl-configure-file` parity with `markdownlint`, and whether reason comments are parsed.

### 4. markdownlint (`DavidAnson/markdownlint`)

- **Sources:** [github.com/DavidAnson/markdownlint](https://github.com/DavidAnson/markdownlint)
- **Directive syntax:** HTML comments `<!-- markdownlint-<action> ... -->`.
  - **File-level:** `markdownlint-disable-file [RULE...]` and `markdownlint-enable-file [RULE...]` apply to the entire file regardless of where they appear (often placed at the end of a file). `markdownlint-configure-file { ... }` overrides rule options via JSON (may span multiple lines).
  - **Range / stateful:** `markdownlint-disable` / `markdownlint-enable` (affect content from that point forward), plus `markdownlint-capture` / `markdownlint-restore` (an initial state is captured at the start of every document).
  - **Single line:** `markdownlint-disable-line [RULE...]` and `markdownlint-disable-next-line [RULE...]`.
- **CLI / config escape hatch:** `options.noInlineConfig = true` (or `"noInlineConfig": true` in config) ignores all inline configuration comments.
- **Unverified:** Built-in unused-disable reporting, unknown-rule behavior in inline comments, and trailing reason-comment syntax.

### 5. jscpd (`kucherenko/jscpd`)

- **Sources:** [jscpd.dev](https://jscpd.dev/), [github.com/kucherenko/jscpd](https://github.com/kucherenko/jscpd)
- **Directive syntax:** Uses the host language's comment syntax with `jscpd:ignore-start` and `jscpd:ignore-end` (e.g., `//`, `/* */`, `#`, `<!-- -->`).
- **Scopes:**
  - **Range only inline:** `jscpd:ignore-start` / `jscpd:ignore-end`.
  - **File-level:** Config `ignore` array or CLI `--ignore` globs; no inline `ignore-file` directive was found in official docs.
  - **Single line / next node:** No built-in `jscpd:ignore-line` or next-node directive. Documented workarounds are wrapping the single line with start/end comments or matching a custom tag regex via `--ignore-pattern`.
- **Per-rule vs blanket:** Blanket only. `jscpd` detects copy/paste clones rather than running named lint rules, so there are no rule IDs to select.
- **Unverified:** Behavior of unmatched `ignore-start` tags, reason comments, or any CLI flag to bypass `ignore-start`/`ignore-end`.

### 6. ESLint

- **Sources:** [eslint.org](https://eslint.org/)
- **Directive syntax:** Block (`/* ... */`) and line (`// ...`) comments:
  - **File-level / block range:** `/* eslint-disable [rule1, rule2] */` disables for the rest of the file or until `/* eslint-enable [rule1, rule2] */`.
  - **Next physical line:** `// eslint-disable-next-line [rule1, rule2]`.
  - **Same line:** `// eslint-disable-line [rule1, rule2]`.
  - **Blanket vs selective:** Omitting rule names disables all rules; comma-separated rule IDs select specific rules (with plugin prefixes such as `@typescript-eslint/no-explicit-any`).
- **Reason comments:** Supported by appending `-- <description>` (two or more consecutive hyphens) after the rule list or directive.
- **Unused disables:** `linterOptions.reportUnusedDisableDirectives` (`"error"`, `"warn"`, `"off"`, or boolean) and CLI flags `--report-unused-disable-directives` / `--report-unused-disable-directives-severity`.
- **Unknown rules:** Reports `Definition for rule '<name>' was not found` when a referenced rule is missing, misspelled, or its plugin is not loaded.
- **Precedence vs config / CLI:** Inline configuration comments (`/* eslint ... */`, `/* eslint-disable ... */`) override config files and CLI `--rule` flags, **unless** `linterOptions.noInlineConfig: true` or CLI `--no-inline-config` is set, which strips all inline configuration comments.

### 7. Prettier

- **Sources:** [prettier.io/docs/en/ignore.html](https://prettier.io/docs/en/ignore.html), [github.com/prettier/prettier/blob/main/docs/ignore.md](https://github.com/prettier/prettier/blob/main/docs/ignore.md)
- **Directive syntax:** Host-language comment containing `prettier-ignore` (`// prettier-ignore`, `/* prettier-ignore */`, `{/* prettier-ignore */}`, `<!-- prettier-ignore -->`, `# prettier-ignore`).
- **Scopes:**
  - **File-level:** `.prettierignore` (gitignore syntax); no inline ignore-file comment directive.
  - **Next AST node:** `prettier-ignore` skips formatting for the immediately following syntax-tree node across JS/TS, CSS, HTML, YAML, GraphQL, Markdown, etc. Because it attaches to one AST node, ignoring arbitrary consecutive statements requires wrapping or multiple comments.
  - **Range:** `<!-- prettier-ignore-start -->` and `<!-- prettier-ignore-end -->` are officially supported **only in Markdown**, with blank lines required before `start` and after `end`.
- **Why there are no per-rule / per-option disables:** Prettier is an intentionally opinionated AST-to-doc printer, not a rule-by-rule linter. Options such as `printWidth`, `semi`, or `singleQuote` are global printer parameters; Prettier explicitly rejects per-option inline disabling to avoid configuration fragmentation and conflicting printer states.
- **Unverified:** Whether Prettier exposes a CLI flag equivalent to `--no-inline-config`, whether unused `prettier-ignore` comments are ever reported, and whether trailing reason text after `prettier-ignore` is ignored or breaks matching.

### 8. Ruff (`astral-sh/ruff`)

- **Sources:** [docs.astral.sh/ruff/linter/](https://docs.astral.sh/ruff/linter/), [github.com/astral-sh/ruff](https://github.com/astral-sh/ruff)

Ruff cleanly separates **linter suppressions** from **formatter suppressions**:

- **Linter:**
  - **File-level:** `# ruff: noqa` (all rules) or `# ruff: noqa: F401, ...` (specific rules) near the top of the file; `# flake8: noqa` is also recognized for compatibility. _(Note: one search summary also mentioned `# ruff: file-ignore[...]`, which could not be verified directly against the raw docs page.)_
  - **Same line:** `# noqa` (blanket) or `# noqa: F841, E501` (comma-separated codes).
  - **Block range:** `# ruff: disable[E501, E741]` / `# ruff: enable[E501, E741]`. Unlike `noqa`, range suppressions require **explicit rule codes** (no blanket form), and `enable` must match the indentation and codes of `disable`. _(Docs excerpts note preview-mode evolution for rule names; exact stable/preview version cutoff was not fetched directly.)_
  - **Unused / unknown / malformed checks:**
    - `RUF100` (`unused-suppression-comment`): flags unused `noqa`, `ruff: ignore`, and `ruff: disable` comments (auto-fixable with `--fix`).
    - `RUF102` (`unknown-rule-in-suppression-comment`): flags unrecognized rule codes; external tool codes can be allowlisted via `lint.external`.
    - `RUF103` (`invalid-suppression-comment`): flags malformed suppression syntax.
  - **CLI escape hatch & config:** `--ignore-noqa` ignores inline suppression comments so all violations surface. Config-level `extend-ignore` appends to default ignores rather than replacing them.
- **Formatter (`ruff format`):**
  - **Block range:** `# fmt: off` / `# fmt: on` (Black-compatible; also honors `# yapf: disable` / `# yapf: enable`).
  - **Single line:** `# fmt: skip` (trailing).
  - **Blanket only:** Formatter directives take no rule or option names.
- **Unverified:** Whether `--ignore-noqa` also overrides `# ruff: disable[...]` in the latest release, exact trailing-comment reason parsing rules, and whether `ruff format` offers a flag to ignore `# fmt: off`/`skip`.

### 9. Biome (`biomejs/biome`)

- **Sources:** [biomejs.dev](https://biomejs.dev/), [github.com/biomejs/biome](https://github.com/biomejs/biome)
- **Directive syntax:** `// biome-ignore[-all|-start|-end] <target>: <explanation>`.
  - **File-level:** `// biome-ignore-all <target>: <explanation>` must sit at the **very top of the file** (placing it below imports or header comments triggers `suppressions/unused`).
  - **Range:** `// biome-ignore-start <target>: <explanation>` through `// biome-ignore-end <target>`.
  - **Next node/statement:** `// biome-ignore <target>: <explanation>`.
- **Granularity (no blanket bare ignore):** Targets span tool (`format`), category (`lint`), group (`lint/suspicious`), or specific rule (`lint/suspicious/noDebugger`). Formatting can be suppressed via `format` (e.g., `biome-ignore format: ...` or `biome-ignore-all format: ...`).
- **Mandatory explanation:** Every suppression comment **requires** `: <explanation>` explaining why the diagnostic is bypassed.
- **Unused suppressions:** Biome emits a `suppressions/unused` diagnostic when a suppression hides no active diagnostic, targets a disabled tool, or is misplaced (not at line 1 for `biome-ignore-all`).
- **CLI tooling:** Biome provides `--suppress --reason="<text>"` to _insert_ suppression comments in bulk during migration.
- **Unverified:** Whether Biome has a CLI flag equivalent to `--no-inline-config`, and its exact diagnostic category for unknown rule/category names inside `biome-ignore`.

### 10. Stylelint

- **Sources:** [stylelint.io](https://stylelint.io/)
- **Directive syntax:** CSS block comments `/* stylelint-disable... */`:
  - **File-level / block range:** `/* stylelint-disable [rule1, rule2] */` until EOF or matching `/* stylelint-enable [rule1, rule2] */`.
  - **Next line:** `/* stylelint-disable-next-line [rule1, rule2] */`.
  - **Same line:** `/* stylelint-disable-line [rule1, rule2] */`.
  - **Blanket vs selective:** Omitting rule names disables all rules; comma lists select specific rules.
- **Reason comments:** Append `-- <reason>` with spaces on **both** sides of `--`. Optional by default, enforceable via `reportDescriptionlessDisables: true` (CLI `--report-descriptionless-disables` / `--rdd`).
- **Unused & invalid disables:**
  - `reportNeedlessDisables: true` (CLI `--report-needless-disables` / `--rd`) reports disables that suppress no violation.
  - `reportInvalidScopeDisables: true` (CLI `--report-invalid-scope-disables`) reports disables targeting rules not configured/active in the config object (e.g., typos or removed rules).
- **CLI / config escape hatch:** `ignoreDisables: true` (CLI `--ignore-disables`) ignores all `stylelint-disable` comments.

### 11. rustc / Clippy / rustfmt

- **Sources:** [doc.rust-lang.org](https://doc.rust-lang.org/), [github.com/rust-lang/rustfmt](https://github.com/rust-lang/rustfmt)
- **rustc / Clippy lint attributes:**
  - **File/crate-level:** Inner attributes `#![allow(...)]`, `#![expect(...)]`, `#![warn(...)]`, `#![deny(...)]`, `#![forbid(...)]`.
  - **Item/module/block/expression scope:** Outer attributes `#[allow(...)]`, `#[expect(...)]`, etc., covering the attached syntax subtree.
  - **Six lint levels:** `allow`, `expect`, `warn`, `force-warn`, `deny`, `forbid`.
  - **`#[expect]` (RFC 2383, stabilized in Rust 1.81):** Suppresses the lint only if it actually fires; otherwise emits `unfulfilled_lint_expectations` (warn-by-default), catching stale suppressions.
  - **Reason parameter (RFC 2383, Rust 1.81):** `#[expect(lint, reason = "...")]` / `#![deny(lint, reason = "...")]`; compiler diagnostics display the reason text.
  - **Unknown lints:** Governed by the `unknown_lints` lint.
  - **Precedence (`-F` / `--forbid`, `--force-warn`, `--cap-lints`):**
    - `forbid` (CLI `-F` / `--forbid` or attribute) **cannot be overridden** by inner `#[allow(...)]` or `#[expect(...)]` — CLI policy can lock down inline disables.
    - `force-warn` similarly cannot be downgraded by inner `allow`.
    - `--cap-lints LEVEL` sets a global **ceiling** across the crate (even capping `forbid` down to `allow` or `warn`), used by Cargo when compiling third-party dependencies.
- **rustfmt:**
  - **Attribute-only, blanket:** `#[rustfmt::skip]` skips the attached item/module/statement completely — no per-option skip exists.
  - **File-level limitation:** Inner `#![rustfmt::skip]` is unstable (`E0658`: non-builtin inner attributes are unstable). Workarounds are outer `#[rustfmt::skip] mod foo;` or unstable `ignore = [...]` in `rustfmt.toml` (requires nightly + `unstable_features = true`).
  - **Expression/statement workaround:** `#[cfg_attr(any(), rustfmt::skip)]` is parsed by `rustfmt` while compiling to nothing under `rustc`.

### 12. ShellCheck (`koalaman/shellcheck`)

- **Sources:** [github.com/koalaman/shellcheck](https://github.com/koalaman/shellcheck), [shellcheck.net](https://shellcheck.net/)
- **Directive syntax:** `# shellcheck disable=<spec>` (comma-separated codes `SC2086,SC2034`, half-open ranges `SC3000-SC4000`, or `disable=all`).
- **Scopes:**
  - **File-wide:** Placed at the top of the script immediately after the shebang and **before any commands**.
  - **Command / function / compound block:** Placed immediately **above** a command, function definition, or compound block (e.g., `{ ... }`, `if ... fi`).
  - **No trailing same-line directive:** `SC1126` explicitly rejects placing directives _after_ commands rather than before them.
- **Reason comments:** Use a second `#` after the directive (e.g., `# shellcheck disable=SC2034 # used by caller`).
- **Unknown directives:** `SC1107` warns when a `# shellcheck` directive key is unknown and ignored.
- **Config / CLI:** `.shellcheckrc` supports `disable=...` (including `disable=all`); CLI supports `-e` / `--exclude=...` and `--severity=...` (also via `SHELLCHECK_OPTS`).
- **Unverified:** Built-in reporting for unused `disable=` directives, and whether any CLI flag ignores inline `# shellcheck disable=` directives.

### 13. Tombi (`tombi-toml/tombi`)

- **Sources:** [tombi-toml.github.io/tombi/docs/comment-directive](https://tombi-toml.github.io/tombi/docs/comment-directive), [tombi-toml.github.io/tombi/v1.12.2/docs/formatter/auto-sorting](https://tombi-toml.github.io/tombi/v1.12.2/docs/formatter/auto-sorting), [github.com/tombi-toml/tombi](https://github.com/tombi-toml/tombi)
- **Directive syntax (dual prefix):**
  - **Document-level:** `#:tombi <key = value>` in the leading comment group at the very top of the document (e.g., `#:tombi schema.strict = false`).
  - **Value-level:** `# tombi: <key = value>` directly above a key, value, table, or array (no blank-line separation documented for attached values).
- **Disabling rules (config-path override model, not masks):** Tombi has no `disable = [...]` array mask. Instead, rules are toggled via dotted rule paths:
  - Search results against Tombi's docs and issues consistently show **per-rule config paths**, e.g. `# tombi: format.rules.table-keys-order.disabled = true`, `# tombi: lint.rules.deprecated.disabled = true`, and in `tombi.toml` / `[[schemas]]` / `[[overrides]]` blocks `table-keys-order.enabled = false` / `array-values-order.enabled = false`.
  - **Verification caveat:** Indexed excerpts showed _both_ `.disabled = true` (value comment directives) and `.enabled = false` (`tombi.toml` schema/override blocks and at least one comment-directive excerpt), plus one excerpt showing `format.rules.table-keys-order = "disabled"`.
    Because the raw schema and parser source were not directly fetched, treat the exact property spelling across Tombi versions as **unverified**; what _is_ verified is the **model**: individual rule paths set to a boolean/value rather than an ESLint-style rule list mask.
- **Precedence:** Comment directives outrank sub-schemas, root schemas, `tombi.toml`, and defaults.
- **Unverified:** Range directives, unused-directive reporting, unknown-key error behavior, reason comments, and any CLI flag overriding inline directives.

### 14. Taplo (`tamasfe/taplo`)

- **Sources:** [taplo.tamasfe.dev/configuration/directives.html](https://taplo.tamasfe.dev/configuration/directives.html), [github.com/tamasfe/taplo](https://github.com/tamasfe/taplo)
- **Inline ignore directives:** **None.** Taplo's only documented directive is header `#:schema <path-or-url>` at the top of the document. Inline `# taplo:ignore` comments have been requested in upstream issues but are not supported.
- **Exclusions:** Handled exclusively in `taplo.toml` via `exclude = [...]` globs and `[[rule]]` selector blocks.

---

## Cross-cutting analysis

### 1. Scope mechanisms

| Mechanism                                       | Tools using it                                                                                                                        | Key placement constraint                                                                                                                                   |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **File-level (top-anchored)**                   | `ryl`, `yamllint`, Biome (`biome-ignore-all`), ShellCheck, Tombi (`#:tombi`), `toml-fmt`                                              | Line 1 (`ryl`/`yamllint`), after shebang before code (ShellCheck), top of file (Biome), leading block + blank line (`toml-fmt`)                            |
| **File-level (anywhere)**                       | `rumdl` (`-disable-file`), `markdownlint` (`-disable-file`), ESLint/Stylelint (no `enable`)                                           | Applies retroactively to the whole file; ESLint/Stylelint only apply _from the comment onward_ unless placed on line 1                                     |
| **File-level (config only)**                    | `jscpd`, Prettier (`.prettierignore`), `ruff format`, `rustfmt` (unstable), Taplo                                                     | Zero inline file-skip directive; keeps file opt-out centralized in config                                                                                  |
| **Next AST node / subtree**                     | Prettier, Biome (`biome-ignore`), `rustc`/`Clippy`/`rustfmt`, ShellCheck, Tombi, `toml-fmt`                                           | Attaches to one syntactic node (entry, table subtree, `[[...]]` element, function, statement, compound block)                                              |
| **Next physical line**                          | `ryl`/`yamllint` (standalone `disable-line`), `rumdl`, `markdownlint`, ESLint, Stylelint                                              | Works poorly for multi-line TOML tables or nested blocks; natural for line-oriented lints                                                                  |
| **Same physical line**                          | `ryl`, `yamllint`, `rumdl`, `markdownlint`, ESLint, Stylelint, Ruff (`# noqa`, `# fmt: skip`)                                         | Explicitly **rejected** by ShellCheck (`SC1126`) and absent from Prettier, Biome, `toml-fmt`                                                               |
| **Range (`start`/`end` or `disable`/`enable`)** | `ryl`, `yamllint`, `rumdl`, `markdownlint`, `jscpd`, ESLint, Prettier (MD only), Ruff (`disable[]` + `fmt: off/on`), Biome, Stylelint | Useful for consecutive lines/entries inside a container without wrapping them in a parent node; `rumdl`/`markdownlint` add stack-based `capture`/`restore` |

### 2. Selective per-rule/option vs blanket `all`

There is a sharp, consistent split across the ecosystem:

- **Blanket-only formatters** (**Prettier**, **Black / Ruff `fmt`**, **`rustfmt`**, and **`jscpd`**):
  Opinionated AST-to-doc printers compute layout holistically (wrapping, indentation, commas, quotes interact during doc printing). Skipping one knob like `printWidth` inside an otherwise formatted node is either meaningless or undefined, so they expose only blanket node/range opt-outs (`prettier-ignore`, `# fmt: off`/`on`/`skip`, `#[rustfmt::skip]`).
- **Rule-list linters** (**ESLint**, **Stylelint**, **Ruff**, **`ryl`**, **`yamllint`**, **`rumdl`**, **`markdownlint`**, **ShellCheck**, **`rustc`/Clippy**, **Biome**):
  Rules run as independent diagnostics, so disabling 1–N named rules while keeping the rest is the universal norm. Several newer/stricter tools deliberately **discourage or disallow blanket disables**:
  - `rumdl` flags blanket disables via `MD098`.
  - Ruff's `# ruff: disable[...]` requires explicit codes (no blanket form).
  - Biome requires a tool/category/group/rule target (`format`, `lint`, `lint/suspicious/noDebugger`).
- **Configurable formatters with independent passes** (**Tombi**, **`toml-fmt`**):
  Unlike Prettier or `rustfmt`, configurable TOML formatters include orthogonal passes (key sorting, array sorting, table collapsing/expansion, entry alignment, quote style, trailing commas). Two designs appear:
  1. **Tombi's config-path override model** (`# tombi: format.rules.<name>.disabled = true` or `.enabled = false`): reuses config paths directly, avoids a second list syntax, and handles both soft value overrides and disabling in one namespace. Its drawback is verbosity when disabling multiple rules (one comment line per rule) and no built-in `all` shorthand.
  2. **`toml-fmt`'s ESLint-style mask model** (`disable = ["sort_keys", "quote.style"]` / `disable-next-node = [...]`): compact for multiple passes, supports `all` and `[]`, and cleanly separates "turn off pass X" from "set option X to value Y".

### 3. Precedence vs CLI flags and configuration

Across the inspected tools, three distinct precedence models appear:

1. **Inline overrides config and CLI, with an explicit CLI kill-switch** — the dominant linter pattern:
   - ESLint: inline > `--rule` / config; overridden by `--no-inline-config`.
   - Stylelint: inline > config; overridden by `--ignore-disables`.
   - Ruff: inline `# noqa` > config; overridden by `--ignore-noqa`.
   - `markdownlint`: inline > config; overridden by `noInlineConfig: true`.
2. **Scoped severity ceiling / floor** — `rustc` / Clippy:
   - Inline `#[allow]` overrides `#[deny]` and CLI `-D` / `--deny`.
   - CLI `-F` / `--forbid` (or `#![forbid]`) **cannot** be overridden by inline `#[allow]` or `#[expect]`.
   - CLI `--cap-lints` overrides everything downward (for third-party dependencies).
3. **Inline always wins (or no documented escape hatch)**:
   - Tombi documents comment directives above schemas and `tombi.toml` (no kill-switch verified).
   - `toml-fmt` splits precedence by directive kind ([src/directives.rs](../../src/directives.rs#L253-L289), [README.md](../../README.md#L64-L65)):
     - **Soft directives** (`table_depth = 1`, `quote.keys = "remove"`, etc.): config file < directive < **CLI flag**.
     - **Hard `DisableMask`** (`disable` / `disable-next-node`): config file < CLI flag < **`DisableMask`** — and no `--no-inline-config` flag exists in [src/main.rs](../../src/main.rs#L176-L300).

### 4. Unused disables, unknown rule names, and reason comments

| Concern                | Ecosystem trend                                                                                                                                                                                                                                                                                  |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Unused disables**    | Widely adopted as a first-class feature to fight comment rot: ESLint (`reportUnusedDisableDirectives`), Stylelint (`reportNeedlessDisables`), Ruff (`RUF100`, on by default), Biome (`suppressions/unused`), `rumdl` (`MD087`, opt-in), `rustc` (`#[expect]` + `unfulfilled_lint_expectations`). |
| **Unknown rule names** | Nearly universal strictness: hard error (`yamllint`, ESLint `Definition for rule ...`, `toml-fmt`), lint error/warning (`RUF102`, Stylelint `reportInvalidScopeDisables`, `rustc` `unknown_lints`, ShellCheck `SC1107`), or stderr warning with typo suggestions (`rumdl`).                      |
| **Reason comments**    | Moving from optional to encouraged/required: optional `-- <reason>` (ESLint, Stylelint with opt-in `reportDescriptionlessDisables`), optional `# <reason>` (ShellCheck), structured `reason = "..."` (`rustc`/Clippy), **mandatory** `: <explanation>` (Biome).                                  |

---

## Direct design takeaways for `toml-fmt`

### Current baseline in `toml-fmt`

From [src/directives.rs](../../src/directives.rs), [src/config.rs](../../src/config.rs),
[src/main.rs](../../src/main.rs), [docs/adr/0006-disable-option-masks.md](../../docs/adr/0006-disable-option-masks.md),
and [GLOSSARY.md](../../GLOSSARY.md):

- Single `# toml-fmt:` prefix. Document scope = leading comment block separated from the first TOML
  content token by at least one blank line; attached scope = contiguous comment block directly above
  a node with no blank line ([src/directives.rs](../../src/directives.rs#L369-L428)).
- `disable = [...]` is document-only; `disable-next-node = [...]` is attached-only (and errors if
  followed by a blank line or EOF, [src/directives.rs](../../src/directives.rs#L420-L425)).
- 25 named `FormatterOption` entries ([src/directives.rs](../../src/directives.rs#L17-L120)):
  - 3 document-only: `end_of_line`, `insert_final_newline`, `trim_trailing_whitespace` (rejected
    individually in `disable-next-node`).
  - `toml_version` and `sort_method` are intentionally excluded from masks.
  - `all` sets all bits (`DisableMask::all()`).
- Masks union down child scopes ([src/directives.rs](../../src/directives.rs#L219-L234)), and
  disabled options beat both config files and explicit CLI flags.
- Soft directives (`array_tables_order`, `table_keys_order`, `sort_method`/`method`, `table_depth`,
  `expand_tables`, `collapse_tables`, `quote.keys`, `quote.style`) yield to explicit CLI flags
  ([src/directives.rs](../../src/directives.rs#L253-L289)).
- Unknown directive keys and unknown formatter option names fail with exit code 3.

### Should `toml-fmt` keep dedicated `disable` / `disable-next-node` vs using `<opt> = false` / `.disabled = true`?

**Yes — keeping dedicated `disable` / `disable-next-node` masks remains justified** for four
concrete reasons grounded in `toml-fmt`'s option model:

1. **Most options have no "preserve source" config value.** Out of 25 `FormatterOption` values in
   [src/directives.rs](../../src/directives.rs#L17-L120), only a subset (`sort_* = false`,
   `align_* = false`, `quote.* = "preserve"`, `end_of_line = "auto"`) act as no-ops. Options such as
   `indent_style`, `indent_width`, `line_width`, `table_blank_lines`, `allowed_blank_lines`,
   `array_trailing_comma`, `insert_final_newline`, `trim_trailing_whitespace`,
   `collapse_empty_tables`, and `table_depth` have **no** `"preserve"` value (and `table_depth`
   cannot be set to `None` via TOML inline-table syntax because TOML has no `null`).
2. **Semantic distinction between soft preference and hard lock-in.** Soft directives are per-file or
   per-table style hints that CLI flags (e.g., `--quote-style double`) are expected to override.
   `DisableMask` protects hand-crafted or generated TOML from being rewritten even under explicit
   CLI flags — matching ESLint/Stylelint/Ruff defaults. Tombi's single-namespace model blurs those
   two intents.
3. **Multi-pass ergonomics and `all`.** Formatting a hand-aligned TOML table often needs
   `disable-next-node = ["all"]` or `["sort_keys", "align_entries", "quote.style"]` in a single
   line. Per-option `.disabled = true` forces N separate lines and cannot express `all` cleanly.
4. **Node scope fits TOML.** Rejecting `disable-next-line` in favor of `disable-next-node`
   ([docs/adr/0006-disable-option-masks.md](../../docs/adr/0006-disable-option-masks.md))
   matches Prettier, Biome, `rustc`/`rustfmt`, and ShellCheck's AST-oriented attachment rather than
   line-oriented YAML/Markdown linters.

### Notable gaps and tradeoffs to consider

1. **No CLI escape hatch (`--no-inline-config` / `--ignore-disables`):**
   ESLint (`--no-inline-config`), Stylelint (`--ignore-disables`), Ruff (`--ignore-noqa`), and
   `markdownlint` (`noInlineConfig`) all let CI or users temporarily bypass inline disables. Today
   in [src/main.rs](../../src/main.rs), nothing can override a `DisableMask` (not even an explicit
   CLI flag like `--sort-keys=true`). If `toml-fmt` ever adds one flag, `--no-inline-config` (or
   `--ignore-disables` if soft directives should stay active) is the single highest-value gap
   relative to peer tools.
2. **No unused-disable reporting:**
   Peer linters increasingly detect dead disables (Ruff `RUF100`, Biome `suppressions/unused`,
   ESLint `reportUnusedDisableDirectives`, Stylelint `reportNeedlessDisables`, `rumdl` `MD087`,
   `rustc` `#[expect]`). In `toml-fmt`, disabling `sort_keys` when `sort_keys = false` globally or
   attaching `table_depth` to a scalar entry produces no warning. Note the tradeoff: for a
   _formatter_, "unused" depends on whether the input _would have changed_ under that option (not
   just whether the option is enabled), which is subtler than checking lint violations — so an
   opt-in check (like `rumdl`'s `MD087` or ESLint's `reportUnusedDisableDirectives`) is safer than
   making it a hard error.
3. **No reason-comment syntax (and a TOML parser gotcha):**
   `parse_directive_body` parses the payload via `format!("__d = {{ {body} }}")`
   ([src/directives.rs](../../src/directives.rs#L575-L580)). Because of that wrapping, **neither**
   `-- reason` (ESLint/Stylelint) **nor** trailing `# reason` (ShellCheck) works today — a trailing
   `# reason` comments out the closing `}` and fails directive parsing. A standalone comment line
   above the directive works, but is untied and unenforceable. If inline reasons are ever desired,
   strip trailing `# ...` (outside strings) or `-- ...` _before_ wrapping in `__d = { ... }`.
4. **No range directive (`start`/`end` or `disable`/`enable`):**
   `disable-next-node` cleanly covers entries, `[table]` subtrees, and `[[...]]` elements, but
   cannot wrap an arbitrary contiguous subset of keys inside a single large table (a case where
   `jscpd`, Ruff `# fmt: off`/`on`, ESLint, Stylelint, and Biome use ranges). Whether TOML needs
   partial-table ranges depends on real user demand; note Prettier restricts
   `prettier-ignore-start`/`end` to Markdown for similar complexity reasons.
5. **Two minor observations found while inspecting local files:**
   - **Research-note drift:** [toml-comment-directive-styles.md](./toml-comment-directive-styles.md)
     still describes the earlier dual `#:toml-fmt` + `# toml-fmt:` implementation rather than the
     current single `# toml-fmt:` parser in [src/directives.rs](../../src/directives.rs).
   - **`disable-next-node = ["all"]` bitmask detail:** In
     [src/directives.rs](../../src/directives.rs#L668-L672), `name == "all"` assigns
     `DisableMask::all()`, which sets all 25 bits including the 3 document-only options
     (`end_of_line`, `insert_final_newline`, `trim_trailing_whitespace`). [README.md](../../README.md#L204-L209)
     documents that file-level options remain controlled only by document-level `disable`; that
     holds as long as those 3 passes inspect `document_disabled_mask()` rather than
     `disabled_options(path)`. (We did not audit those call sites during this research pass.)

## Sources

### External primary sources (checked via web search, 2026-12-29)

- **ryl:** [github.com/owenlamont/ryl](https://github.com/owenlamont/ryl), [ryl-docs.pages.dev](https://ryl-docs.pages.dev/)
- **yamllint:** [yamllint.readthedocs.io](https://yamllint.readthedocs.io/)
- **rumdl:** [github.com/rvben/rumdl](https://github.com/rvben/rumdl), [rumdl.dev](https://rumdl.dev/) (`MD087`, `MD098`, `docs/inline-configuration.md`)
- **markdownlint:** [github.com/DavidAnson/markdownlint](https://github.com/DavidAnson/markdownlint)
- **jscpd:** [jscpd.dev](https://jscpd.dev/), [github.com/kucherenko/jscpd](https://github.com/kucherenko/jscpd)
- **ESLint:** [eslint.org](https://eslint.org/)
- **Prettier:** [prettier.io/docs/en/ignore.html](https://prettier.io/docs/en/ignore.html), [github.com/prettier/prettier/blob/main/docs/ignore.md](https://github.com/prettier/prettier/blob/main/docs/ignore.md)
- **Ruff:** [docs.astral.sh/ruff/linter/](https://docs.astral.sh/ruff/linter/), [github.com/astral-sh/ruff](https://github.com/astral-sh/ruff) (`RUF100`, `RUF102`, `RUF103`, formatter suppression docs)
- **Biome:** [biomejs.dev](https://biomejs.dev/), [github.com/biomejs/biome](https://github.com/biomejs/biome)
- **Stylelint:** [stylelint.io](https://stylelint.io/)
- **rustc / Clippy / rustfmt:** [doc.rust-lang.org](https://doc.rust-lang.org/) (lint levels, RFC 2383 `#[expect]` / `reason = "..."`, `--cap-lints`, `--forbid`), [github.com/rust-lang/rustfmt](https://github.com/rust-lang/rustfmt)
- **ShellCheck:** [github.com/koalaman/shellcheck](https://github.com/koalaman/shellcheck), [shellcheck.net](https://shellcheck.net/) (`SC1107`, `SC1126`, `SC2034`)
- **Tombi:** [tombi-toml.github.io/tombi/docs/comment-directive](https://tombi-toml.github.io/tombi/docs/comment-directive), [tombi-toml.github.io/tombi/v1.12.2/docs/formatter/auto-sorting](https://tombi-toml.github.io/tombi/v1.12.2/docs/formatter/auto-sorting), [github.com/tombi-toml/tombi](https://github.com/tombi-toml/tombi)
- **Taplo:** [taplo.tamasfe.dev/configuration/directives.html](https://taplo.tamasfe.dev/configuration/directives.html), [github.com/tamasfe/taplo](https://github.com/tamasfe/taplo)

### Local repository sources

- [src/directives.rs](../../src/directives.rs)
- [src/config.rs](../../src/config.rs)
- [src/main.rs](../../src/main.rs)
- [docs/adr/0006-disable-option-masks.md](../../docs/adr/0006-disable-option-masks.md)
- [GLOSSARY.md](../../GLOSSARY.md)
- [README.md](../../README.md)
- [toml-comment-directive-styles.md](./toml-comment-directive-styles.md)
