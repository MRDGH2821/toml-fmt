# JSON Schema Draft & Metadata Compatibility Across TOML Editors, Validators, and `schemars`

> Research question Q3 for `MRDGH2821/toml-fmt` issue #21.
> Researched: 2026-12-28 (using primary official docs, crates.io/docs.rs, GitHub repositories, and JSON Schema specifications).

## Executive Summary

- **Highest common supported JSON Schema draft:** **Draft-07** (`http://json-schema.org/draft-07/schema#`).
  - It is the explicit recommendation of **SchemaStore**, the **default** of **Ajv v8**, supported by **Tombi**, supported by **`jsonschema`** (Rust crate) and **`vscode-json-languageservice`**, and emitted cleanly by **`schemars`** via `SchemaSettings::draft07()` (using `/definitions` instead of `/$defs`).
  - **Taplo / Even Better TOML** documentation only guarantees **Draft-04**, while `taplo-common` depends on
    `jsonschema ^0.17.1` (which supports Draft 4, 6, 7, 2019-09, and 2020-12) and `schemars ^0.8.3` (Draft-07
    default). Draft-07 avoids Draft 2019-09/2020-12 keywords (`$defs`, `$ref` siblings,
    `unevaluatedProperties`, `prefixItems`, `$dynamicRef`) that older Taplo/IDE tooling and SchemaStore do not
    recommend.
- **Highest common standard metadata keywords:** `$schema`, `$id`, `title`, `description`, `default`, `examples` (all standard by Draft-07; `$id` and `examples` were introduced in Draft-06).
- **Deprecation metadata:** `deprecated: true` was standardized in **Draft 2019-09** (not Draft-07), though
  JSON Schema Draft-07 treats unknown keywords as ignored annotations for validation and tools like **Tombi**
  explicitly read `deprecated: true` (and `deprecationMessage` when paired with `deprecated: true`). For
  maximum compatibility, emit `deprecated: true` (via Rust `#[deprecated]` in `schemars`) **and** prefix
  `description` with `"DEPRECATED. ..."` per SchemaStore's `CONTRIBUTING.md`.
- **Editor-specific extensions (optional):** Keep standard metadata as the baseline. Do not rely on `markdownDescription` or `defaultSnippets` for Taplo or Tombi (those are `vscode-json-languageservice` extensions). Use `x-taplo` only for Taplo-specific docs/links (never alongside `$ref`), and use `x-tombi-*` (or `tombi.toml` `schemas[*].overrides[*]`) for Tombi sorting/formatting hints.
- **TOML binding & `$id`:** Use a single `#:schema https://<canonical-url>` top-comment directive (supported by both Taplo and Tombi; never rely on a `"$schema"` TOML key, which Tombi rejects), and set `$id` to the same canonical absolute HTTPS URL.

---

## Compatibility Matrix

### 1. JSON Schema Draft Support

