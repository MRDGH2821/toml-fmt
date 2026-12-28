# Config Parsing & JSON Schema Generation: Hand-Written `toml_edit` vs. `serde` + `schemars`

**Context:** Research Question Q1 for `MRDGH2821/toml-fmt` issue #21 (Rust edition 2024, currently `toml_edit = "0.25.22"`, `clap = "4.6.10"`, zero `serde`, zero `[dev-dependencies]`).
**Date:** 2026-12-28
**Scope:** Compare (1) keeping the hand-written `parse_config_str` (`toml_edit::DocumentMut`) with `schemars`
in `[dev-dependencies]` on a test-only DTO + parity test, vs. (2) refactoring config parsing to `serde`
(`#[derive(Deserialize, JsonSchema)]`) using either `toml_edit/serde` (`toml_edit::de::from_str`) or the
`toml` crate. Also compare how **ryl**, **uv**, and **rumdl** (plus **ruff** and **tombi**) implement this.

---

## Recommendation

**Adopt Option 2a: refactor config parsing to `serde` using `toml_edit`'s `serde` feature (`toml_edit::de::from_str`) on private `Raw*` deserialization structs, with `schemars` v1.x in `[dev-dependencies]` (or behind an optional `schemars` feature if a CLI schema subcommand is later wanted).**

Why this wins for `toml-fmt`:

- **Single source of truth:** `schemars` v1 reads `#[serde(...)]` attributes (`deny_unknown_fields`, `rename`, `rename_all`, `default`, `skip`) directly. Deserialization and JSON Schema stay structurally coupled instead of relying on a mirrored test DTO plus parity tests.
- **Zero new TOML parser dependency & ADR 0001 compliant:** `toml_edit::de::from_str` is built into the existing `toml_edit = "0.25.22+spec-1.1.0"` crate (`docs/adr/0001-use-toml-edit.md`) and uses the exact same `toml_parser 1.1.7+spec-1.1.0` engine as `DocumentMut`.
- **Removes ~300+ lines of manual boilerplate:** `src/config.rs` currently devotes lines 520–1029 (~510 lines) to manual TOML table iteration, type checking, unknown-key rejection, and error string construction.
- **Keeps runtime binary lean:** Putting `schemars` (and `serde_json`, if needed for pretty-printing) in `[dev-dependencies]` avoids shipping schema-generation code in the `toml-fmt` binary while still supporting a committed `toml-fmt.schema.json` and a freshness test in CI.
- **Preserves every current API and validation invariant:** Deserializing into private `RawConfig` /
  `RawQuoteConfig` / `RawSortConfig` / `RawArrayOfTablesRule` structs keeps `Config.cli_overrides` and
  `.editorconfig`-only `trim_trailing_whitespace` unexposed, injects `base_dir` from the config file path, and
  runs custom validations (`parse_json_path`, `parse_key_path`, positive widths, non-empty `files` globs,
  non-empty `by`) in one short post-parse conversion step.

> **When Option 1 would still make sense:** Only if keeping `serde` completely out of runtime `[dependencies]` is a hard constraint _and_ the team is comfortable maintaining two parallel config schemas (`parse_config_str` + test DTO) plus an exhaustive drift test suite.

---

## 1. Local Repository Baseline (`toml-fmt`)

Verified directly against local workspace files:

