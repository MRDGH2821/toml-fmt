# `usage-rs` Migration Evaluation (Issue #22)

**Date:** 2026-12-28
**Scope:** Evaluating migrating `toml-fmt` from `clap` 4.6.10 to `usage-rs` 7.x.
**Verdict:** **NO-GO** — keep `clap` 4 for now. Use `clap_complete` (for shell completions with zero external runtime dependency) and/or `clap_usage` (if a `.usage.kdl` spec is wanted) instead of rewriting the CLI parser.

> **Evidence boundary note:** Network access in this session was via web search summaries of primary sources
> (`usage.jdx.dev`, `github.com/jdx/usage`, `docs.rs/usage-rs`, `github.com/jdx/mise`, `newreleases.io`).
> Direct raw file fetches of `usage-rs/Cargo.toml`, `lib/Cargo.toml`, `derive/Cargo.toml`, and
> `usage-rs/src/completion.rs` could not be performed, so exact items that could not be inspected verbatim are
> explicitly marked **Could not verify** below. All local `toml-fmt` files were read directly.

---

## Executive Summary

1. **Completions runtime model:** `usage-rs` supports Bash, Zsh, Fish, PowerShell (`pwsh`), Nushell (`nu`),
   and Elvish via its opt-in `completions` feature (`Cli::completion_script(...)` and
   `usage_rs::completion::Completion`). Docs explicitly say `usage-rs` can serve completions **directly from
   the binary without requiring the external `usage` CLI on `PATH`** (unlike standalone `usage generate
completion` scripts, which call `usage complete-word`). However, we **could not verify** the verbatim
   generated shell script template or whether any static zero-subprocess script mode exists.
2. **Dependency graph & size:** `usage-rs` is completely free of `clap`. Its `usage-argv` runtime is
   dependency-free/zero-allocation, and `usage-lib` avoids external `kdl`, `miette`, `clap`, `serde`, and
   `tokio` by vendoring a trimmed `kdl-rs` copy and a minimal `miette.rs` shim. Since v7.0.0, `usage-derive`
   also stopped reading `Cargo.toml` (removing `toml` from proc-macro deps). Still, in `toml-fmt`'s
   `Cargo.lock`, `syn`/`quote`/`proc-macro2`/`unicode-ident` are **already pulled in** by `serde_derive` (via
   `toml_datetime`), so removing `clap` will not eliminate proc-macro compile deps. Exact `usage-rs`
   transitive deps and release binary size delta **could not be verified**.
3. **CLI compatibility:** Most `toml-fmt` constructs map to `usage-rs` (`require_equals` + `default_missing`, `conflicts`, `ValueEnum` with `#[usage(name = "...")]`, `after_help`, `unknown_flags = "error"`, `args_override_self = false`), **but** several critical behaviors need hands-on testing before committing:
   - `usage-rs` defaults are **permissive** (`unknown_flags` treated as values, `args_override_self` last-one-wins) — forgetting `unknown_flags = "error"` silently breaks strict CLI error handling.
   - `toml-fmt` relies on exit code `2` and `toml-fmt:` stderr prefix on usage errors (via `Cli::try_parse()`); `usage` itself uses exit code `1` for usage errors.
   - `toml-fmt` parses repeatable `--expand-tables`/`--collapse-tables` with custom `split_unquoted_commas()` (no `value_delimiter = ','`), so `usage-rs` must not auto-split commas.
   - 12 `Option<bool>` flags (`--sort-keys`, `--sort-keys=true`, `--sort-keys=false`, `--sort-keys config.toml`) and the upcoming #23 optional `init` subcommand alongside variadic `[PATH]...` (`./init`, `-- init`) hit documented subtle areas in `migrating-from-clap.md`.
4. **Maturity & adoption:** `usage-rs` shares the `jdx/usage` monorepo version number (`7.7.0` in root `Cargo.toml`; latest release observed is `v7.8.0` in Dec 2026; v7.0.0 shipped Oct 14, 2026 with breaking changes). `jdx/mise` **does** use `usage-rs` (`7.0`). However, no notable external (non-`jdx`) Rust CLI adopters could be verified.

---

## 1. `usage-rs` Completion Runtime Model

### Verified

- **Feature & API:** `usage-rs` gates shell completion support behind the optional Cargo feature `completions`.
  - Programmatic script generation: `Cli::completion_script(usage_rs::complete::Shell::Zsh)`.
  - Built-in subcommand helper: `usage_rs::completion::Completion` (exposes `<bin> completion <shell>` and `--install`).
  - Dynamic completion hook: `Cli::app().completion_app()`, plus the reserved `__usage_spec__` endpoint that emits the binary's KDL spec on stdout.
  - Attribute `#[usage(bin = "...", completion)]` enables built-in completion handling.