| Tool / Crate                                       | Guaranteed / Documented Draft(s)                                                          | Default Draft                | Notes & Primary Caveats                                                                                                                                                                                                                                            |
| -------------------------------------------------- | ----------------------------------------------------------------------------------------- | ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Taplo** (`tamasfe/taplo`)                        | **Draft-04** (docs); `jsonschema ^0.17.1` dep supports Draft-04, 06, 07, 2019-09, 2020-12 | N/A (reads `$schema`)        | Official docs state _"All features from the JSON Schema Draft 4 specification are supported."_ `taplo-common` v0.6.0 depends on `jsonschema ^0.17.1` and `schemars ^0.8.3`. Maintenance is stalled per `tamasfe/taplo#715`.                                        |
| **Even Better TOML** (VS Code extension)           | Same as **Taplo** (`taplo-lsp`)                                                           | N/A                          | Backed by Rust `taplo-lsp` (not `vscode-json-languageservice`). Associations via `evenBetterToml.schema.associations`, `.taplo.toml`, `#:schema`, and SchemaStore.                                                                                                 |
| **Tombi** (`tombi-toml/tombi`)                     | **Draft-07, 2019-09, 2020-12** (partial per-keyword matrix)                               | N/A (reads `$schema`)        | Official docs publish a **Compliance Status** table (`✓` / `❌` / `-`) across Draft-07, 2019-09, and 2020-12. Avoid newer-draft features unless verified against the table (e.g., open issues on `allOf` + `unevaluatedProperties`).                               |
| **SchemaStore** (`SchemaStore/schemastore`)        | **Draft-07 recommended**                                                                  | N/A                          | `CONTRIBUTING.md` explicitly recommends `draft-07` and advises against later drafts _"until IDE and language support improves"_. Repo validates with `ajv ^8.18.0`, `ajv-draft-04`, `ajv-formats`, `@hyperupcall/ajv-formats-draft2019`, and `@exodus/schemasafe`. |
| **`schemars` v0.8.x**                              | Draft-07, 2019-09, 2020-12, OpenAPI 3.0                                                   | **Draft-07** (`definitions`) | `SchemaSettings::default()` emits `http://json-schema.org/draft-07/schema#` and `definitions_path = "/definitions"`.                                                                                                                                               |
| **`schemars` v1.0+**                               | Draft-07, 2019-09, 2020-12, OpenAPI 3.0                                                   | **Draft 2020-12** (`$defs`)  | Released 2025-06-23. Must explicitly call `SchemaSettings::draft07()` to emit Draft-07 (`meta_schemas::DRAFT07`, `"/definitions"`). `RootSchema` and `SchemaObject` were removed in favor of `Schema` wrapping `serde_json::Value`.                                |
| **`jsonschema` crate** (`Stranger6667/jsonschema`) | Draft-04, 06, 07, 2019-09, 2020-12                                                        | Auto-detects `$schema`       | Exposes `draft4`, `draft6`, `draft7`, `draft201909`, `draft202012` modules and `Draft` enum (`#[non_exhaustive]`).                                                                                                                                                 |
| **Ajv v8** (`ajv.js.org`)                          | Draft-07, 2019-09, 2020-12 (separate entry points)                                        | **Draft-07**                 | Default `import Ajv from "ajv"` is Draft-07. Draft 2019-09 requires `ajv/dist/2019`; Draft 2020-12 requires `ajv/dist/2020` (cannot mix Draft-07 and 2020-12 in one instance).                                                                                     |
| **`vscode-json-languageservice`**                  | Draft-07, 2019-09, 2020-12                                                                | Historically Draft-07        | Draft 2019-09 and 2020-12 support (`$dynamicRef`, `$dynamicAnchor`, `prefixItems`, `unevaluatedProperties`) landed through v6.0.0. Note: **not** used by Taplo/Even Better TOML.                                                                                   |

> **Verdict on Draft:** **Draft-07** is the highest common denominator. If you later adopt Draft 2020-12 features, you break SchemaStore's contribution guideline, Ajv's default export, and older Taplo/validator assumptions.

---

### 2. Metadata & Extension Keyword Support

