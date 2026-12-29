# Use `toml_edit::de` on private `Raw*` structs and dev-only `schemars` for Draft-07 JSON Schema

Status: accepted

`toml-fmt` parses TOML configuration files using `serde` and
`toml_edit::de::from_str` on private `#[serde(deny_unknown_fields)]` `Raw*`
structs, and generates `docs/public/schema.json` using `schemars` v1.x in
`[dev-dependencies]` via `#[cfg_attr(test, derive(schemars::JsonSchema))]`.
Because `serde` does not allow combining `#[serde(deny_unknown_fields)]` with
`#[serde(flatten)]`, `Raw*` structs spell out shared fields explicitly instead
of flattening common structs.

Using a hand-written `toml_edit::DocumentMut` parser alongside a separate
test-only schema DTO would duplicate the config surface and rely on parity
tests to catch drift. Sharing `#[serde(...)]` attributes between `Deserialize`
and `JsonSchema` keeps runtime parsing and editor schema generation coupled as a
single source of truth while removing manual table-iteration boilerplate.

Keeping `toml_edit` (with its `serde` feature enabled) avoids adding the `toml`
crate as a second TOML parser and stays aligned with
[ADR 0001](./0001-use-toml-edit.md). Keeping `schemars` and `serde_json`
strictly in `[dev-dependencies]` keeps schema generation out of the release
binary and avoids adding a CLI subcommand. `UPDATE_SCHEMA=1 cargo test`
regenerates `docs/public/schema.json`, and plain `cargo test --locked` fails on
drift.

Public `Config` and `PartialConfig` structs do not derive `Deserialize` or
`JsonSchema`, so internal `cli_overrides` remains structurally excluded from
config files and the schema. (The earlier exclusion of `.editorconfig`-only
`trim_trailing_whitespace` was superseded by
[ADR 0007](./0007-file-overrides-and-editorconfig-parity.md).) Nested deserialization errors are prefixed with their dotted key
paths so exit-`3` diagnostics continue to name offending keys such as
`quote.unknown` and `sort.unknown`. `ArraySortBy` avoids `#[serde(untagged)]`;
`by` deserializes as `Option<String>`, rejects `""`, and emits a custom
`oneOf` schema allowing `"first_key"` or any non-empty string.

The generated schema explicitly uses `SchemaSettings::draft07()`
(`http://json-schema.org/draft-07/schema#`) with
`$id: "https://mrdgh2821.github.io/toml-fmt/schema.json"`, `inline_subschemas =
true`, and standard metadata only (no `markdownDescription`,
`deprecationMessage`, `defaultSnippets`, `x-taplo`, or `x-tombi-*`). Draft-07
maximizes compatibility across Taplo, Even Better TOML, Tombi, SchemaStore, and
Ajv v8 defaults. Because `schemars` v1 emits `"format": "uint"` for `usize`
and `"default": null` for `Option<usize>` with `#[serde(default)]`, the test
generator strips both so the emitted schema stays strictly TOML- and
Draft-07-compatible.