- **Supported shells (6):**
  - `bash`
  - `zsh`
  - `fish`
  - `powershell` (also `pwsh`)
  - `nushell` (also `nu`)
  - `elvish`
- **No external `usage` binary needed with `usage-rs` `completions` feature:**
  - While standalone scripts generated via the `usage` CLI (`usage generate completion ...`) invoke the
    external `usage` binary (`usage complete-word`) at `<Tab>` time, `docs/rust/migrating-from-clap.md` and
    `usage.jdx.dev/rust/*` explicitly contrast this with `usage-rs`'s built-in `completions` feature, stating
    that `Cli::completion_script(...)` allows the compiled Rust binary to serve completions directly without
    requiring the external `usage` binary on `PATH`.
- **Dynamic thin-wrapper design:** `usage` completion scripts are described as lightweight wrapper scripts that query a completion handler dynamically on `<Tab>` press (rather than baking large static option trees into shell scripts).

### Could Not Verify (and Why)

- **Exact shell script emitted by `Cli::completion_script(...)`:** Raw source files
  (`usage-rs/src/completion.rs` or equivalent) were not retrievable verbatim, so we could not confirm the
  exact hidden subcommand/flag name invoked by the script (e.g., `<bin> __usage_complete__` vs `<bin>
complete-word`) or confirm there is zero fallback reference to `usage` in any shell adapter (especially
  `nushell`, `powershell`, or `elvish`).
- **Static zero-subprocess script mode:** Could not verify whether `usage-rs` can emit purely static completion scripts (zero subprocess invocation at `<Tab>` time, like `clap_complete::generate`). All documented `usage` completion mechanisms describe dynamic `<Tab>`-time evaluation.

---

## 2. Dependency Graph, Features, & Binary Size Impact

### Current `toml-fmt` Baseline (Verified Locally)

From [Cargo.toml](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/Cargo.toml) and [Cargo.lock](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/Cargo.lock):

- Direct dependencies:
  - `clap = { version = "4.6.10", features = ["derive"] }`
  - `toml_edit = "0.25.22"`
  - `libc = "0.2.191"` (unix target only)
- Total locked packages: **34** (33 external crates + `toml-fmt` 0.1.2).
- `clap` contributes **17 packages** directly (including 4 Windows-only crates):
  - `clap`, `clap_builder`, `clap_derive`, `clap_lex`, `heck`, `strsim`
  - `anstream`, `anstyle`, `anstyle-parse`, `colorchoice`, `is_terminal_polyfill`, `utf8parse`
  - Windows-only: `anstyle-query`, `anstyle-wincon`, `once_cell_polyfill`, `windows-link`, `windows-sys`
- **Important shared deps already locked via `toml_edit`:**
  - `toml_edit 0.25.22` → `toml_datetime 1.1.3+spec-1.1.0` → `serde_core 1.0.230` → `serde_derive 1.0.230` → `proc-macro2`, `quote`, `syn`, `unicode-ident` (plus `indexmap`, `equivalent`, `hashbrown`, `winnow`, `memchr`, `toml_parser`, `toml_writer`).
  - Therefore, replacing `clap` does **not** remove `syn`/`quote`/`proc-macro2`/`unicode-ident` from `toml-fmt`'s build graph.

### `usage-rs` Dependencies & Features

#### Verified

- **Latest version seen:** `7.8.0` (released December 2026); `Cargo.toml` search results showed workspace crates at `7.7.0`.
- **Facade architecture:** `usage-rs` wraps internal workspace crates (`usage-argv`, `usage-derive`, `usage-lib`, `usage-config`, `usage-validation`, `usage-test`), all versioned together.
- **No `clap` dependency:** `usage-rs` replaces `clap` completely; it does not depend on `clap`.
- **`usage-argv`:** Designed as a **dependency-free, zero-allocation** runtime for compiler-emitted static parse tables.
- **`usage-lib`:** Explicitly avoids external `kdl`, `miette`, `clap`, `serde`, and `tokio` by bundling:
  - a trimmed internal copy of `kdl-rs` (`src/kdl/`) for KDL v2 parsing/formatting/spans (without serde/miette),
  - a minimal `miette.rs` compatibility layer (`src/miette.rs`).