| Keyword               | Standard Since           | Taplo / Even Better TOML                                                                                                                                                 | Tombi                                                                                                                                                                                 | SchemaStore Guidance                                                                                   | `schemars` Emission                                                                       | `vscode-json-languageservice` |
| --------------------- | ------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------- | ----------------------------- |
| `$schema`             | Draft-04                 | Supported (header of schema JSON)                                                                                                                                        | Supported                                                                                                                                                                             | Required; recommend Draft-07 URI                                                                       | Automatic from `SchemaSettings.meta_schema`                                               | Supported                     |
| `$id`                 | Draft-06 (replaced `id`) | Supported (`jsonschema ^0.17.1`)                                                                                                                                         | Supported (all 3 dialects)                                                                                                                                                            | Required (`id` or `$id`) for cross-schema `$ref` targets                                               | Not automatic on derive; add via root `Schema` / `Transform`                              | Supported                     |
| `title`               | Draft-04                 | Supported                                                                                                                                                                | Supported (annotation)                                                                                                                                                                | Standard                                                                                               | `#[schemars(title = "...")]` (or doc-comment heading)                                     | Supported                     |
| `description`         | Draft-04                 | Supported (hover fallback)                                                                                                                                               | Supported (annotation)                                                                                                                                                                | Standard; prefix with `"DEPRECATED. ..."` for deprecated keys                                          | Rust `///` doc comments or `#[schemars(description = "...")]`                             | Supported                     |
| `default`             | Draft-04                 | Supported                                                                                                                                                                | Supported (annotation)                                                                                                                                                                | Standard                                                                                               | From `#[serde(default)]` / serializable defaults                                          | Supported                     |
| `examples`            | Draft-06                 | Standard JSON Schema keyword                                                                                                                                             | Supported (annotation)                                                                                                                                                                | Standard                                                                                               | `#[schemars(example = <expr>)]` (repeatable) or `#[schemars(extend("examples" = [...]))]` | Supported                     |
| `deprecated`          | **Draft 2019-09**        | Standard Draft-07 validators ignore unknown keywords; not documented in `x-taplo`                                                                                        | Supported (`lint.rules.deprecated`, default `"warn"`)                                                                                                                                 | Include property; note Draft-07 tools may ignore `deprecated: true`, so also document in `description` | Emitted as `"deprecated": true` from Rust `#[deprecated]`                                 | Supported                     |
| `markdownDescription` | Non-standard (VS Code)   | **No** (no repo hits for Taplo implementing it; use `x-taplo.docs.main` for Markdown)                                                                                    | **No** (not documented)                                                                                                                                                               | Listed as `vscode-json-languageservice` extension                                                      | Not built-in (possible via `#[schemars(extend(...))]`)                                    | **Yes**                       |
| `deprecationMessage`  | Non-standard (VS Code)   | **No** (no repo hits in `tamasfe/taplo`)                                                                                                                                 | **Yes, only with `deprecated: true`** (ignored alone)                                                                                                                                 | Non-standard                                                                                           | Not built-in (possible via `#[schemars(extend(...))]`)                                    | **Yes**                       |
| `defaultSnippets`     | Non-standard (VS Code)   | **No** (no repo hits in `tamasfe/taplo`)                                                                                                                                 | **No** (not documented)                                                                                                                                                               | Listed as `vscode-json-languageservice` extension                                                      | Not built-in (possible via `#[schemars(extend(...))]`)                                    | **Yes**                       |
| `x-taplo`             | Taplo extension          | **Yes** (`hidden`, `docs.main` [MD], `docs.enumValues`, `docs.defaultValue`, `links.key`, `links.enumValues`, `links.defaultValue`). **Ignored if `$ref` is a sibling.** | Ignored                                                                                                                                                                               | Allowed custom extension                                                                               | Via `#[schemars(extend(...))]` / `Transform`                                              | Ignored                       |
| `x-tombi-*`           | Tombi extension          | Ignored                                                                                                                                                                  | **Yes** (`x-tombi-table-keys-order`, `x-tombi-array-values-order`, `x-tombi-array-values-order-by`, `x-tombi-toml-version`, `x-tombi-additional-key-label`, `x-tombi-string-formats`) | Allowed custom extension                                                                               | Via `#[schemars(extend(...))]` / `Transform`                                              | Ignored                       |

_Verification note:_ `tamasfe/taplo` GitHub source code returned no hits for `markdownDescription`, `deprecationMessage`, or `defaultSnippets`. Earlier third-party summaries conflate `vscode-json-languageservice` (used for JSON files in VS Code) with `taplo-lsp` (written in Rust, powering Even Better TOML). Treat those three VS Code keywords as unsupported in Taplo.

---

## Detailed Findings by Component

### 1. Taplo (`tamasfe/taplo`)

- **Spec claim:** Taplo's official schema authoring guide states: _"All features from the JSON Schema Draft 4 specification are supported."_ Schemas must be JSON (not YAML) and may contain external and recursive references.
- **Dependency reality:** `taplo-common` (v0.6.0 on docs.rs) depends on `jsonschema ^0.17.1` (whose `Draft` enum covers `Draft4`, `Draft6`, `Draft7`, `Draft201909`, `Draft202012`) and `schemars ^0.8.3` (whose default is Draft-07).
- **Metadata & extensions:** Taplo defines the `x-taplo` object with:
  - `hidden` (`bool`)
  - `docs.main` (Markdown; falls back to `description`), `docs.enumValues`, `docs.defaultValue`
  - `links.key`, `links.enumValues`, `links.defaultValue`
  - **Caveat:** If a schema object contains `$ref`, Taplo ignores `x-taplo` and other sibling properties.
