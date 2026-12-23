# Use `toml_edit` for TOML v1.1.0 parsing and structural edits

Status: accepted

`toml-fmt` builds its document model on `toml_edit` (`0.25.x+spec-1.1.0`) rather than wrapping `taplo`, wrapping `tombi`'s internal crates, writing a custom lossless CST parser from scratch, or adopting `toml_dom`.

`taplo` targets TOML v1.0.0 only and cannot meet our TOML v1.1.0 requirement.
`tombi` supports TOML v1.1.0, but its internal crates are designed around the
`tombi` binary rather than general comment-preserving structural edits.
`toml_dom` supports TOML v1.1.0 and synchronized DOM/CST editing, but it is
newer, less battle-tested, and bundles ATML features we do not need. `toml_edit`
is maintained under `toml-rs`, supports TOML v1.1.0, preserves comments and
whitespace via `Decor`, and exposes direct mutation APIs for dotted keys,
tables, inline tables, and `[[array_of_tables]]` blocks.

The trade-off is that `toml_edit` does not provide a full opinionated formatter (line wrapping, alignment, blank-line normalization), and `Table::sort_values()` is non-recursive with subtle decor handling on nested dotted keys. We own that formatting and reshaping layer on top of `toml_edit`.