- **v7.0.0 proc-macro diet (#1532):** `usage-derive` no longer parses `Cargo.toml` at compile time, removing `toml` from downstream builds. It unconditionally emits `::usage_rs::...` paths (so renaming the dependency requires `#[usage(crate = ...)]` on derives).
- **Cargo features:**
  - Default features include derive macros, argv runtime, help rendering, and clap-shaped diagnostics (search snippet cited `default = ["derive", "help", "diagnostics"]`).
  - Optional features: `completions`, `config`, `validation` (uses `expr-lang`), `spec` (for exposing low-level spec/sub-crate APIs).
- **Runtime performance:** `usage.jdx.dev` notes zero heap allocations for a bare parse via static tables vs `clap`'s runtime command-tree construction. However, it also notes heavy macro expansion can **increase local debug rebuild times** for very large CLIs.

#### Could Not Verify (and Why)

- **Exact `Cargo.toml` contents** of `usage-rs/Cargo.toml`, `lib/Cargo.toml`, and `derive/Cargo.toml` — could not confirm the exact list of remaining transitive dependencies (e.g., `regex`, `indexmap`, `owo-colors`, `unicode-width`, `tera`, `heck`, `strsim`, `thiserror`), especially when `features = ["completions"]` is enabled.
- **Measured release binary size delta:** Could not build a comparison binary inside the offline sandbox, and no published benchmark comparing `toml-fmt`-sized CLIs (`clap 4` vs `usage-rs` with `completions`) was found. Because `usage-rs` ships a vendored KDL parser/formatter + help/completion machinery, it is **not proven** to produce a smaller binary than `clap 4` for a ~25-flag CLI.

---

## 3. Exact `toml-fmt` CLI Compatibility Audit

Local files inspected in full:

- [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs) (lines 1–668)
- [tests/cli_e2e.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/cli_e2e.rs) (lines 1–165)
- [tests/cli_modes.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/cli_modes.rs) (lines 1–290)
- [tests/cli_config.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/cli_config.rs) (lines 1–401)
- [tests/common/mod.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/common/mod.rs) (lines 1–130)
- Relevant assertions in [tests/table_reshape.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/table_reshape.rs#L832-L835) and [tests/quoting.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/quoting.rs#L470-L496).

| `toml-fmt` Construct                                                                                                                                                                                    | Local Reference                                                                                                                                                                                                                                                                                                                                                                         | `usage-rs` Support                                 | Notes / Gotchas                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **12 optional `Option<bool>` flags** (`require_equals = true`, `num_args = 0..=1`, `default_missing_value = "true"`): `--sort-keys`, `--sort-keys=true`, `--sort-keys=false`, `--sort-keys config.toml` | [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs#L186-L346)                                                                                                                                                                                                                                                                                                | **Supported conceptually — verify edge cases**     | `usage-rs` explicitly replaces `num_args(0..=1)` with `default_missing = "..."` + `require_equals` (documented example: `#[usage(long, default_missing = "always", require_equals)] color: Option<String>`). **Unverified:** whether `Option<bool>` with `default_missing = "true"` + `require_equals` handles `--sort-keys config.toml` as positional and `--sort-keys=false` as `Some(false)` identically to `clap`.                                         |
| **Strict unknown & duplicate flags**                                                                                                                                                                    | [tests/cli_e2e.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/cli_e2e.rs#L73-L84)                                                                                                                                                                                                                                                                                        | **Opt-in (major gotcha!)**                         | `usage-rs` defaults are **permissive**: unknown flags parse as values and scalar flags are last-one-wins. Must set `#[usage(unknown_flags = "error", args_override_self = false)]` to match `clap`.                                                                                                                                                                                                                                                            |
| **`conflicts_with_all = ["check", "diff"]` on `-i` / `--in-place`**                                                                                                                                     | [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs#L155-L156), [tests/cli_modes.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/cli_modes.rs#L84-L97)                                                                                                                                                                                          | **Supported (simple sibling flags)**               | `usage-rs` supports `conflicts` between flags. `migrating-from-clap.md` notes partial support for positional/cross-flatten relationships, which does not affect `-i` vs `--check`/`--diff`.                                                                                                                                                                                                                                                                    |
| **`ValueEnum` with custom names** (`v1.0.0`, `v1.1.0`, `version_sort`, etc.)                                                                                                                            | [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs#L25-L133), [tests/cli_e2e.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/cli_e2e.rs#L61), [tests/cli_config.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/cli_config.rs#L384)                                                                                              | **Supported**                                      | Replace `#[derive(ValueEnum)]` with `#[derive(usage_rs::ValueEnum)]` and `#[value(name = "...")]` with `#[usage(name = "...")]`. Verify dots (`v1.0.0`) round-trip through KDL spec export and shell completions.                                                                                                                                                                                                                                              |
| **Repeatable & comma-separated `Option<Vec<String>>`** (`--expand-tables`, `--collapse-tables`)                                                                                                         | [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs#L216-L222), [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs#L358-L446), [tests/table_reshape.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/table_reshape.rs#L832-L835)                                                                                      | **Verify exact semantics**                         | `toml-fmt` intentionally omits clap's `value_delimiter = ','` and splits unquoted commas itself via `split_unquoted_commas()` so quoted TOML keys containing commas are preserved. **Unverified:** whether `usage-rs` leaves raw strings unsplit and collects repeated `--expand-tables a --expand-tables b` into `Some(vec!["a", "b"])`.                                                                                                                      |
| **Integer parsing (`usize`)**                                                                                                                                                                           | [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs#L176-L236), [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs#L503-L518)                                                                                                                                                                                                      | **Supported via `FromStr`**                        | `usage-rs` rejects custom `value_parser` closures, but `usize` uses `FromStr` and `toml-fmt` already enforces `> 0` manually after parsing.                                                                                                                                                                                                                                                                                                                    |
| **Exit code `2` & `toml-fmt:` stderr prefix on usage errors**                                                                                                                                           | [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs#L18), [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs#L479-L501), [tests/cli_e2e.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/cli_e2e.rs#L73-L84), [tests/common/mod.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/common/mod.rs#L90-L115) | **Custom wrapper required — exact API unverified** | Tests assert `exit == 2`, empty `stdout`, and `stderr.starts_with("toml-fmt:")`. Note that the `usage` CLI uses exit code **`1`** for usage errors (not `2`). `usage-rs` exposes `try_parse_from`, `Error::Help`/`Error::Version`, and `render_failure`, so `main.rs` would need to intercept parse errors, strip any `"error: "` prefix (exact string format unverified), prepend `toml-fmt: ` (with ANSI color when enabled), and return `EXIT_USAGE` (`2`). |
| **`-h`, `--help`, `-V`, `--version`, `after_help`**                                                                                                                                                     | [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs#L135-L152), [tests/cli_e2e.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/cli_e2e.rs#L116-L135)                                                                                                                                                                                            | **Supported**                                      | `after_help` is supported in `usage-rs`. Tests assert stdout contains `"default: v1.1.0"`, `"Examples:"`, and `env!("CARGO_PKG_VERSION")` for all four flags. Exact layout may differ slightly from `clap`, though those substrings should remain present.                                                                                                                                                                                                     |
| **Positional `[PATH]...` including `-` and `-- -weird.toml`**                                                                                                                                           | [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs#L348-L350), [tests/cli_e2e.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/cli_e2e.rs#L14-L23), [tests/cli_e2e.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/cli_e2e.rs#L99-L112)                                                                                           | **Verify in spike**                                | Standard POSIX `--` termination and literal `-` stdin sentinel need direct test verification in `usage-argv`.                                                                                                                                                                                                                                                                                                                                                  |
| **Upcoming #23 `init` subcommand** (optional subcommand; reject formatting/mode/`--config` flags alongside `init`; treat `./init` and `-- init` as filenames)                                           | Not yet implemented in `src/main.rs`                                                                                                                                                                                                                                                                                                                                                    | **Partial / Subtle Risk**                          | `usage-rs` provides `args_conflicts_with_subcommands` and `subcommand_negates_reqs`, but `migrating-from-clap.md` notes caveats around positional/subcommand interactions and relationships. Disambiguating an optional `init` subcommand from variadic `[PATH]...` (plus `./init` and `-- init`) would need careful verification against `usage-argv`.                                                                                                        |

### Additional `migrating-from-clap.md` Gotchas (Verified)

- No runtime builder API (`Command`, `ArgMatches`, `CommandFactory`) in `usage-rs`'s typed path (not an issue for `toml-fmt`, which uses derive).
- No `from_global` or custom `value_parser` closures (not used by `toml-fmt`).
- No prefix inference for long flags or subcommands (not relied on by `toml-fmt`).
- `clap_usage::spec_with_report` (if staying on `clap` and exporting a spec) warns that opaque setters like `default_missing_value` and parts of the `requires` family cannot always be automatically inferred and should be audited.

---

## 4. Maturity & Ecosystem Adoption

### Verified

- **Why v7 already?** `usage-rs` shares the **`jdx/usage` monorepo version**. Root `Cargo.toml` pins
  `usage-argv`, `usage-config`, `usage-derive`, `usage-lib`, `usage-rs`, `usage-dynamic`, `usage-test`, and
  `usage-validation` at the same `7.x` version (`7.7.0` observed in `Cargo.toml`, `v7.8.0` in Dec 2026 release
  notes). Only `clap_usage` is versioned independently (`5.0.0`). `usage-rs` existed in `6.x` before v7.0.0
  bumped the monorepo.

- **Does `jdx/mise` use `usage-rs`?** **Yes.** `jdx/mise`'s `Cargo.toml` declares:

  ```toml
  usage_rs = { package = "usage-rs", version = "7.0", features = [
      "completions",
      "config",
      "diagnostics",
      "validation",
  ] }
  ```

- **Release cadence & API churn:** Very active — `v7.0.0` shipped October 14, 2026 (breaking derive macro crate-resolution change removing `Cargo.toml` parsing; removed `usage generate fig`; removed `argv` metadata fields from public API), followed by `v7.6.1`, `v7.7.0`, and `v7.8.0` by December 2026 (~8 minor releases in ~2.5 months).

### Could Not Verify (and Why)

- **External (non-`jdx`) Rust CLI adopters:** Web search did not surface any notable third-party Rust CLIs using `usage-rs` outside `jdx/usage` and `jdx/mise`. Ecosystem adoption outside `jdx` appears very early.

---

## Verdict & Recommendation

### **NO-GO** for migrating `toml-fmt` from `clap` to `usage-rs`

**Reasons:**

1. **Low payoff for `toml-fmt`'s footprint:** `toml-fmt` already has a clean, working `clap` 4.6.10 derive CLI passing all integration tests. `syn`/`quote`/`proc-macro2` remain in the lockfile via `toml_edit` → `toml_datetime` → `serde_derive` either way.
2. **Unverified critical details:** Exact transitive deps/binary size of `usage-rs` (with its vendored KDL
   parser/formatter and `completions`), verbatim generated completion script contents (confirming zero `usage`
   binary dependency across all 6 shells), `Option<bool>` + `require_equals` + `default_missing = "true"`,
   unquoted-comma `Option<Vec<String>>`, exit code `2` / `toml-fmt:` stderr error formatting, and optional
   `init` subcommand vs variadic `[PATH]...` (`./init`, `-- init`).
3. **Ecosystem & stability risk:** `usage-rs` is moving fast (v7.0.0 breaking release in Oct 2026, v7.8.0 in Dec 2026) with no verified major adopters outside `jdx`'s own repositories, vs `clap` 4's long-term stability and ubiquitous ecosystem support.

### Recommended Alternatives

- **Need shell completions with zero external runtime dependency?** Add `clap_complete` (static scripts, zero subprocess at `<Tab>` time) or `clap_complete`'s dynamic completion engine while keeping `clap` 4.
- **Need a portable `.usage.kdl` spec / generated docs too?** Add `clap_usage` (`5.0.0`) as an optional adapter on top of `clap::Command` (auditing `default_missing_value` and `conflicts_with_all` since `spec_with_report` flags opaque setters).
- **Re-evaluate `usage-rs` only if:** `usage-rs` stabilizes its 7.x/8.x API, gains broader external adoption, and a small spike crate confirms:
  1. `Cli::completion_script` produces scripts with zero reference to external `usage` across all target shells.
  2. Release binary size and compile time are better than or comparable to `clap` + `clap_complete`.
  3. All 12 `Option<bool>` flags, repeatable `--expand-tables`/`--collapse-tables` with quoted commas, exit code `2` with `toml-fmt:` prefix, `--`/`-`, and optional `init` subcommand pass `toml-fmt`'s CLI test suite without workarounds.

---

## Primary Sources

- `usage` docs root: <https://usage.jdx.dev>
- `usage-rs` Rust framework docs: <https://usage.jdx.dev/rust/>
- `usage-rs` migrating from `clap`: <https://github.com/jdx/usage/blob/main/docs/rust/migrating-from-clap.md>
- `usage-rs` on docs.rs: <https://docs.rs/usage-rs>
- `jdx/usage` repository & workspace `Cargo.toml`: <https://github.com/jdx/usage>
- `jdx/usage` releases (v7.0.0, v7.6.1, v7.7.0, v7.8.0): <https://github.com/jdx/usage/releases> (also mirrored via <https://newreleases.io> for `jdx/usage`)
- `jdx/usage` `complete-word` CLI source: <https://github.com/jdx/usage/blob/main/cli/src/cli/complete_word.rs>
- `jdx/mise` `Cargo.toml` (`usage_rs` dependency): <https://github.com/jdx/mise/blob/main/Cargo.toml>
- `clap_usage` crate on crates.io: <https://crates.io/crates/clap_usage>