- **Maintenance status:** In `tamasfe/taplo#715`, the maintainer stated they had been effectively inactive for 1–2 years and the planned rework is unlikely to happen. Do not expect new Draft 2020-12 LSP features from Taplo.

### 2. Even Better TOML (VS Code extension)

- Lives in `tamasfe/taplo` (`editors/vscode`) and embeds `taplo-lsp` (Rust), **not** Microsoft's `vscode-json-languageservice`.
- Inherits Taplo's exact JSON Schema draft and metadata behavior.
- Schema binding options:
  1. `#:schema <URL-or-path>` header directive (one directive per document)
  2. `evenBetterToml.schema.associations` VS Code setting (supports `https://`, relative paths, `file://`, `taplo://`)
  3. `.taplo.toml` (`[[rule]]`)
  4. SchemaStore catalog auto-matching

### 3. Tombi (`tombi-toml/tombi`)

- **Draft support:** Official docs maintain a **Compliance Status** matrix across **Draft-07**, **Draft 2019-09**, and **Draft 2020-12**, marking each keyword as `✓` (supported), `❌` (not yet implemented), or `-` (not in dialect). Core keywords (`$id`, `$schema`, `$ref`, `$defs`, `definitions`) are tracked there.
- **Metadata & deprecation:**
  - Supports standard annotations (`title`, `description`, `default`, `examples`, `deprecated`) and documents `lint.rules.deprecated` (`"off"` / `"warn"` / `"error"`, default `"warn"`).
  - Explicitly accepts `deprecationMessage` (from `vscode-json-languageservice`) **only alongside `deprecated: true`**; if `deprecated: true` is absent, `deprecationMessage` is ignored.
- **Custom extensions (`x-tombi-*`):** `x-tombi-table-keys-order`, `x-tombi-array-values-order`, `x-tombi-array-values-order-by`, `x-tombi-toml-version`, `x-tombi-additional-key-label`, `x-tombi-string-formats`. Tombi also allows configuring overrides locally in `tombi.toml` (`schemas[*].overrides[*]`) instead of mutating published schemas.
- **Schema selection priority:**
  1. `#:schema <URL-or-path>` top-comment directive (Taplo-compatible)
  2. `[[schemas]]` in `tombi.toml`
  3. JSON Schema Store catalog
- **Important incompatibility:** Tombi explicitly does **not** support a `"$schema"` key inside TOML files because `$schema` is not part of the TOML specification.

### 4. SchemaStore (`SchemaStore/schemastore`)

- `CONTRIBUTING.md` explicitly recommends **`draft-07`** and discourages newer drafts (`2019-09`, `2020-12`) until IDE/language-server support matures.
- Cross-schema `$ref` requirements:
  - Both schemas must live locally in SchemaStore and share the same draft (e.g., `draft-07`).
  - Referenced target schema must declare `id` or `$id` equal to `"https://www.schemastore.org/<schema>.json"`.
- Deprecation guidance:
  - Keep deprecated keys so older configs still validate.
  - Because `deprecated: true` was added in Draft 2019-09 and may be ignored by Draft-07 tools, include `"DEPRECATED. ... Migrate to ..."` in `description`.
- Tooling in `package.json`: `ajv ^8.18.0`, `ajv-draft-04 ^1.0.0`, `ajv-formats ^2.1.1`, `@hyperupcall/ajv-formats-draft2019 ^1.7.2`, `@exodus/schemasafe ^1.3.0`.

### 5. `schemars` (`GREsau/schemars`)