| File                                                                                                                   | Verified Fact                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| ---------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [`Cargo.toml`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/Cargo.toml)                                         | `edition = "2024"`, `version = "0.1.2"`. Runtime deps: `clap = { version = "4.6.10", features = ["derive"] }`, `toml_edit = "0.25.22"`, Unix `libc = "0.2.191"`. No `serde`, no `[dev-dependencies]`.                                                                                                                                                                                                                                                                    |
| [`Cargo.lock`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/Cargo.lock)                                         | `toml_edit 0.25.22+spec-1.1.0` depends on `indexmap 2.15.0`, `toml_datetime 1.1.3+spec-1.1.0`, `toml_parser 1.1.7+spec-1.1.0`, `toml_writer 1.2.0+spec-1.1.0`, `winnow 1.0.5`. `serde_core 1.0.230` and `serde_derive 1.0.230` are **already locked** (optional dep entry via `toml_datetime`). `proc-macro2 1.0.107`, `quote 1.0.47`, and `syn 3.0.10` are already in `Cargo.lock` (used by `clap_derive 4.6.9`). `serde_spanned` is **not** currently in `Cargo.lock`. |
| [`docs/adr/0001-use-toml-edit.md`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/docs/adr/0001-use-toml-edit.md) | Accepted ADR selecting `toml_edit` (`0.25.x+spec-1.1.0`) for TOML v1.1.0 parsing and structural edits. Using `toml_edit::de::from_str` stays fully aligned with this ADR; switching config parsing to the `toml` crate would add a second TOML crate while still needing `toml_edit` for formatting.                                                                                                                                                                     |
| [`src/config.rs`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/config.rs)                                   | 1,029 lines total. Manual parsing + helpers span lines 520–1029: `parse_config_str`, `parse_quote_section`, `parse_sort_section`, `parse_array_of_tables_rules`, `parse_single_aot_rule`, `expect_str`, `expect_bool`, `expect_usize`, `expect_positive_usize`, `expect_key_path_array`, `parse_key_path`, `config_base_dir`, `abs_path`, `config_error`.                                                                                                                |
| [`src/main.rs`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs#L19)                                   | Defines `EXIT_IO_OR_PARSE = 3`; config errors are printed as `toml-fmt: <msg>` to stderr with empty stdout.                                                                                                                                                                                                                                                                                                                                                              |

### Config Surface & Existing Test Contracts

From `src/config.rs`, `tests/cli_config.rs`, `tests/array_table_sort.rs`, and `tests/table_reshape.rs`:

- **25 top-level entries** (23 scalar/array keys + `[quote]` with 2 keys + `[sort]` containing `array_of_tables` with 5 fields):
  - `toml_version` (`"v1.0.0"` | `"v1.1.0"`)
  - `indent_style` (`"space"` | `"tab"`)
  - `indent_width` (`> 0`), `line_width` (`> 0`)
  - `end_of_line` (`"auto"` | `"lf"` | `"crlf"`)
  - `insert_final_newline`, `array_trailing_comma`, `align_entries`, `align_comments` (`bool`)
  - `table_blank_lines`, `allowed_blank_lines`, `table_depth` (`usize >= 0`)
  - `expand_tables`, `collapse_tables` (`Vec<String>`, each validated via `parse_key_path`)
  - `collapse_arrays_of_tables`, `collapse_empty_tables`, `skip_collapse_on_line_width`, `collapse_commented_only_tables` (`bool`)
  - `sort_keys`, `sort_tables`, `sort_arrays`, `sort_inline_tables` (`bool`)
  - `sort_method` (`"lexicographic"` | `"version_sort"`)
  - `[quote]`: `keys` (`"preserve"` | `"remove"`), `style` (`"preserve"` | `"double"` | `"single"`)
  - `[sort]`: `array_of_tables` (accepts both `[[sort.array_of_tables]]` headers **and** `array_of_tables = [{ ... }]` inline table arrays per [`tests/array_table_sort.rs`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/array_table_sort.rs#L66-L78)):
    - `files`: `Vec<String>` (rejects non-array, non-string element, and empty string `""`)
    - `path`: required `String`, validated via `crate::array_table_sort::parse_json_path` ([`src/array_table_sort.rs`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/array_table_sort.rs#L40))
    - `by`: optional `String` (rejects `""`; `"first_key"` → `ArraySortBy::FirstKey`, any other non-empty string → `ArraySortBy::Key(s)`)
    - `order`: `"ascending"` | `"descending"`
    - `method`: optional `"lexicographic"` | `"version_sort"`
- **Excluded internal / non-file fields on `Config` / `PartialConfig`:**
  - `trim_trailing_whitespace`: `.editorconfig`-only; **must not** be accepted in TOML config files.
  - `cli_overrides`: runtime override tracker on `Config`; **must not** be deserialized or emitted in JSON Schema.
- **Injected metadata:**
  - `ArrayOfTablesRule.base_dir`: populated from the config file path via `config_base_dir` (strips `.config/` when the file is `.config/toml-fmt.toml`).
- **Error-output contract ([`tests/cli_config.rs`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/cli_config.rs#L24-L78), [`tests/array_table_sort.rs`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/array_table_sort.rs#L80-L152), [`tests/table_reshape.rs`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/table_reshape.rs#L48-L79)):**
  - Exit code `3`, empty stdout, stderr starts with `toml-fmt:` and **contains the offending key name** (e.g., `no_such_option`, `toml_version`, `indent_width`, `sort.unknown`, `extra`, `files`, `path`, `by`, `order`, `method`, `table_depth`, `expand_tables`).
- **Internal vs. test callers of `parse_config_str`:** Only `load_config_file` in `src/config.rs`, plus tests in `tests/array_table_sort.rs` and `tests/table_reshape.rs`.

---

## 2. Primary-Source Findings on Crates

### 2.1 `toml_edit` `0.25.22+spec-1.1.0`

- **Feature flags:** Default features are `default = ["parse", "display"]`. The `serde` feature is **opt-in**:

  ```toml
  serde = ["dep:serde_core", "toml_datetime/serde", "dep:serde_spanned"]
  ```

  Sources: [`docs.rs/crate/toml_edit/0.25.22+spec-1.1.0`](https://docs.rs/toml_edit/0.25.22+spec-1.1.0), [features metadata on docs.rs](https://docs.rs/crate/toml_edit/0.25.22+spec-1.1.0/features).

- **API:** `toml_edit::de::from_str<T: DeserializeOwned>(s: &str) -> Result<T, toml_edit::de::Error>` exists in `0.25.x` when both `parse` and `serde` features are enabled. `ValueDeserializer` is also exposed for single values.
  Source: [`docs.rs/toml_edit/0.25.22+spec-1.1.0/toml_edit/de`](https://docs.rs/toml_edit/0.25.22+spec-1.1.0/toml_edit/de/).

- **TOML v1.1.0 support:** Uses the same `toml_parser 1.1.7+spec-1.1.0` + `winnow 1.0.5` backend as `DocumentMut`. No syntax divergence between config parsing and document formatting.

- **`serde_core` history:** `toml_edit` adopted `serde_core` (starting in `0.23.5`) specifically to decouple runtime trait definitions from `serde_derive` for better build parallelism.
  Source: [`toml-rs/toml` CHANGELOG/commits](https://github.com/toml-rs/toml).

- **Serde behavior & quirks:**
  - `#[serde(deny_unknown_fields)]`: maps TOML tables through Serde `MapAccess`; unknown keys immediately fail deserialization.
  - `#[serde(default)]` & `#[serde(rename_all = ...)]`: supported normally via `serde_derive`.
  - `ArrayOfTables` (`[[...]]`) vs. inline table arrays (`[{ ... }]`): both deserialize cleanly into `Vec<T>` under Serde.
  - Spans & error reporting: `toml_edit::de::Error` implements `serde::de::Error` and carries span information where available (`TomlError` exposes `.message()` and `.span() -> Option<Range<usize>>`). However, complex Serde attributes like `#[serde(flatten)]` and `#[serde(untagged)]` degrade error clarity and span precision because Serde buffers/backtracks through proxy deserializers.
  - Negative integers into `usize`: rejected by Serde's `visit_i64` / `try_from` check; verify the formatted error string includes the field name (`table_blank_lines`, `table_depth`) to satisfy existing tests.

### 2.2 `toml` crate (`toml-rs/toml`, `1.1.x` / `1.2.x+spec-1.1.0`)

- **Architecture:** Starting in `toml 0.9`, the `toml` crate was rewritten away from `toml_edit` onto `toml_parser` + `winnow` for performance and `no_std` support.
- **Features:** Default features are `["display", "parse", "serde", "std"]`. Also provides `preserve_order` (`IndexMap`), `fast_hash`, `debug`, and `unbounded`.
- **Error API:** `toml::de::Error` exposes `.message() -> &str` and `.span() -> Option<Range<usize>>`; `toml::Spanned<T>` captures per-field byte ranges.
  Sources: [`docs.rs/toml`](https://docs.rs/toml/), [`lib.rs/crates/toml`](https://lib.rs/crates/toml).
- **When to prefer `toml` vs. `toml_edit/serde`:** `toml-rs` recommends `toml` for pure config-file
  deserialization and `toml_edit` when you also need format-preserving edits. Since `toml-fmt` already
  requires `toml_edit` for formatting and only parses small config files per invocation, **`toml_edit/serde`
  avoids adding another direct dependency** while sharing the same `toml_parser`. Switching to
  `toml::from_str` later would be a one-line change if config parsing ever becomes measurable or if
  `toml::de::Error` formatting proves meaningfully nicer.

### 2.3 `Cargo.lock`, Compile-Time, and Binary-Size Impact

- **Important nuance about `Cargo.lock`:** Cargo records **optional** dependencies in `Cargo.lock` even when their enabling feature is off. So `serde_core 1.0.230` and `serde_derive 1.0.230` appearing in `Cargo.lock` (via `toml_datetime 1.1.3+spec-1.1.0`, whose default feature is `std`, not `serde`) does **not** mean `serde_core` is compiled today.
- **What actually gets added under Option 2a:**
  - `toml_edit = { version = "0.25.22", features = ["serde"] }` activates `serde_core`, `toml_datetime/serde`, and adds `serde_spanned`.
  - `serde = { version = "1", features = ["derive"] }` adds `serde` and activates `serde_derive` (reusing the `proc-macro2`, `quote`, and `syn` crates already compiled for `clap_derive`).
  - `schemars = "1"` (and `serde_json` if emitting JSON in tests) in `[dev-dependencies]` adds **zero** runtime binary size or release-build compile time.
- **Measurement limitation:** `cargo` is not installed in `PATH` in this sandboxed environment, so exact `cargo tree`, clean-build wall-clock deltas, and stripped binary size deltas could not be measured here. Measure both on the dev machine before merging if binary size or cold-build time is a concern.

### 2.4 `schemars` (`1.x`, latest `1.2.3` vs. `0.8`)

- **Draft upgrade:** `schemars 1.0+` defaults to **JSON Schema Draft 2020-12** (`$defs` instead of `definitions`). Legacy Draft 7 remains available via `SchemaSettings::draft07()`.
- **API changes from `0.8`:** `Schema` is now a thin wrapper around `serde_json::Value` (replacing the `Schema::Object` / `Schema::Bool` enum); `Visitor` was replaced by `Transform`; adds `#[schemars(extend("key" = value))]` and `#[schemars(bound = "...")]`.
  Sources: [`docs.rs/schemars/latest/schemars`](https://docs.rs/schemars/latest/schemars/), [`GREsau/schemars` repository/changelog](https://github.com/GREsau/schemars).
- **Interaction with `serde` attributes:**
  - By default, `#[derive(JsonSchema)]` reads `#[serde(...)]` attributes (`rename`, `rename_all`, `default`, `deny_unknown_fields`, `skip`, `untagged`, `flatten`) so the generated schema matches Serde behavior.
  - Standalone `#[schemars(...)]` attributes work **without** `serde` (e.g., `#[schemars(rename_all = "...")]`, `#[schemars(deny_unknown_fields)]`), and `#[schemars(!...)]` unsets specific Serde attributes.
  - **Key takeaway:** Option 1 _can_ technically use `schemars` without adding `serde` to `[dependencies]`, **but** it loses compile-time/attribute coupling between the parser and the schema generator.

---

## 3. Side-by-Side Comparison & Failure Modes

| Criterion                                                                                  | Option 1: Hand-written `parse_config_str` + dev-dep `schemars` DTO           | Option 2a: `serde` + `toml_edit::de::from_str` + dev-dep `schemars`                                                | Option 2b: `serde` + `toml::from_str` + dev-dep `schemars` |
| ------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------- |
| **Single source of truth**                                                                 | No — parser (`src/config.rs`) and schema DTO can drift; requires parity test | Yes — `#[derive(Deserialize, JsonSchema)]` reads shared `#[serde(...)]` attrs                                      | Yes — same                                                 |
| **Runtime deps added**                                                                     | None                                                                         | `serde` (derive) + `toml_edit/serde` (`serde_core`, `serde_spanned`)                                               | `serde` (derive) + `toml` (`serde_core`, `serde_spanned`)  |
| **ADR 0001 alignment**                                                                     | Full (`toml_edit` only)                                                      | Full (`toml_edit` only)                                                                                            | Adds second TOML crate                                     |
| **TOML v1.1.0 parity**                                                                     | Same `DocumentMut` parser                                                    | Same `toml_parser` via `toml_edit`                                                                                 | Same `toml_parser` via `toml`                              |
| **Unknown keys**                                                                           | Manual `_ => return Err(...)` match arms at every nesting level              | `#[serde(deny_unknown_fields)]` on every struct                                                                    | Same                                                       |
| **Inline table arrays (`[{...}]`) vs `[[...]]`**                                           | Manual dual-branch `match item` in `parse_array_of_tables_rules`             | Automatic via `Vec<RawArrayOfTablesRule>`                                                                          | Same                                                       |
| **Exact error message wording**                                                            | Full control (zero test updates)                                             | Serde/`toml_edit::de` messages (must verify key names appear for exit-3 tests)                                     | `toml::de::Error` messages + `.span()`                     |
| **Custom validation (`parse_json_path`, `parse_key_path`, non-empty `files`/`by`, `> 0`)** | Inline in parser                                                             | Small post-parse conversion (`RawConfig -> PartialConfig`); `NonZeroUsize` gives schema `minimum: 1` automatically | Same                                                       |
| **`base_dir` injection**                                                                   | Inline in `parse_array_of_tables_rules`                                      | Applied during `RawConfig -> PartialConfig` conversion                                                             | Same                                                       |
| **Excluding `cli_overrides` & `trim_trailing_whitespace`**                                 | Implicit (not matched in `parse_config_str`)                                 | Structural (absent from `RawConfig`)                                                                               | Same                                                       |
| **Code volume in `src/config.rs`**                                                         | ~510 lines of parser boilerplate                                             | ~120–180 lines of structs + post-validation (estimate)                                                             | Same                                                       |

### Specific Risks to Guard Against in Option 2a

1. **Do not derive `Deserialize` directly on `Config` or `PartialConfig`.** That risks accidentally exposing `cli_overrides` or `trim_trailing_whitespace`. Use private `RawConfig`, `RawQuoteConfig`, `RawSortConfig`, and `RawArrayOfTablesRule` structs with `#[serde(deny_unknown_fields)]` and convert into `PartialConfig`.
2. **Avoid `#[serde(untagged)]` on `ArraySortBy`.** Deserialize `by: Option<String>` in
   `RawArrayOfTablesRule`, reject `""`, and map `"first_key"` → `ArraySortBy::FirstKey` vs.
   `ArraySortBy::Key(s)`. For JSON Schema, use `#[schemars(with = "...")]` or a manual `JsonSchema` impl
   emitting `oneOf: [{ const: "first_key" }, { type: "string", minLength: 1 }]` so editors get autocomplete
   without polluting deserialization error messages.
3. **Check `NonZeroUsize` vs. custom `> 0` check.** `NonZeroUsize` for `indent_width` / `line_width` gives `minimum: 1` in `schemars` for free, though a post-parse check can produce the exact existing wording (`expected a positive integer, got 0`).
4. **Verify error messages against all exit-3 tests.** Run `tests/cli_config.rs`, `tests/array_table_sort.rs`,
   and `tests/table_reshape.rs` — specifically confirm every error message for unknown keys (`no_such_option`,
   `sort.unknown`, `extra`), negative integers (`table_blank_lines = -1`, `table_depth = -1`), and invalid
   enum strings still includes the offending key name. (If `toml_edit::de::Error` omits a nested path prefix
   like `sort.unknown`, wrap/format it or inspect `toml::de::Error`.)
5. **Emit `toml-fmt.schema.json` freshness check.** Keep a committed JSON Schema file and assert in a `#[test]` (under `dev-dependencies`) that regenerated output equals the committed file, so schema drift fails CI.

---

## 4. Ecosystem Comparison: `ryl`, `uv`, and `rumdl` (plus `ruff` and `tombi`)

| Tool      | Repo                                                      | Config Files                                                                          | Parsing                                                                                                                          | JSON Schema Generation                                                                                                 | Packaging / Drift Check                                                                                                                                                               |
| --------- | --------------------------------------------------------- | ------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **ryl**   | [`owenlamont/ryl`](https://github.com/owenlamont/ryl)     | `.ryl.toml`, `ryl.toml`, `[tool.ryl]` in `pyproject.toml`                             | `serde` deserialization into normalized Rust config structs (`NormalizedConfig`, `LintTable`, rule option structs)               | `schemars` derives generating committed `ryl.toml.schema.json` (used for SchemaStore / IDE validation)                 | Schema file committed in repo (`ryl.toml.schema.json`); _exact `toml` vs `toml_edit` dep and `schemars` dev-dep vs feature placement were not directly readable from search snippets_ |
| **uv**    | [`astral-sh/uv`](https://github.com/astral-sh/uv)         | `uv.toml`, `[tool.uv]` in `pyproject.toml`                                            | `serde` (`#[serde(deny_unknown_fields)]`) + `toml` crate in `crates/uv-settings` (`toml_edit` used elsewhere for manifest edits) | `schemars` (`"1.0.0"` in workspace `Cargo.toml`) via `#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]` | Internal `crates/uv-dev` generates/checks committed [`uv.schema.json`](https://github.com/astral-sh/uv/blob/main/uv.schema.json)                                                      |
| **rumdl** | [`rvben/rumdl`](https://github.com/rvben/rumdl)           | `.rumdl.toml`, `rumdl.toml`, `.config/rumdl.toml`, `[tool.rumdl]` in `pyproject.toml` | `toml` / `toml_edit` + `serde` in `src/config/`                                                                                  | `schemars` (`#[derive(schemars::JsonSchema)]`) on config & rule-config structs (e.g. `MD074Config`)                    | CLI subcommand `rumdl schema generate \| check \| print` (`make schema` / `make check-schema`) maintaining committed `rumdl.schema.json`                                              |
| **ruff**  | [`astral-sh/ruff`](https://github.com/astral-sh/ruff)     | `ruff.toml`, `[tool.ruff]` in `pyproject.toml`                                        | `serde` + TOML parsing on `Options`                                                                                              | `#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]`                                                      | `cargo dev generate-json-schema` maintains `ruff.schema.json`                                                                                                                         |
| **tombi** | [`tombi-toml/tombi`](https://github.com/tombi-toml/tombi) | `tombi.toml`, `[tool.tombi]` in `pyproject.toml`                                      | `serde` in `crates/tombi-config`                                                                                                 | `schemars` in `crates/tombi-config`                                                                                    | Generated schema for config validation                                                                                                                                                |

**Pattern takeaway:** None of the comparable Rust CLI linters/formatters maintain a hand-written config parser alongside a separate schema DTO. All of them use `serde` + `schemars` as a single source of truth, choosing between:

- **`[dev-dependencies]` / internal dev tool** (`uv`, `ruff`) when they want zero runtime binary impact from `schemars`/`serde_json`.
- **Runtime CLI subcommand** (`rumdl schema generate|check|print`) when they also want end users to dump the exact schema matching their installed binary version.

For `toml-fmt` today, `[dev-dependencies]` + a committed `toml-fmt.schema.json` + a CI drift test is the simplest fit (matching Karpathy simplicity principles); moving `schemars` behind an optional Cargo feature or subcommand later is straightforward if users request `toml-fmt --schema`.

---

## 5. Sources

### Primary External Sources

- `toml_edit` `0.25.22+spec-1.1.0` crate docs & `de` module: <https://docs.rs/toml_edit/0.25.22+spec-1.1.0>, <https://docs.rs/toml_edit/0.25.22+spec-1.1.0/toml_edit/de/>, <https://docs.rs/crate/toml_edit/0.25.22+spec-1.1.0/features>
- `toml-rs/toml` repository: <https://github.com/toml-rs/toml>
- `toml` crate docs & features: <https://docs.rs/toml/>, <https://lib.rs/crates/toml>
- `schemars` docs & repository (v1.x, Draft 2020-12): <https://docs.rs/schemars/latest/schemars/>, <https://github.com/GREsau/schemars>
- `toml_datetime` features (`serde_core` optional dep): <https://docs.rs/toml_datetime/latest/toml_datetime/>
- `owenlamont/ryl`: <https://github.com/owenlamont/ryl>
- `astral-sh/uv` (`Cargo.toml`, `uv.schema.json`, `crates/uv-settings`, `crates/uv-dev`): <https://github.com/astral-sh/uv/blob/main/Cargo.toml>, <https://github.com/astral-sh/uv/blob/main/uv.schema.json>
- `rvben/rumdl` (`src/config`, `rumdl schema generate|check|print`, `rumdl.schema.json`): <https://github.com/rvben/rumdl>
- `astral-sh/ruff`: <https://github.com/astral-sh/ruff>
- `tombi-toml/tombi` (`crates/tombi-config`): <https://github.com/tombi-toml/tombi>

### Local Repository Sources

- [`Cargo.toml`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/Cargo.toml)
- [`Cargo.lock`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/Cargo.lock)
- [`docs/adr/0001-use-toml-edit.md`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/docs/adr/0001-use-toml-edit.md)
- [`src/config.rs`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/config.rs)
- [`src/array_table_sort.rs`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/array_table_sort.rs)
- [`src/main.rs`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/src/main.rs)
- [`tests/cli_config.rs`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/cli_config.rs)
- [`tests/array_table_sort.rs`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/array_table_sort.rs)
- [`tests/table_reshape.rs`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/tests/table_reshape.rs)
