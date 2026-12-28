# Evaluation: CLI Completions, Man Pages, and Markdown Reference Generation

**Issue:** `MRDGH2821/toml-fmt` #22
**Date:** 2026-12-28
**Scope:** Compare `jdx/usage` (`clap_usage` + `usage` CLI), the official `clap` generator crates (`clap_complete`, `clap_complete_nushell`, `clap_mangen`, `clap-markdown`), and `tj-smith47/anodizer` packaging features for generating:

1. Shell completions (`bash`, `zsh`, `fish`, `nushell`, `powershell`)
2. Unix man pages (`toml-fmt.1`, bundled in release archives)
3. Markdown CLI reference docs for the Astro Starlight site (`docs/content/docs/reference/cli.md`)

> **Verification note:** Research was performed inside a sandbox without direct HTTP fetch access to external
> URLs. External facts are grounded in primary-source documentation, crates.io metadata, and GitHub
> repositories via web search. Two details could not be read verbatim and are explicitly flagged below as
> local pre-implementation checks: (a) `clap_usage`'s full transitive dependency tree / binary size delta, and
> (b) the exact `anodizer` v2 `schema.json` YAML key names for bundling extra archive files.

---

## Recommendation (TL;DR)

Use **`clap_complete` (`4.6.12`) + `clap_complete_nushell` (`4.6.3`) + `clap_mangen` (`0.3.4`)** to generate standalone static shell completions and `toml-fmt.1`, and **keep `docs/content/docs/reference/cli.md` hand-curated** (protected by a unit test that checks every `clap::Arg` flag and `ValueEnum` variant is documented).

Do **not** adopt `jdx/usage` (`clap_usage` + `usage` CLI) as the primary generator for `toml-fmt`:

- **`usage generate completion` produces only dynamic scripts that require the `usage` binary at `<Tab>` time.** End users who install `toml-fmt` via tarball, Homebrew, or Cargo without `usage` installed will get broken completions.
- **`clap_usage` cannot read `default_missing_value` from `clap::Command`** (because `clap` exposes a setter without a getter). All **12** boolean flags in `src/main.rs` rely on `default_missing_value = "true"`, so pure `clap_usage::generate` drops critical behavior unless manually patched via a `.usage.kdl` overlay.
- **Neither `usage generate markdown` nor `clap-markdown` can replace `docs/content/docs/reference/cli.md`** without losing curated narrative sections (boolean `=` syntax examples, `Config key` mapping including `quote.keys`/`quote.style`, config-only keys, directory discovery rules, stream/color/signal contracts, and exit codes).

An optional `.usage.kdl` / `clap_usage` integration can always be added _later_ if users explicitly ask for `mise` dynamic completion integration, without blocking or replacing standalone static completions.

---

## Comparison Matrix