- **v0.8.x:** `SchemaSettings::default()` targets **Draft-07** (`http://json-schema.org/draft-07/schema#`, `definitions_path = "/definitions"`).
- **v1.0.0** (released 2025-06-23): `SchemaSettings::default()` switched to **Draft 2020-12** (`https://json-schema.org/draft/2020-12/schema`, `definitions_path = "/$defs"`). `RootSchema` and `SchemaObject` were removed; `Schema` wraps `serde_json::Value`.
- **Preset constructors** (v1.x `schemars::generate::SchemaSettings`):
  - `SchemaSettings::draft07()` → `meta_schemas::DRAFT07` (`"http://json-schema.org/draft-07/schema#"`), `definitions_path = "/definitions"`
  - `SchemaSettings::draft2019_09()` → `meta_schemas::DRAFT2019_09` (`"https://json-schema.org/draft/2019-09/schema"`), `definitions_path = "/$defs"`
  - `SchemaSettings::draft2020_12()` → `meta_schemas::DRAFT2020_12` (`"https://json-schema.org/draft/2020-12/schema"`), `definitions_path = "/$defs"`
  - `SchemaSettings::openapi3()` → OpenAPI 3.0
- **Metadata emission:**
  - `$schema`: set automatically from `SchemaSettings.meta_schema`.
  - `$id`: set explicitly on the root `Schema` (e.g., via a `Transform` or JSON map insert).
  - `title`: `#[schemars(title = "...")]` (or doc-comment heading).
  - `description`: outer doc comments (`/// ...`) or `#[schemars(description = "...")]`.
  - `default`: respected from `#[serde(default)]` / field default values when serializable.
  - `deprecated`: emitted as `"deprecated": true` when Rust `#[deprecated]` is present on a struct, enum, variant, or field.
  - `examples`: `#[schemars(example = <expr>)]` (repeatable; in v1.x, takes an expression implementing `Serialize` — bare string literals matching function-path form are rejected; use `&"foo"` or `foo()`) or `#[schemars(extend("examples" = [...]))]`.

### 6. JSON Schema Ecosystem

- **Specification milestones for metadata keywords:**
  - `title`, `description`, `default`: Draft-04+ (universal).
  - `$id`: Draft-06 (replaced Draft-04's `id`).
  - `examples`: **Draft-06** (annotation-only; `default` is implicitly usable as an example).
  - `readOnly`, `writeOnly`: Draft-07.
  - `deprecated`: **Draft 2019-09** (boolean annotation; omit instead of emitting `false`).
- **`jsonschema` crate (`Stranger6667/jsonschema`):** Supports `Draft4`, `Draft6`, `Draft7`, `Draft201909`, and `Draft202012`; auto-detects from `$schema`.
- **Ajv v8 (`ajv.js.org`):** Default export is **Draft-07**. Draft 2019-09 (`ajv/dist/2019`) and Draft 2020-12 (`ajv/dist/2020`) require separate entry points and cannot be mixed with Draft-07 in the same Ajv instance.
- **`vscode-json-languageservice`:** Historically targeted Draft-07; added Draft 2019-09 and 2020-12 support through v6.0.0. Defines `markdownDescription`, `deprecationMessage`, and `defaultSnippets` as VS Code extensions.

---

## `#:schema` Directive & `$id` Best Practices

1. **Always use `#:schema` at the top of TOML files**, preceded only by comments/directives:

   ```toml
   #:schema https://<canonical-host>/toml-fmt.schema.json
   ```

   - Supported by both Taplo/Even Better TOML and Tombi.
   - Use **at most one** `#:schema` directive per file (Taplo does not support multiple).
   - Relative paths (e.g., `#:schema ./schema.json`) work locally, while absolute HTTPS URLs work everywhere without repo-relative path assumptions.

2. **Do not use `"$schema" = "..."` as a TOML table key.** Tombi explicitly ignores/rejects it because it is not part of the TOML spec.

3. **Set `$id` to the canonical absolute HTTPS URL** where the schema is hosted (e.g., matching the `#:schema` URL, or `https://www.schemastore.org/<name>.json` if submitted to SchemaStore) to prevent relative URI resolution ambiguities.

4. **Use the exact Draft-07 `$schema` URI:**

   ```json
   {
     "$schema": "http://json-schema.org/draft-07/schema#",
     "$id": "https://<canonical-host>/toml-fmt.schema.json"
   }
   ```

   _(Note `http://` and trailing `#` — this matches `schemars::consts::meta_schemas::DRAFT07` and canonical Draft-07 meta-schema checks.)_

5. **Recommended `schemars` v1.x configuration for `toml-fmt`:**

   ```rust
   use schemars::generate::SchemaSettings;

   let settings = SchemaSettings::draft07();
   let mut schema = settings.into_generator().into_root_schema_for::<Config>();
   schema.insert("$id".into(), "https://<canonical-host>/toml-fmt.schema.json".into());
   ```

---

## Repository Context (`toml-fmt`)

- [`.config/tombi.toml`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/.config/tombi.toml) configures
  Tombi using `[[schemas]]` entries pointing to external HTTPS schemas (e.g.,
  `https://schemastore.org/treefmt.json`, `https://www.schemastore.org/ryl.json`,
  `https://www.schemastore.org/bunfig.json`, `https://docs.cocogitto.io/cog-schema.json`,
  `https://mise.jdx.dev/schema/mise.json`, `https://raw.githubusercontent.com/...`), alongside value-level `#
tombi: format.rules.array-values-order = "ascending"` comments and `strict = false`.
- [`Cargo.toml`](file:///home/mr-fw16/Projects/Source-Codes/toml-fmt/Cargo.toml) currently has no `schemars` dependency yet (only `clap`, `toml_edit`, and Unix `libc`).
- `docs/public/` does not exist yet in this workspace (checked during research).

---

## Primary Sources

- Taplo — Developing Schemas: <https://taplo.tamasfe.dev/configuration/developing-schemas.html>
- Taplo — Directives: <https://taplo.tamasfe.dev/configuration/directives.html>
- Taplo — Maintenance Status (`tamasfe/taplo#715`): <https://github.com/tamasfe/taplo/issues/715>
- `taplo-common` on docs.rs (dependencies): <https://docs.rs/taplo-common/>
- `jsonschema` v0.17.1 `Draft` enum: <https://docs.rs/jsonschema/0.17.1/jsonschema/enum.Draft.html>
- `jsonschema` crate repo: <https://github.com/Stranger6667/jsonschema>
- Tombi — Documentation & Schema Priority / `x-tombi-*`: <https://tombi-toml.github.io/tombi/>
- Tombi — Config (`tombi.toml` showing `[[schemas]]`): <https://github.com/tombi-toml/tombi/blob/main/tombi.toml>
- SchemaStore — `CONTRIBUTING.md`: <https://github.com/SchemaStore/schemastore/blob/master/CONTRIBUTING.md>
- SchemaStore — `package.json`: <https://github.com/SchemaStore/schemastore/blob/master/package.json>
- `schemars` — GitHub & `CHANGELOG.md`: <https://github.com/GREsau/schemars>
- `schemars` — `SchemaSettings`: <https://docs.rs/schemars/latest/schemars/generate/struct.SchemaSettings.html>
- `schemars` — `meta_schemas` constants: <https://docs.rs/schemars/latest/schemars/consts/meta_schemas/index.html>
- `schemars` — Attributes (`deprecated`, `example`, `extend`): <https://docs.rs/schemars/latest/schemars/>
- JSON Schema — Annotations reference: <https://json-schema.org/understanding-json-schema/reference/annotations>
- JSON Schema — Draft-06 release notes (`examples`, `default`, `$id`): <https://json-schema.org/draft-06/json-schema-release-notes>
- Learn JSON Schema — `$id`, `title`, `description`, `default`, `examples`, `deprecated`: <https://www.learnjsonschema.com/>
- Ajv — JSON Schema Drafts (`ajv`, `ajv/dist/2019`, `ajv/dist/2020`): <https://ajv.js.org/json-schema.html>
- `vscode-json-languageservice` — `src/jsonSchema.ts`: <https://github.com/microsoft/vscode-json-languageservice/blob/main/src/jsonSchema.ts>