| Criterion                                                   | `clap_complete` + `clap_complete_nushell` + `clap_mangen`                                                               | `jdx/usage` (`clap_usage` + `usage` CLI)                                             | `clap-markdown` (`0.1.5`)                         | `anodizer` (packaging layer)                                                   |
| ----------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ | ------------------------------------------------- | ------------------------------------------------------------------------------ |
| **Role**                                                    | Static completion & ROFF man page generators                                                                            | Spec format (`.usage.kdl`) + dynamic completion, man page, & Markdown generators     | Markdown help generator only                      | Release build/archive/package orchestrator (not a `clap` introspector)         |
| **Current versions**                                        | `clap_complete 4.6.12`, `clap_complete_nushell 4.6.3`, `clap_mangen 0.3.4` (compatible with `toml-fmt`'s `clap 4.6.10`) | `clap_usage 5.0.0` (workspace in `jdx/usage`; trimmed `kdl-rs 6.7.1` internally)     | `0.1.5` (targets `clap 4.*`; released 2026-10-14) | `anodizer-action v1.23.5` (`.anodizer.yaml` `version: 2`)                      |
| **Shells covered**                                          | `bash`, `zsh`, `fish`, `powershell`, `elvish` (+ `nushell` via `clap_complete_nushell`)                                 | `bash`, `zsh`, `fish`, `powershell`, `nushell` (`nu`)                                | N/A                                               | Packages/installs generated scripts (e.g., Homebrew cask `completions`)        |
| **Runtime dep for end users**                               | **None** (100% standalone static scripts)                                                                               | **Requires `usage` CLI at `<Tab>` time** (`usage complete-word`)                     | N/A                                               | N/A                                                                            |
| **Man page (`toml-fmt.1`)**                                 | Yes (`clap_mangen::Man::new(cmd).render(...)`, via `roff`)                                                              | Yes (`usage generate manpage`)                                                       | No                                                | Packages pre-generated files (and `homebrew_casks.manpages`)                   |
| **Markdown CLI docs**                                       | No                                                                                                                      | Yes (`usage generate markdown`, Tera templates, `--multi`, `--link-extension`)       | Yes (`print_help_markdown::<Cli>()`)              | N/A                                                                            |
| **Introspects `default_missing_value`**                     | Direct `clap::Command` / `Arg` access                                                                                   | **No** — documented blind spot (requires manual `.usage.kdl` overlay)                | Direct `clap::Command` access                     | N/A                                                                            |
| **Introspects `require_equals` & `num_args = 0..=1`**       | Direct access (smoke-test shell-specific `=` completion quirks)                                                         | Explicit in KDL; `usage` does not guess `num_args(0..=1)` automatically              | Direct access                                     | N/A                                                                            |
| **Binary size impact**                                      | **Zero** if run from `[dev-dependencies]` / `[build-dependencies]` / generator binary                                   | **Zero** if offline-only; adds dep graph if embedded via runtime `--usage` flag      | **Zero** if offline-only                          | N/A                                                                            |
| **New dev/CI tool required**                                | None (pure Rust/Cargo)                                                                                                  | Yes — `usage` CLI (not currently in `.config/mise/config.toml`)                      | None (pure Rust/Cargo)                            | Already in CI (`anodizer-action`)                                              |
| **Fits `release --split` + `release --merge` + `packslip`** | Yes — host-generated platform-independent files bundled before archiving & signing                                      | Requires installing `usage` in CI + still produces dynamic runtime-dependent scripts | N/A (docs site only)                              | Must have generated files ready _before_ archive creation & `packslip` signing |

---

## Local Codebase Findings (`MRDGH2821/toml-fmt`)

### 1. Dependencies & Tooling

- [Cargo.toml](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/Cargo.toml#L1-L11):
  - `clap = { version = "4.6.10", features = ["derive"] }`
  - `toml_edit = "0.25.22"`
  - `libc = "0.2.191"` (Unix only)
  - Minimal dependency footprint; no `build.rs`, no `dev-dependencies`, no feature flags yet.
- [.config/mise/config.toml](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/.config/mise/config.toml#L33-L53):
  - `usage` is **not** currently configured in `[tools]`.
- [package.json](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/package.json#L1-L25) & [astro.config.mjs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/astro.config.mjs#L1-L64):
  - Docs site uses `@astrojs/starlight ^0.43.4` and `astro ^7.3.6` (`srcDir: "./docs"`, `base: "/toml-fmt"`).
  - CLI reference is wired into the sidebar as `{ label: "CLI", slug: "reference/cli" }`.

### 2. CLI Surface in `src/main.rs`

Inspected [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs#L25-L361):

- **Subcommands:** None currently (an upcoming `init` command would be the first subcommand; note that adding subcommands alongside positional `[PATH]...` affects namespace collisions with filenames).
- **Mode / config flags (4):**
  - `-i` / `--in-place` (`conflicts_with_all = ["check", "diff"]`)
  - `--check`
  - `--diff`
  - `--config <PATH>` (`Option<PathBuf>`)
- **`ValueEnum` flags (6):**
  - `--toml-version` (`v1.0.0`, `v1.1.0`)
  - `--indent-style` (`space`, `tab`)
  - `--end-of-line` (`auto`, `lf`, `crlf`)
  - `--sort-method` (`lexicographic`, `version_sort`)
  - `--quote-keys` (`preserve`, `remove`)
  - `--quote-style` (`preserve`, `double`, `single`)
- **Numeric `usize` flags (5):**
  - `--indent-width`, `--line-width`, `--table-blank-lines`, `--allowed-blank-lines`, `--table-depth`
- **Boolean optional-value flags (12):**
  All 12 use `value_name = "BOOL"`, `require_equals = true`, `num_args = 0..=1`, `default_missing_value = "true"`:
  1. `--insert-final-newline`
  2. `--array-trailing-comma`
  3. `--align-entries`
  4. `--align-comments`
  5. `--collapse-arrays-of-tables`
  6. `--collapse-empty-tables`
  7. `--skip-collapse-on-line-width`
  8. `--collapse-commented-only-tables`
  9. `--sort-keys`
  10. `--sort-tables`
  11. `--sort-arrays`
  12. `--sort-inline-tables`
- **Repeatable / comma-separated `Option<Vec<String>>` flags (2):**
  - `--expand-tables <PATH>`
  - `--collapse-tables <PATH>`
- **Positional argument (1):**
  - `files: Vec<PathBuf>` (`value_name = "PATH"`)
- **Help metadata:**
  - `name = "toml-fmt"`, `version`, `about`, and `after_help` with 9 example commands.
- **Total:** 29 flags + 1 positional argument (plus `-h`/`--help` and `-V`/`--version`).

### 3. Release Pipeline & Packaging

- [.anodizer.yaml](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/.anodizer.yaml#L1-L37):
  - `version: 2`, `partial: { by: target }`, `dist: ./dist`.
  - 6 targets: Linux/macOS/Windows × x86_64/aarch64.
  - Archive naming: `toml-fmt-{{ Version }}-{{ Os }}-{{ Arch }}` (`tar.gz`, overridden to `zip` on Windows).
- [.github/workflows/rust-cli-build.yml](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/.github/workflows/rust-cli-build.yml#L1-L64):
  - Matrix build running `anodizer release --split --targets ${{ matrix.target }}` and uploading `anodizer-dist-${{ matrix.target }}`.
- [.github/workflows/rust-cli-release.yml](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/.github/workflows/rust-cli-release.yml#L1-L106):
  - Downloads all `anodizer-dist-*` shards, runs `anodizer release --merge`, then signs `dist/toml-fmt-*.tar.gz dist/toml-fmt-*.zip` with `jdx/packslip@v1.12.1` (`bin: toml-fmt`).
- **Implication:** Any completions and man pages shipped inside the release archives must exist **before** `anodizer release --split` creates each shard's archive, so that `release --merge` preserves them and `packslip` signs the final archive contents. Generating them on the host (or committing generated files) avoids trying to execute cross-compiled target binaries inside matrix build shards.

### 4. `docs/content/docs/reference/cli.md` Assessment

Inspected [cli.md](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/docs/content/docs/reference/cli.md#L1-L121). It contains substantial curated documentation that **cannot** be inferred from `clap` metadata alone:

1. Starlight YAML frontmatter (`title`, `description`).
2. Synopsis explaining stdin default when `PATH` is omitted or `-`, `--` terminator, stdout vs `toml-fmt:` stderr prefix.
3. Modes table with `Conflicts with` column, atomic temp-file/rename detail, `-i` stdin exit code `2`, and `--check` + `--diff` combinability.
4. Boolean flag syntax section with 4 concrete examples demonstrating `require_equals = true` + `default_missing_value = "true"`.
5. Three categorized formatting tables with a **`Config key`** column (including nested keys `quote.keys`, `quote.style`) plus notes on non-CLI keys (`trim_trailing_whitespace` via `.editorconfig`, `[[sort.array_of_tables]]` via TOML config).
6. Directory discovery and multi-file behavior (`.git` skip, filename sorting, symlink following, `.toml`-only filter, partial failure exit code `3` precedence).
7. Streams, color, and signals (`NO_COLOR`, independent stdout/stderr TTY detection, `BrokenPipe` → `0`, Unix `SIGINT`/`SIGTERM` temp-file cleanup → `128 + signal`).
8. Exit codes table (`0`, `1`, `2`, `3`).

**Verdict:** Replacing `docs/content/docs/reference/cli.md` wholesale with `usage generate markdown` or `clap-markdown` would be a **documentation regression**. At most, generated output could complement it as a raw appendix or generated fragment, though a curated page with a drift-checking test is simpler and cleaner.

---

## Detailed Evaluation

### Option A: `jdx/usage` (`clap_usage` + `usage` CLI)

- **Crate & API:** `clap_usage` `5.0.0` exposes `clap_usage::generate(&mut cmd, "toml-fmt", &mut writer)`. In `jdx/usage`, KDL v2 parsing/formatting uses a trimmed internal copy of `kdl-rs 6.7.1` under `src/kdl/`.
- **Runtime vs build/test dependency:**
  - If embedded behind a runtime `--usage` flag (the documented crates.io pattern), `clap_usage` goes in `[dependencies]` (or an optional feature) and increases binary size.
  - If run offline to write a `.usage.kdl` artifact, it can live in `[dev-dependencies]` / an `xtask` / `build.rs`.
  - _(Unverified in sandbox: exact transitive dep list of `clap_usage 5.0.0` and binary size delta — check locally with `cargo add --dry-run` if ever considered.)_
- **`clap` attribute fidelity:**
  - Per `jdx/usage`'s own [`docs/rust/migrating-from-clap.md`](https://github.com/jdx/usage/blob/main/docs/rust/migrating-from-clap.md), `clap_usage` **cannot see `clap` fields that have setters without getters**: specifically the `requires` family, `default_value_if`, and **`default_missing_value`**. Users must audit and re-declare those by hand.
  - `toml-fmt` uses `default_missing_value = "true"` on **12** flags, so a pure `clap_usage::generate` pipeline loses semantics and requires maintaining a manual `.usage.kdl` overlay.
  - `usage` also does not automatically guess `clap`'s per-occurrence `num_args(0..=1)` semantics; optional-value flags require explicit `default_missing` + `require_equals` declarations.
- **Dynamic-only completions:**
  - `usage generate completion <shell>` supports `bash`, `zsh`, `fish`, `powershell`, and `nushell` (`nu`), **but produces only dynamic wrapper scripts that call `usage complete-word` at `<Tab>` time**.
  - Official docs explicitly state: _"The generated shell scripts need usage at completion time."_
  - There is **no** static/standalone completion output mode without `usage`.
- **Man page & Markdown generation:**
  - `usage generate manpage` (alias `man`) renders Unix man pages from `.usage.kdl` (`--file`, `--out-file`, `--view`).
  - `usage generate markdown` (alias `md`) supports `--multi`, `--out-dir`, `--out-file`, `--url-prefix`,
    `--link-extension` (including empty string for extensionless URLs), `--indented-blocks-to-code-fences`,
    and Tera `--template NAME=PATH` overrides (`spec`, `index`, `command`, `argument`, `flag`, `config`).
    Starlight frontmatter _can_ be added via custom Tera templates, and KDL supports `about_md` / `help_md` /
    `before_help_md` / `after_help_md`.

**Pros**

- Single KDL spec can drive completions, man pages, Markdown, and typed SDKs.
- Great fit for massive multi-subcommand CLIs in the `jdx`/`mise` ecosystem that benefit from dynamic completion hooks.
- Customizable Tera templates for Markdown output.

**Cons**

- Hard runtime dependency on `usage` CLI for end-user tab completion (no static standalone mode).
- `clap_usage` drops `default_missing_value` (breaks fidelity on 12 of `toml-fmt`'s 29 flags without a manual `.usage.kdl` overlay).
- Adds a new external dev/CI tool (`usage`) not currently in `.config/mise/config.toml`.
- Overkill for a single-command formatter CLI with 29 flags.

---

### Option B: `clap_complete` + `clap_complete_nushell` + `clap_mangen` (+ optional `clap-markdown`)

- **Versions (compatible with `toml-fmt`'s `clap 4.6.10`):**
  - `clap_complete`: `4.6.12`
  - `clap_complete_nushell`: `4.6.3`
  - `clap_mangen`: `0.3.4` (depends on `clap` / `clap_builder` + `roff`)
  - `clap-markdown`: `0.1.5` (targets `clap 4.*`; released 2026-10-14; not needed if keeping curated `cli.md`)
- **Output mode:**
  - Static standalone scripts for `bash`, `zsh`, `fish`, `powershell`, `elvish`, and `nushell` — **zero external runtime dependencies**.
  - Optional dynamic alternative exists inside `clap_complete::env::CompleteEnv` (`unstable-dynamic` feature, `COMPLETE=$SHELL toml-fmt`), still without `usage` — unnecessary and unstable for a 29-flag CLI.
  - Standard ROFF man page via `clap_mangen::Man::new(cmd).render(&mut buffer)`.
- **Build/test-time vs runtime CLI flag/subcommand:**
  - **Recommended:** Extract `Cli` + the 6 `Cli*` `ValueEnum` enums into a pure `clap`-only `src/cli.rs` (no `toml_edit` dependency), then run generation from a `[dev-dependencies]` test/example/xtask (or `[build-dependencies]` `build.rs`). This adds **zero binary size** and **zero runtime dependencies**.
  - Running from a dev test/xtask instead of `build.rs` avoids slowing every incremental `cargo check`/`cargo build` and avoids cross-compilation friction.
  - If a runtime CLI UX is also desired (e.g., for users who prefer `eval "$(...)"` in shell profiles): prefer a **flag** (`--generate-completions <SHELL>`, matching `owenlamont/ryl`) over a subcommand (`completions`), to avoid colliding with a filename named `completions` while `toml-fmt` has no subcommands yet.
- **`clap` attribute fidelity:**
  - Reads the live `clap::Command` / `Arg` objects directly — no intermediate KDL loss (`default_missing_value`, `require_equals`, `num_args`, `ValueEnum`, `conflicts_with_all`, `after_help`, repeatable `Vec<String>` are all visible).
  - **Smoke-test requirement:** Because `toml-fmt` uses `require_equals = true` + `num_args = 0..=1` + `default_missing_value = "true"` with `value_name = "BOOL"` on 12 flags, verify the generated scripts handle `--sort-keys`, `--sort-keys=true`, and `--sort-keys=false` cleanly across all 5 target shells (especially `nushell` and `powershell`).

**Pros**

- Standalone static completions work for every user on every install method.
- Standard `toml-fmt.1` ROFF man page with zero external tools.
- First-party `clap-rs` ecosystem matching `clap 4.6.10`.
- Zero binary size impact and zero new tools in `.config/mise/config.toml` when run offline.
- Lossless introspection of `clap::Command` attributes (including `default_missing_value`).

**Cons**

- Static completion scripts can have subtle shell-specific quirks for `require_equals` + optional values; requires smoke/snapshot tests.
- Slightly more boilerplate if you want both static archive files _and_ a runtime `--generate-completions` flag (though both share the same helper).
- No built-in Markdown docs generator (acceptable here since `cli.md` is curated).

---

### Option C: `tj-smith47/anodizer` Packaging Integration

- `anodizer` (`anodizer_core::config::ArchiveConfig`, `anodizer-stage-archive`) supports bundling supplementary files into release archives/packages via `extra_files` (globs/paths), and supports `completions` and `manpages` fields inside `homebrew_casks` packaging blocks.
- It is a **release packaging tool**, not a `clap` introspector: it does not replace `clap_complete` or `clap_mangen`.
- _(Unverified in sandbox: exact `.anodizer.yaml` v2 `schema.json` field names under `defaults.archives` — run `anodizer check` and inspect `https://tj-smith47.github.io/anodizer/schema.json` locally before modifying `.anodizer.yaml`.)_
- **Pipeline constraint:** With `partial: { by: target }` + `release --split` + `release --merge` + `packslip`:
  - Place generated `completions/*` and `man/toml-fmt.1` where `anodizer`'s archive stage can include them **before** `anodizer release --split` runs (either committed in-repo or produced in a pre-step in `rust-cli-build.yml`).
  - That guarantees every `.tar.gz` / `.zip` contains the files and is signed intact by `packslip`.

---

## Ecosystem Precedent

| Project              | Shell completions                                                                                     | Man pages                                                            | CLI Markdown docs                                                 |
| -------------------- | ----------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- | ----------------------------------------------------------------- |
| **`astral-sh/uv`**   | `uv generate-shell-completion <SHELL>` via `clap_complete`                                            | Handled downstream (e.g., Debian packaging)                          | Auto-generated via internal `crates/uv-dev` tool                  |
| **`rvben/rumdl`**    | `rumdl completions [SHELL]` (`bash`, `zsh`, `fish`, `powershell`, `elvish`; auto-detects `$SHELL`)    | Not generated via `usage`                                            | N/A (not `usage`-based)                                           |
| **`owenlamont/ryl`** | `ryl --generate-completions <SHELL>` (`bash`, `zsh`, `fish`, `powershell`, `elvish`) — **flag-based** | Not generated via `usage`                                            | N/A (not `usage`-based)                                           |
| **`jdx/mise`**       | `mise completion <shell>` via `usage` (**requires `usage` CLI globally**)                             | `man/man1/mise.1` via `mise run render:mangen` from `mise.usage.kdl` | `docs/cli/*.md` via `mise run render:usage` from `mise.usage.kdl` |

`toml-fmt` resembles `ryl` and `rumdl` far more than `mise`: it is a single-purpose, fast Rust formatter CLI where end users expect zero extra runtime prerequisites.

---

## Suggested Implementation Plan (for Issue #22)

1. Extract `Cli` and the 6 `Cli*` `ValueEnum` types from `src/main.rs` into a pure `clap`-only `src/cli.rs` (no `toml_edit` dependency).
2. Add `clap_complete = "4.6.12"`, `clap_complete_nushell = "4.6.3"`, and `clap_mangen = "0.3.4"` under `[dev-dependencies]` (or `[dependencies]` only if also adding a runtime `--generate-completions <SHELL>` flag).
3. Generate static assets (`toml-fmt.bash`, `_toml-fmt`, `toml-fmt.fish`, `toml-fmt.nu`, `_toml-fmt.ps1`, `toml-fmt.1`) from a host-side generator (or `xtask` / `#[ignore]`d or snapshot-checked test), and verify CI freshness.
4. Smoke-test generated completions for `require_equals = true` boolean flags (`--sort-keys`, `--sort-keys=true`, `--sort-keys=false`).
5. Inspect `https://tj-smith47.github.io/anodizer/schema.json` locally, configure `.anodizer.yaml` (and `rust-cli-build.yml` if generated in CI) to include `completions/` and `man/toml-fmt.1` inside release archives _before_ `release --split` / `release --merge` / `packslip`, and validate with `anodizer check`.
6. Keep `docs/content/docs/reference/cli.md` hand-curated and add a unit test verifying every `Cli::command()` flag/option and `ValueEnum` value appears in `cli.md`.

---

## Primary Sources

- `clap_usage` crate & workspace:
  - <https://crates.io/crates/clap_usage>
  - <https://github.com/jdx/usage>
  - <https://raw.githubusercontent.com/jdx/usage/main/clap_usage/Cargo.toml>
  - <https://raw.githubusercontent.com/jdx/usage/main/clap_usage/src/lib.rs>
  - <https://github.com/jdx/usage/blob/main/docs/rust/migrating-from-clap.md>
- `jdx/usage` CLI docs:
  - <https://usage.jdx.dev>
- `jdx/mise` usage integration:
  - <https://github.com/jdx/mise>
  - <https://github.com/jdx/mise/blob/main/src/mise.usage.kdl>
- `clap` ecosystem crates:
  - <https://crates.io/crates/clap_complete> (`4.6.12`)
  - <https://crates.io/crates/clap_complete_nushell> (`4.6.3`)
  - <https://crates.io/crates/clap_mangen> (`0.3.4`)
  - <https://crates.io/crates/clap-markdown> (`0.1.5`)
  - <https://github.com/clap-rs/clap>
- `tj-smith47/anodizer`:
  - <https://github.com/tj-smith47/anodizer>
  - <https://tj-smith47.github.io/anodizer/docs/reference/configuration/>
  - <https://tj-smith47.github.io/anodizer/schema.json>
  - <https://docs.rs/anodizer_core>
- Ecosystem CLIs:
  - <https://github.com/astral-sh/uv>
  - <https://github.com/rvben/rumdl>
  - <https://github.com/owenlamont/ryl>
- Local repo files:
  - [Cargo.toml](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/Cargo.toml)
  - [src/main.rs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs)
  - [.anodizer.yaml](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/.anodizer.yaml)
  - [.github/workflows/rust-cli-build.yml](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/.github/workflows/rust-cli-build.yml)
  - [.github/workflows/rust-cli-release.yml](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/.github/workflows/rust-cli-release.yml)
  - [docs/content/docs/reference/cli.md](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/docs/content/docs/reference/cli.md)
  - [.config/mise/config.toml](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/.config/mise/config.toml)
  - [package.json](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/package.json)
  - [astro.config.mjs](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/astro.config.mjs)
