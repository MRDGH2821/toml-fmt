# TOML formatter option surfaces

Date: 2026-12-23

## Scope and method

This note lists every option that controls the output of six sources, so that the toml-fmt CLI can choose its own option names and defaults with the prior art in view.
It also covers two features the CLI plans, collapsing tables into dotted keys up to a depth and sorting arrays of tables by their first key, and records what each source already does there.

Only primary sources were used. GitHub sources were read at a pinned commit through the raw file API, and the npm package was unpacked from the registry tarball.
Docs pages were read on the date above. Line ranges refer to the pinned commit.

| Source             | Version or commit inspected                                                                                                                                            |
| ------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| toml-sort          | commit `bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16`, `pyproject.toml` version 0.26.0                                                                                     |
| toml-fmt (tox-dev) | commit `dd04e39864fdadde98519e55c78323ed7cde5a77`, latest tag `tox-toml-fmt/1.13.1`                                                                                    |
| tombi              | tag v1.12.2 (`1cbfb570b92902cc4fa3c49477e5fe60b95d95e2`) and HEAD `28179b6f925ca10b16cd44b5922e5fab23fbd79c`; `crates/tombi-config/src/format.rs` is identical at both |
| Taplo              | commit `08f343be02ce1b20296470396a42f0fa47820449`                                                                                                                      |
| Prettier           | prettier 3.10.3 docs, `prettier-plugin-toml` 4.1.0 (gitHead `c382200f479ac6a26000928d8ae519d198e6e4a9`, depends on `tombit` ^0.1.3)                                    |
| EditorConfig       | editorconfig.org and the EditorConfig-Properties wiki page                                                                                                             |

## 1. toml-sort

toml-sort is a Python CLI with no standalone config file. It reads `[tool.tomlsort]` from `pyproject.toml` in the current directory, and CLI flags override config values ([cli.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/cli.py#L67-L83)).
Config keys use the flag name with `-` replaced by `_` ([README.md](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/README.md#L106-L131)).
Output always ends with exactly one newline ([tomlsort.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/tomlsort.py#L282-L291)).

### Sorting flags

| Flag                   | Config key                      | Type                    | Default | Effect                                                                                                                                                                                                                                     |
| ---------------------- | ------------------------------- | ----------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `--ignore-case` / `-I` | `ignore_case`                   | bool                    | `false` | Lowercases names before comparing ([tomlsort.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/tomlsort.py#L151-L153)). It reads the global config, so an override cannot set it per table |
| `--all` / `-a`         | `all`                           | bool                    | `false` | Implies `--sort-table-keys`, `--sort-inline-tables` and `--sort-inline-arrays` ([cli.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/cli.py#L395-L402))                                  |
| `--no-sort-tables`     | `no_sort_tables`                | bool                    | `false` | Tables and arrays of tables are sorted by header name by default. This flag keeps source order ([tomlsort.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/tomlsort.py#L173-L177))        |
| `--sort-table-keys`    | `sort_table_keys`               | bool                    | `false` | Sorts keys inside tables. Inline tables and arrays are excluded                                                                                                                                                                            |
| `--sort-inline-tables` | `sort_inline_tables`            | bool                    | `false` | Sorts keys inside inline tables                                                                                                                                                                                                            |
| `--sort-inline-arrays` | `sort_inline_arrays`            | bool                    | `false` | Sorts array members by the string form of each value ([tomlsort.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/tomlsort.py#L179-L193))                                                  |
| `--sort-first KEYS`    | `sort_first` (array of strings) | string, comma separated | `""`    | Keys named here sort before the rest. A dotted entry such as `a.b` becomes an override on table `a` for key `b` ([cli.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/cli.py#L147-L170)) |

Sorting behaviour and edge cases, from [tomlsort.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/tomlsort.py#L155-L177):

- The sort key is `(index in the first list, name)`, so keys in `first` keep the order they were listed in.
- The library dataclass `SortConfiguration` defaults `table_keys` to `True` ([tomlsort.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/tomlsort.py#L37-L46)), while the CLI default is off unless a flag sets it. Python API users and CLI users therefore get different defaults.
- An array of tables is ordered among the other tables by its header name, and the tables inside it are only key-sorted. The order of the elements within one array of tables is never changed ([tomlsort.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/tomlsort.py#L186-L189)).

### Per-table overrides

`[tool.tomlsort.overrides."path.to.key"]` accepts four keys and nothing else ([cli.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/cli.py#L123-L144)).
The path is matched with `fnmatchcase`, so glob wildcards work and matching is case-sensitive ([tomlsort.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/tomlsort.py#L98-L126)).
An exact match wins over a pattern. Otherwise the first matching pattern in file order is used.

| Key             | Type             | Default | Effect                                         |
| --------------- | ---------------- | ------- | ---------------------------------------------- |
| `first`         | array of strings | `[]`    | Keys to sort first in the matching table       |
| `table_keys`    | bool or absent   | absent  | Overrides `--sort-table-keys` for the table    |
| `inline_tables` | bool or absent   | absent  | Overrides `--sort-inline-tables` for the table |
| `inline_arrays` | bool or absent   | absent  | Overrides `--sort-inline-arrays` for the table |

### Comment flags

All default to off, which keeps comments ([cli.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/cli.py#L270-L302)).

| Flag                   | Config key             | Effect                                                                      |
| ---------------------- | ---------------------- | --------------------------------------------------------------------------- |
| `--no-header`          | not accepted in config | Deprecated alias for `--no-header-comments`                                 |
| `--no-comments`        | `no_comments`          | Implies all four `--no-*-comments` flags                                    |
| `--no-header-comments` | `no_header_comments`   | Drops comments at the top of the document that are followed by a blank line |
| `--no-footer-comments` | `no_footer_comments`   | Drops comments after the last item                                          |
| `--no-inline-comments` | `no_inline_comments`   | Drops comments at the end of a line                                         |
| `--no-block-comments`  | `no_block_comments`    | Drops comments on their own line                                            |

toml-sort classifies comments as header, footer, inline or block, attaches block comments to the item directly below them, and drops orphan comments that a blank line separates from every item ([README.md](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/README.md#L174-L243)).

### Formatting flags

| Flag                             | Config key                     | Type                   | Default                            | Effect                                                                                                                                                                                                      |
| -------------------------------- | ------------------------------ | ---------------------- | ---------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `--spaces-before-inline-comment` | `spaces_before_inline_comment` | int, one of 1 to 4     | `1` on the CLI, `2` in the library | Spaces between a value and a following comment                                                                                                                                                              |
| `--spaces-indent-inline-array`   | `spaces_indent_inline_array`   | int, one of 2, 4, 6, 8 | `2`                                | Indentation for a multiline array, passed to the formatter as `indent` ([tomlsort.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/tomlsort.py#L282-L289)) |
| `--trailing-comma-inline-array`  | `trailing_comma_inline_array`  | bool                   | `false`                            | Adds a trailing comma after the last member of a multiline array                                                                                                                                            |

The CLI help gives `--spaces-before-inline-comment` a default of 1, and `parser.set_defaults` applies a config value on top ([cli.py L306-337](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/cli.py#L306-L337)).
The library dataclass default is `2` ([tomlsort.py L49-55](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/tomlsort.py#L49-L55)).

There is no option for indent style, table indentation, line width, line endings, quote style, alignment or blank lines between tables.
Config values are type-checked, and an unknown key stops the tool with an error ([cli.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/cli.py#L94-L118)).

toml-sort has 18 flags and config keys that affect output, plus 4 override keys.

## 2. toml-fmt (tox-dev)

The repository at the inspected commit is a Rust workspace. It ships `pyproject-fmt` and `tox-toml-fmt`, which are file-specific formatters, and it contains no general-purpose TOML formatter binary ([README.md](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/README.md#L1-L14)).
The shared CLI is defined once in `toml-fmt-common` ([**init**.py](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/toml-fmt-common/src/toml_fmt_common/__init__.py#L721-L783)).

Settings resolve in this order. CLI values are the defaults, a shared `<prog>.toml` file found by walking up from the input overrides them, and the `[<prog>]` table inside the file being formatted wins last ([configuration.rst](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/tox-toml-fmt/docs/configuration.rst#L34-L56)).
An unknown key or a value of the wrong type stops formatting.

### Shared formatting options

| CLI flag                | TOML key              | Type                  | Default   | Effect                                                                                                                                                                                                                                                   |
| ----------------------- | --------------------- | --------------------- | --------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `--column-width`        | `column_width`        | int, 0 to 10000       | `120`     | Lines wider than this get arrays expanded and strings wrapped. Width is measured in columns, so a CJK character counts as two ([width.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/width.rs#L1-L14)) |
| `--indent`              | `indent`              | int, 0 to 10000       | `2`       | Spaces per indentation level for continuation lines                                                                                                                                                                                                      |
| `--table-format`        | `table_format`        | `"short"` or `"long"` | `"short"` | `short` collapses sub-tables into dotted keys, `long` writes them with their own headers                                                                                                                                                                 |
| `--sub-table-spacing`   | `sub_table_spacing`   | string                | `""`      | Text between sub-tables of one group in long form. Each `\n` is one blank line                                                                                                                                                                           |
| `--separate-root-table` | `separate_root_table` | string                | `"\n"`    | Text between root table groups                                                                                                                                                                                                                           |
| `--expand-tables`       | `expand_tables`       | list of table names   | `[]`      | Tables always written with their own header                                                                                                                                                                                                              |
| `--collapse-tables`     | `collapse_tables`     | list of table names   | `[]`      | Tables always folded into dotted keys                                                                                                                                                                                                                    |
| `--skip-wrap-for-keys`  | `skip_wrap_for_keys`  | list of key patterns  | `[]`      | Keys whose values are never wrapped. `*` matches one dotted segment ([configuration.rst](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/tox-toml-fmt/docs/configuration.rst#L64-L74))                                 |

The count limits come from `_count_argument` ([**init**.py](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/toml-fmt-common/src/toml_fmt_common/__init__.py#L520-L538)).

### tox-toml-fmt specific option

| CLI flag    | TOML key   | Type            | Default | Effect                                                                                                                                                                                                                          |
| ----------- | ---------- | --------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `--pin-env` | `pin_envs` | list of strings | `[]`    | Environments whose tables are written first, ahead of the name-based order ([**main**.py](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/tox-toml-fmt/src/tox_toml_fmt/__main__.py#L51-L60)) |

### How collapse and expand are decided

This is the part most relevant to the planned extras.

- `Tables::should_collapse` walks from the full table name up to its first segment and returns at the closest setting that names the table or one of its parents. `collapse_tables` is checked before `expand_tables` at each depth, so a collapse entry wins a tie at the same depth.
  With no match it returns the `table_format` default ([shape.rs L19-46](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/shape.rs#L19-L46)).
- Names are parsed as TOML keys, so `a."b.c"` is two segments and differs from `a.b.c` ([shape.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/shape.rs#L20-L28)).
- Collapse works deepest table first, so `[a.b.c]` reaches `[a]` as `b.c.key` ([nesting.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/nesting.rs#L50-L57)).
- A table is left alone when its parent header is repeated, when the parent cannot hold entries, when the table is empty but has tables below it, or when every one of its keys is a commented-out key ([nesting.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/nesting.rs#L75-L94)).
- An array of tables `[[name.sub]]` is folded into `sub = [ { ... } ]`, an array of inline tables, and not into dotted keys ([nesting.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/nesting.rs#L14-L21)).
- An empty table becomes `leaf = {}` in the parent ([nesting.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/nesting.rs#L110-L116)).
- Comments above the folded header move to the first key the table brought along, and the blank lines around the header are dropped ([nesting.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/nesting.rs#L120-L137)).
- The fold respects `column_width` and `indent` through `nesting::Width`.
- Only certain tables are collapse targets. For tox these are `[env_run_base]`, `[env_pkg_base]` and each `[env.NAME]` ([main.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/tox-toml-fmt/rust/src/main.rs#L223-L242)). `[env]` itself is never folded.
- Expand is the inverse. `nesting::expand` turns `name.key` entries in `[env]` into `[env.name]` headers, and `expand_where` writes dotted keys back out as headers for tables that should not collapse ([main.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/tox-toml-fmt/rust/src/main.rs#L176-L190)).

There is no numeric depth setting. Collapse is all-or-nothing per named table, with a global default and two name lists to override it.

### Ordering and layout that have no option

These behaviours are fixed in code ([main.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/tox-toml-fmt/rust/src/main.rs#L204-L221), [shape.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/shape.rs#L64-L85)).

- Table order follows a fixed root key order, then env tables sorted by name, then `[env]` last ([lib.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/tox-rules/src/lib.rs#L584-L605)). Keys inside env tables follow a fixed key order.
- Arrays with a trailing comma, a member comment, or a line past `column_width` are written one member per line, and every multiline array ends with a trailing comma ([formatting.rst](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/tox-toml-fmt/docs/formatting.rst#L46-L72)).
- The Rust layout always writes LF ([shape.rs L72](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/shape.rs#L72)).
  The Python CLI writes the file back with the line ending it detected on input, choosing the most common one and LF on a tie ([**init**.py L274-287](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/toml-fmt-common/src/toml_fmt_common/__init__.py#L274-L287)).
- Runs of blank lines are capped at two ([shape.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/shape.rs#L84-L84)).
- A `# Group:` comment opens a block that sorting does not cross ([group.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/group.rs#L4-L34)).
- A comment of the form `# key = value` is treated as a disabled key, sorted with its table, and commented again ([disabled.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/disabled.rs#L1-L18)).

toml-fmt has 8 shared formatting options and 1 tool-specific option, plus 5 run-mode flags (`-s/--stdout`, `--check`, `-n/--no-print-diff`, `--config`, `-V/--version`) that do not change output ([**init**.py](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/toml-fmt-common/src/toml_fmt_common/__init__.py#L420-L446)).

## 3. tombi formatter

All formatting options live under `format.rules` in `tombi.toml` and are kebab-case ([format.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/format.rs#L17-L35)).
Unknown fields are rejected. Each rule can also be set per schema, per schema override target, and per file glob through `[[schemas]]` and `[[overrides]]`.
The more specific setting is merged on top ([configuration#available-options](https://tombi-toml.github.io/tombi/v1.12.2/docs/configuration#available-options), [format.rs L328-379](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/format.rs#L328-L379)).

The [formatter landing page](https://tombi-toml.github.io/tombi/v1.12.2/docs/formatter/) has no option table. The full list with defaults is on the configuration page.

### Format rules

Defaults are from the configuration page, confirmed against the `Default` impls in `crates/tombi-config/src/types/`.

| Key under `format.rules`            | Type and values                      | Default                                                                                                                                                                                                                                         | Effect                                                                                                                                                                                                                                             |
| ----------------------------------- | ------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `line-width`                        | non-zero integer                     | unset, no limit                                                                                                                                                                                                                                 | Arrays wider than this expand to multiple lines                                                                                                                                                                                                    |
| `line-ending`                       | `"auto"`, `"lf"`, `"crlf"`           | the docs list `"lf"`; the Rust `Default` is `Auto` ([line_ending.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/types/line_ending.rs#L5-L10))                                    | Line ending of the output. `auto` detects it from the source                                                                                                                                                                                       |
| `indent-style`                      | `"space"`, `"tab"`                   | `"space"`                                                                                                                                                                                                                                       | Indentation character                                                                                                                                                                                                                              |
| `indent-width`                      | integer                              | `2`                                                                                                                                                                                                                                             | Spaces per level, used only when `indent-style` is `space`                                                                                                                                                                                         |
| `indent-sub-tables`                 | bool                                 | `false`                                                                                                                                                                                                                                         | Indents a sub-table header under its parent                                                                                                                                                                                                        |
| `indent-table-key-value-pairs`      | bool                                 | `false`                                                                                                                                                                                                                                         | Indents key-value pairs under a table header                                                                                                                                                                                                       |
| `indent-multiline-strings`          | bool                                 | `false`                                                                                                                                                                                                                                         | Indents multiline basic strings and adds line continuations where leading whitespace carries no value ([format.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/format.rs#L106-L127)) |
| `key-value-equals-sign-space-width` | integer                              | `1`                                                                                                                                                                                                                                             | Spaces on each side of `=`                                                                                                                                                                                                                         |
| `key-value-equals-sign-alignment`   | bool                                 | `false`                                                                                                                                                                                                                                         | Aligns `=` across consecutive pairs. Does not apply inside single-line inline tables ([format.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/format.rs#L194-L213))                  |
| `string-quote-style`                | `"double"`, `"single"`, `"preserve"` | `"double"`                                                                                                                                                                                                                                      | Preferred quote for string values                                                                                                                                                                                                                  |
| `key-quote-style`                   | same three values                    | unset, falls back to `string-quote-style` ([format.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/format.rs#L215-L220))                                                          | Preferred quote for quoted keys                                                                                                                                                                                                                    |
| `comment-style`                     | `"normalize"`, `"preserve"`          | `"normalize"`                                                                                                                                                                                                                                   | `normalize` rewrites comment text to tombi's rules ([comment_style.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/types/comment_style.rs))                                          |
| `trailing-comment-space-width`      | integer                              | `2`                                                                                                                                                                                                                                             | Spaces between a value and a trailing comment                                                                                                                                                                                                      |
| `trailing-comment-alignment`        | bool                                 | `false`                                                                                                                                                                                                                                         | Aligns trailing comments across consecutive pairs. Table header comments are not aligned ([format.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/format.rs#L231-L250))              |
| `array-bracket-space-width`         | integer                              | `0`                                                                                                                                                                                                                                             | Spaces just inside `[` and `]` of a single-line array                                                                                                                                                                                              |
| `array-comma-space-width`           | integer                              | `1`                                                                                                                                                                                                                                             | Spaces after a comma in a single-line array                                                                                                                                                                                                        |
| `inline-table-brace-space-width`    | integer                              | the docs list `1`; a value built from `Default` is `0` ([inline_table_brace_space_width.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/types/inline_table_brace_space_width.rs)) | Spaces just inside `{` and `}` of a single-line inline table                                                                                                                                                                                       |
| `inline-table-comma-space-width`    | integer                              | `1`                                                                                                                                                                                                                                             | Spaces after a comma in a single-line inline table                                                                                                                                                                                                 |
| `table-blank-lines`                 | integer                              | `1`                                                                                                                                                                                                                                             | Blank lines between table blocks. A child table directly after a parent with no keys stays adjacent ([format.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/format.rs#L279-L313))   |
| `group-blank-lines-limit`           | non-zero integer                     | `1`                                                                                                                                                                                                                                             | Maximum blank lines kept between groups of keys. Groups stay separate for sorting ([format.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/format.rs#L80-L104))                      |
| `date-time-delimiter`               | `"T"`, `"space"`, `"preserve"`       | `"T"`                                                                                                                                                                                                                                           | Character between date and time in a datetime ([date_time_delimiter.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/types/date_time_delimiter.rs#L6-L16))                            |

That is 21 rules.

### Ordering options

tombi calls it auto sorting. It does not sort unless a method is given, and the method can come from a comment directive, from `tombi.toml`, or from `x-tombi-*` keys in a JSON Schema, in that priority order ([auto-sorting](https://tombi-toml.github.io/tombi/v1.12.2/docs/formatter/auto-sorting)).
The two settings live under `format.rules` of a `[[schemas]]` entry or of a `schemas[*].overrides[*]` target, and not under the top-level `format` table ([schema.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/schema.rs#L401-L443)).

| Key                          | Type and values                                             | Default           | Effect                                                                                                                                                                                                                          |
| ---------------------------- | ----------------------------------------------------------- | ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `table-keys-order`           | `"ascending"`, `"descending"`, `"schema"`, `"version-sort"` | unset, no sorting | Order of keys in a table. `schema` follows the order of `properties` in the JSON Schema ([lib.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-x-keyword/src/lib.rs#L76-L95)) |
| `array-values-order`         | `"ascending"`, `"descending"`, `"version-sort"`             | unset, no sorting | Order of members in an array. See the note below for supported member types                                                                                                                                                     |
| `array-values-order.enabled` | bool                                                        | `true`            | Global switch for schema-defined array sorting                                                                                                                                                                                  |
| `table-keys-order.enabled`   | bool                                                        | `true`            | Global switch for schema-defined key sorting                                                                                                                                                                                    |

The supported member types are Boolean, Integer, String, OffsetDateTime, LocalDateTime, LocalDate, LocalTime and InlineTable. InlineTable needs `x-tombi-array-values-order-by` ([array_values_order.rs L555](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-formatter/src/editor/rule/array_values_order.rs#L555)).

Two things to flag here.

- `array-values-order` sorts an array of inline tables by a named key, which is close to the planned feature. Its error messages mention array tables, but the rule operates on array values and the inline tables in them ([array_values_order.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-formatter/src/editor/rule/array_values_order.rs#L555-L568)).
  I did not find code that reorders `[[...]]` blocks.
- Out-of-order tables and dotted keys are lint warnings (`tables-out-of-order`, `dotted-keys-out-of-order`), not format options ([lint.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/lint.rs#L36-L81)).

### Array layout without an option

A trailing comma after the last member forces a multiline array and is kept. Without one, tombi folds the array to one line, and expands it again only when `line-width` is set and exceeded ([magic-trailing-comma](https://tombi-toml.github.io/tombi/v1.12.2/docs/formatter/magic-trailing-comma)).
The same rule applies to inline tables in TOML v1.1.0 mode.

tombi has 21 format rules, plus 4 ordering keys.

## 4. Taplo

Options are read from the `[formatting]` table of `taplo.toml`, and can be scoped per file glob through `[[rule]]` entries with `[rule.formatting]` ([file.md](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/site/site/configuration/file.md)).
In JavaScript and VS Code the keys are camelCase ([formatter-options.md](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/site/site/configuration/formatter-options.md#L5-L11)).
Defaults below are from the `Default` impl ([mod.rs](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/crates/taplo/src/formatter/mod.rs#L153-L177)).

| Option                  | Type    | Default                                                                                                                                           | Effect                                                                                                                                                                                                                                                          |
| ----------------------- | ------- | ------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `align_entries`         | bool    | `false`                                                                                                                                           | Aligns `=` across consecutive entries. Entries separated by a header, comment or blank line are not aligned together                                                                                                                                            |
| `align_comments`        | bool    | `true`                                                                                                                                            | Aligns consecutive trailing comments on entries and array items                                                                                                                                                                                                 |
| `align_single_comments` | bool    | `true`                                                                                                                                            | Applies comment alignment when a group has one comment. Only read when `align_comments` is true ([mod.rs](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/crates/taplo/src/formatter/mod.rs#L193-L195))                          |
| `array_trailing_comma`  | bool    | `true`                                                                                                                                            | Adds a trailing comma to the last member of a multiline array                                                                                                                                                                                                   |
| `array_auto_expand`     | bool    | `true`                                                                                                                                            | Expands an array when its line exceeds `column_width`                                                                                                                                                                                                           |
| `array_auto_collapse`   | bool    | `true`                                                                                                                                            | Collapses a multiline array to one line when it fits. Never collapses an array that contains a comment ([mod.rs](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/crates/taplo/src/formatter/mod.rs#L948-L964))                   |
| `compact_arrays`        | bool    | `true`                                                                                                                                            | No spaces just inside `[` and `]` of a single-line array                                                                                                                                                                                                        |
| `compact_inline_tables` | bool    | `false`                                                                                                                                           | No spaces just inside `{` and `}`                                                                                                                                                                                                                               |
| `inline_table_expand`   | bool    | `true`                                                                                                                                            | Lets values inside inline tables, such as arrays, break across lines                                                                                                                                                                                            |
| `compact_entries`       | bool    | `false`                                                                                                                                           | No spaces around `=`                                                                                                                                                                                                                                            |
| `column_width`          | integer | `80`                                                                                                                                              | Width that triggers array expansion. The source calls it best-effort ([mod.rs](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/crates/taplo/src/formatter/mod.rs#L89-L93))                                                       |
| `indent_tables`         | bool    | `false`                                                                                                                                           | Indents a sub-table header under its parent when the tables come in order                                                                                                                                                                                       |
| `indent_entries`        | bool    | `false`                                                                                                                                           | Indents entries under a table header                                                                                                                                                                                                                            |
| `indent_string`         | string  | two spaces ([mod.rs](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/crates/taplo/src/formatter/mod.rs#L171-L171)) | One indentation level. Any string is accepted                                                                                                                                                                                                                   |
| `trailing_newline`      | bool    | `true`                                                                                                                                            | Ends the file with a newline                                                                                                                                                                                                                                    |
| `reorder_keys`          | bool    | `false`                                                                                                                                           | Alphabetically sorts keys in each group of entries not separated by a blank line ([mod.rs](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/crates/taplo/src/formatter/mod.rs#L635-L637))                                         |
| `reorder_arrays`        | bool    | `false`                                                                                                                                           | Alphabetically sorts array values in each group not separated by a blank line. Compares the formatted text of each value ([mod.rs](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/crates/taplo/src/formatter/mod.rs#L981-L983)) |
| `reorder_inline_tables` | bool    | `false`                                                                                                                                           | Sorts inline table key-value pairs by their text ([mod.rs](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/crates/taplo/src/formatter/mod.rs#L879-L885))                                                                         |
| `allowed_blank_lines`   | integer | `2`                                                                                                                                               | Maximum consecutive blank lines kept                                                                                                                                                                                                                            |
| `crlf`                  | bool    | `false`                                                                                                                                           | Uses CRLF line endings                                                                                                                                                                                                                                          |

Taplo has 20 options. The docs table lists 19 and omits `align_single_comments`, which is in the source and has a default ([mod.rs](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/crates/taplo/src/formatter/mod.rs#L57-L59)).
The docs table also renders the `indent_string` default in a way that reads as one space, while the source default is two spaces.

Taplo does not reorder tables or arrays of tables. `reorder_keys` sorts entries inside a table only, and table headers are emitted in source order ([mod.rs](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/crates/taplo/src/formatter/mod.rs#L488-L527)).

## 5. Prettier

Prettier core has no TOML support. The [languages page](https://prettier.io/docs/languages) does not list TOML, and the [plugins page](https://prettier.io/docs/plugins) lists `prettier-plugin-toml` by `@JounQin` and `@so1ve` as a community plugin.

The npm registry has two relevant packages.

| Package                 | Version                     | What it does                                                                                                                                                                                                                                                   |
| ----------------------- | --------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `prettier-plugin-toml`  | 4.1.0, published 2026-10-19 | The package named in the Prettier docs. It is a thin wrapper that calls tombi through `tombit` ^0.1.3 and prints the result unchanged ([index.ts](https://github.com/un-ts/prettier/blob/c382200f479ac6a26000928d8ae519d198e6e4a9/packages/toml/src/index.ts)) |
| `prettier-plugin-taplo` | 0.1.0, published 2023-11-27 | A separate package by `so1ve` that wraps `@taplo/lib` 0.4.0-alpha.2. It is not the package the Prettier docs name and was not inspected further                                                                                                                |

The names `prettier-plugin-toml-full` and `@toml-lang/prettier-plugin-toml` do not exist on the registry.

### Core Prettier options the plugin honours

The plugin maps these five core options to tombi rules ([config.ts](https://github.com/un-ts/prettier/blob/c382200f479ac6a26000928d8ae519d198e6e4a9/packages/toml/src/config.ts#L31-L44)).

| Prettier option  | Default in Prettier 3.10.3 | Mapped to                                                                                  |
| ---------------- | -------------------------- | ------------------------------------------------------------------------------------------ |
| `printWidth`     | `80`                       | `line-width`                                                                               |
| `tabWidth`       | `2`                        | `indent-width`                                                                             |
| `useTabs`        | `false`                    | `indent-style`, `tab` or `space`                                                           |
| `singleQuote`    | `false`                    | `string-quote-style`, `single` or `double`, when `stringQuoteStyle` is not set             |
| `bracketSpacing` | `true`                     | `inline-table-brace-space-width`, `1` or `0`, when `inlineTableBraceSpaceWidth` is not set |

Defaults are from the [options page](https://prettier.io/docs/options).

- `endOfLine` (default `"lf"`) is applied by Prettier itself after the plugin returns text ([README.md](https://github.com/un-ts/prettier/blob/c382200f479ac6a26000928d8ae519d198e6e4a9/packages/toml/README.md#L109-L109)).
- The core options are always resolved, so a `line-width` in `tombi.toml` has no effect under this plugin and `printWidth` always wins ([README.md](https://github.com/un-ts/prettier/blob/c382200f479ac6a26000928d8ae519d198e6e4a9/packages/toml/README.md#L77-L83)). With no configuration, Prettier formats TOML to 80 columns while tombi's CLI has no width limit.

### Plugin-specific options

These are declared with `category: 'toml'` ([options.ts](https://github.com/un-ts/prettier/blob/c382200f479ac6a26000928d8ae519d198e6e4a9/packages/toml/src/options.ts)).
None has a default in the plugin. An unset option lets the discovered `tombi.toml` or tombi's own default decide.

| Option                         | Type                                       | Maps to tombi rule                  |
| ------------------------------ | ------------------------------------------ | ----------------------------------- |
| `tomlVersion`                  | `"v1.0.0"`, `"v1.1.0"`, `"v1.1.0-preview"` | `toml-version`                      |
| `arrayBracketSpaceWidth`       | int 0 to 255                               | `array-bracket-space-width`         |
| `arrayCommaSpaceWidth`         | int 0 to 255                               | `array-comma-space-width`           |
| `commentStyle`                 | `"normalize"`, `"preserve"`                | `comment-style`                     |
| `dateTimeDelimiter`            | `"T"`, `"space"`, `"preserve"`             | `date-time-delimiter`               |
| `groupBlankLinesLimit`         | int 1 to 255                               | `group-blank-lines-limit`           |
| `indentSubTables`              | bool                                       | `indent-sub-tables`                 |
| `indentTableKeyValuePairs`     | bool                                       | `indent-table-key-value-pairs`      |
| `inlineTableBraceSpaceWidth`   | int 0 to 255                               | `inline-table-brace-space-width`    |
| `inlineTableCommaSpaceWidth`   | int 0 to 255                               | `inline-table-comma-space-width`    |
| `keyValueEqualsSignAlignment`  | bool                                       | `key-value-equals-sign-alignment`   |
| `keyQuoteStyle`                | `"double"`, `"single"`, `"preserve"`       | `key-quote-style`                   |
| `stringQuoteStyle`             | `"double"`, `"single"`, `"preserve"`       | `string-quote-style`                |
| `trailingCommentAlignment`     | bool                                       | `trailing-comment-alignment`        |
| `keyValueEqualsSignSpaceWidth` | int 0 to 255                               | `key-value-equals-sign-space-width` |
| `tableBlankLines`              | int 0 to 255                               | `table-blank-lines`                 |
| `trailingCommentSpaceWidth`    | int 0 to 255                               | `trailing-comment-space-width`      |

That is 17 plugin options.

Two tombi format rules are not exposed as plugin options, `indent-multiline-strings` and `line-ending`. A discovered `tombi.toml` can still supply them, because the plugin only overrides the rules it receives.

The plugin always passes `schema: { enabled: false }` ([config.ts L81-92](https://github.com/un-ts/prettier/blob/c382200f479ac6a26000928d8ae519d198e6e4a9/packages/toml/src/config.ts#L81-L92)), so schema-driven sorting and `x-tombi-*` keys never run.
It exposes no ordering option. Per-file `[[overrides]]` in a discovered `tombi.toml` are still applied by tombi after the Prettier options ([README L66-75](https://github.com/un-ts/prettier/blob/c382200f479ac6a26000928d8ae519d198e6e4a9/packages/toml/README.md#L66-L75)).

The plugin honours 5 core options and exposes 17 of its own.

## 6. EditorConfig

EditorConfig is a file format and a set of property names, not a formatter. A tool that reads it maps properties to its own settings.

An `.editorconfig` file is INI with filepath globs as section names. Files are read top to bottom and the closest match wins. `root = true` stops the search in parent directories. Property names and values are case-insensitive. A value of `unset` removes an earlier setting ([editorconfig.org](https://editorconfig.org/)).

The wiki page that lists properties opens by pointing readers to the [latest specification](https://editorconfig-specification.readthedocs.io/) and says properties are now called declarations. The property list below is from the wiki page as requested.

| Property                   | Type and values                                        | Default                             | Controls                                                                                                      |
| -------------------------- | ------------------------------------------------------ | ----------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `indent_style`             | `tab` or `space`                                       | unset, editor default               | Indentation character                                                                                         |
| `indent_size`              | positive integer or `tab`                              | unset, editor default               | Spaces per indentation level. `tab` takes the value of `tab_width`                                            |
| `tab_width`                | positive integer                                       | `indent_size` when that is a number | Width of one tab character                                                                                    |
| `end_of_line`              | `lf`, `crlf`, `cr`                                     | unset, editor default               | Line ending                                                                                                   |
| `charset`                  | `latin1`, `utf-8`, `utf-16be`, `utf-16le`, `utf-8-bom` | unset, editor default               | File encoding                                                                                                 |
| `trim_trailing_whitespace` | `true`, `false`                                        | unset, editor default               | Whether to strip whitespace at the end of lines                                                               |
| `insert_final_newline`     | `true`, `false`                                        | unset, editor default               | Whether the file ends with a newline                                                                          |
| `max_line_length`          | positive integer or `unset`                            | unset                               | Hard wrap column. The wiki lists Emacs, Vim, Neovim, Atom, JetBrains IDEs, Kakoune and Prettier as supporters |
| `root`                     | `true` or `false`, outside any section                 | `false`                             | Stops the search for further `.editorconfig` files                                                            |

Source: [EditorConfig-Properties wiki](https://github.com/editorconfig/editorconfig/wiki/EditorConfig-Properties).

A TOML formatter could honour these properties.

| Property                   | How a TOML formatter could use it                                                                                        |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `indent_style`             | Choose tabs or spaces for indented sub-tables, entries and continuation lines                                            |
| `indent_size`              | Width of one indentation level                                                                                           |
| `tab_width`                | Used only when `indent_size = tab`                                                                                       |
| `end_of_line`              | Output line ending. TOML accepts LF and CRLF. A bare CR is not a TOML newline, so `cr` cannot be honoured                |
| `insert_final_newline`     | Add or remove the final newline. Every formatter here adds one by default, and only Taplo has an option to turn that off |
| `trim_trailing_whitespace` | Formatters do this already for whitespace outside strings. Whitespace inside multiline strings must be left alone        |
| `max_line_length`          | Map to the line width setting. It is a hard limit in editors and a soft target in Prettier                               |
| `root`                     | Stop the upward search for `.editorconfig` files                                                                         |

`charset` has no formatting meaning for a TOML file, because TOML is UTF-8.

### Which of the other five sources read EditorConfig

| Source             | Reads `.editorconfig` | Properties applied                                                                                                                                                                 |
| ------------------ | --------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| toml-sort          | No evidence found     | None                                                                                                                                                                               |
| toml-fmt (tox-dev) | No evidence found     | None                                                                                                                                                                               |
| tombi              | No evidence found     | None                                                                                                                                                                               |
| Taplo              | No evidence found     | None                                                                                                                                                                               |
| Prettier           | Yes                   | `indent_style`, `indent_size`, `tab_width`, `end_of_line`, `max_line_length`. `charset`, `insert_final_newline` and `trim_trailing_whitespace` match what Prettier does regardless |

Prettier parses `.editorconfig` and lets `.prettierrc` override it, and stops searching at the project root rather than at `root = true` ([configuration#editorconfig](https://prettier.io/docs/configuration#editorconfig)).

"No evidence found" means that a GitHub code search for `editorconfig` returned no path in that repository, and that a check of the file tree for a file or directory with that name returned nothing.
For tombi I also checked every crate's `Cargo.toml` for an editorconfig dependency. The searches were run on 2026-12-23. I did not check dependency manifests for an editorconfig library under an unexpected name, and I did not clone the repositories, so such a dependency would not have shown up. None of these tools documents EditorConfig support.

## 7. Cross-tool comparison

### Shared concepts

| Concept                                 | toml-sort                | toml-fmt                                    | tombi                          | Taplo                           | Prettier plugin                 |
| --------------------------------------- | ------------------------ | ------------------------------------------- | ------------------------------ | ------------------------------- | ------------------------------- |
| Indentation style                       | fixed spaces             | fixed spaces                                | `indent-style`                 | `indent_string`                 | `useTabs`                       |
| Indentation width                       | only for arrays          | `indent`                                    | `indent-width`                 | `indent_string`                 | `tabWidth`                      |
| Line width                              | none                     | `column_width` 120                          | `line-width` unset             | `column_width` 80               | `printWidth` 80                 |
| Trailing comma keeps an array multiline | opt-in, adds one         | always added                                | source comma is kept           | always added                    | same as tombi                   |
| Spaces before a trailing comment        | 1                        | fixed at 2                                  | 2                              | one space, then aligned         | same as tombi                   |
| Blank lines between tables              | not controlled           | `separate_root_table`, one blank line       | `table-blank-lines` 1          | `allowed_blank_lines` 2 at most | same as tombi                   |
| Align `=`                               | none                     | none                                        | opt-in                         | opt-in                          | opt-in                          |
| Sort keys                               | opt-in                   | fixed by schema                             | opt-in by schema or directive  | opt-in                          | disabled                        |
| Line endings                            | LF, plus a final newline | LF, or the input ending when writing a file | `auto` in source, `lf` in docs | LF or CRLF                      | `endOfLine` from Prettier, `lf` |

### Different defaults for the same idea

- Line width is 80 in Taplo and Prettier, 120 in toml-fmt, and unlimited in tombi's own CLI.
- Trailing commas are added by default in toml-fmt and Taplo, kept only when present in tombi, and off by default in toml-sort.
- Key sorting is on by default only for tables and arrays of tables in toml-sort, and in tombi only where a schema says so. Every other tool leaves key order alone unless asked.
- Indentation of sub-tables is off by default in tombi and Taplo and is not available elsewhere.

### Key and table order

- toml-sort sorts tables and arrays of tables by header name by default, and keys only when asked. `--sort-first` and the per-table overrides give finer control.
- toml-fmt applies a fixed order derived from the tox or pyproject schema. Users can pin environments but cannot choose an arbitrary order.
- tombi sorts keys only where a schema, directive or config names an order, and offers alphabetical, reverse, schema and version ordering.
- Taplo sorts keys alphabetically within blank-line separated groups when `reorder_keys` is on.
- The Prettier plugin never sorts, because it disables tombi's schema lookup and exposes no ordering option.
- No source other than toml-sort reorders tables, and none sorts the elements of an array of tables.

### Dotted keys, table collapse and expansion

- toml-fmt is the only source with a collapse and expand model. It has a global `table_format` default and two name lists, `collapse_tables` and `expand_tables`. Collapse folds a sub-table into dotted keys in its parent, and also folds an array of tables into an array of inline tables. The decision is per named table with no depth number, and it applies only to a fixed set of parent tables.
- tombi keeps the source form and warns through lint when dotted keys are out of order.
- Taplo keeps the source form of every table and dotted key.
- toml-sort parses and re-emits the document through `tomlrt` and has no collapse or expand option.
- The Prettier plugin inherits tombi's behaviour.

### Inline tables

- Taplo can expand values inside inline tables, and can compact or pad the braces.
- tombi controls brace and comma spacing, and folds inline tables to one line unless a trailing comma is present in TOML v1.1.0 mode.
- toml-sort can sort inline table keys.
- toml-fmt reorders keys in inline tables according to its schema rules, and creates inline tables when it collapses an array of tables.

### Arrays of tables

- toml-sort orders arrays of tables among the other tables by header name and key-sorts each element. It keeps the order of the elements.
- toml-fmt orders `[env.NAME]` tables by name with pins, and may fold `[[name.sub]]` into an array of inline tables.
- tombi sorts the members of an array of inline tables when a schema names the sort key. I found no sorting of `[[...]]` blocks.
- Taplo and the Prettier plugin do not reorder arrays of tables.

### Comments

- toml-sort is the only source that can drop comments, by category.
- tombi has `comment-style` to normalise or preserve comment text, and can align trailing comments.
- Taplo can align trailing comments, and never collapses an array that holds a comment.
- toml-fmt moves comments with the item they are attached to, and treats a commented-out key as a sortable disabled key.
- The Prettier plugin inherits tombi's comment handling.

### Line endings

- Taplo and tombi expose a line-ending setting. The Prettier plugin inherits `endOfLine` from Prettier.
- toml-fmt writes LF and restores the detected input ending only when the Python CLI writes a file.
- toml-sort always writes LF.

## 8. Relevance to the planned extras

### Depth-limited table collapse

| Source          | Existing support                                                                                           |
| --------------- | ---------------------------------------------------------------------------------------------------------- |
| toml-sort       | None                                                                                                       |
| toml-fmt        | Collapse and expand by table name, with nearest-ancestor resolution and a global default. No depth setting |
| tombi           | None                                                                                                       |
| Taplo           | None                                                                                                       |
| Prettier plugin | None                                                                                                       |
| EditorConfig    | Not applicable                                                                                             |

No source has a numeric depth limit. toml-fmt comes closest and is the best reference for the edge cases a depth rule has to handle. These are repeated parent headers, empty tables, arrays of tables, tables whose keys are all commented out, and where the header's comments go after the fold.
A depth setting could reuse toml-fmt's resolution idea, where a table collapses when its depth is within the limit and the two name lists still override at named tables.
Two design points need a decision before implementation. One is whether an array of tables at a collapsible depth becomes an array of inline tables, as toml-fmt does, or is always left alone. The other is whether collapse respects the line width, which toml-fmt does through `column_width`.

### Sorting arrays of tables by the first key

| Source          | Existing support                                                                                                                                                                            |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| toml-sort       | Orders arrays of tables among tables by header name only. Elements keep their order                                                                                                         |
| toml-fmt        | Orders `[env.NAME]` tables by name with pins. Does not sort elements within one array of tables by content                                                                                  |
| tombi           | Sorts an array of inline tables by a schema-named key through `array-values-order` and `x-tombi-array-values-order-by`. Not available without a schema, and not applied to `[[...]]` blocks |
| Taplo           | `reorder_arrays` sorts array values by their formatted text. It would order inline tables in an array this way, and does not reorder `[[...]]` blocks                                       |
| Prettier plugin | None                                                                                                                                                                                        |
| EditorConfig    | Not applicable                                                                                                                                                                              |

No source sorts `[[array-of-tables]]` elements by the value of their first key. The closest features are tombi's schema-driven sort of inline-table arrays by a named key, and Taplo's text sort of array values.
Sorting by the first key as written needs a rule for elements whose first keys differ, because alphabetical order then depends on key names as well as values. A stable sort that treats a missing or non-comparable key as equal to every other would keep such elements in source order.

## 9. Sources

- toml-sort at commit `bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16`
  - [toml_sort/cli.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/cli.py)
  - [toml_sort/tomlsort.py](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/toml_sort/tomlsort.py)
  - [README.md](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/README.md)
  - [pyproject.toml](https://github.com/pappasam/toml-sort/blob/bb0722c5b9b3f8ca3a7398bb3dcb9b7c26163c16/pyproject.toml)
- toml-fmt at commit `dd04e39864fdadde98519e55c78323ed7cde5a77`
  - [README.md](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/README.md)
  - [toml-fmt-common/src/toml_fmt_common/**init**.py](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/toml-fmt-common/src/toml_fmt_common/__init__.py#L721-783)
  - [tox-toml-fmt/docs/configuration.rst](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/tox-toml-fmt/docs/configuration.rst)
  - [tox-toml-fmt/docs/formatting.rst](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/tox-toml-fmt/docs/formatting.rst)
  - [tox-toml-fmt/rust/src/main.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/tox-toml-fmt/rust/src/main.rs)
  - [tox-toml-fmt/src/tox_toml_fmt/**main**.py](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/tox-toml-fmt/src/tox_toml_fmt/__main__.py)
  - [common/src/shape.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/shape.rs)
  - [common/src/nesting.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/nesting.rs)
  - [common/src/group.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/group.rs)
  - [common/src/disabled.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/common/src/disabled.rs)
  - [tox-rules/src/lib.rs](https://github.com/tox-dev/toml-fmt/blob/dd04e39864fdadde98519e55c78323ed7cde5a77/tox-rules/src/lib.rs)
- tombi at HEAD `28179b6f925ca10b16cd44b5922e5fab23fbd79c` and tag v1.12.2
  - [configuration](https://tombi-toml.github.io/tombi/v1.12.2/docs/configuration)
  - [formatter](https://tombi-toml.github.io/tombi/v1.12.2/docs/formatter/)
  - [auto-sorting](https://tombi-toml.github.io/tombi/v1.12.2/docs/formatter/auto-sorting)
  - [magic-trailing-comma](https://tombi-toml.github.io/tombi/v1.12.2/docs/formatter/magic-trailing-comma)
  - [crates/tombi-config/src/format.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/format.rs)
  - [crates/tombi-config/src/schema.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/schema.rs)
  - [crates/tombi-config/src/lint.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-config/src/lint.rs)
  - [crates/tombi-x-keyword/src/lib.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-x-keyword/src/lib.rs)
  - [crates/tombi-formatter/src/editor/rule/array_values_order.rs](https://github.com/tombi-toml/tombi/blob/28179b6f925ca10b16cd44b5922e5fab23fbd79c/crates/tombi-formatter/src/editor/rule/array_values_order.rs)
- Taplo at commit `08f343be02ce1b20296470396a42f0fa47820449`
  - [formatter-options.md](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/site/site/configuration/formatter-options.md)
  - [crates/taplo/src/formatter/mod.rs](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/crates/taplo/src/formatter/mod.rs)
  - [site/site/configuration/file.md](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/site/site/configuration/file.md)
  - [published options page](https://taplo.tamasfe.dev/configuration/formatter-options.html)
- Prettier 3.10.3 docs
  - [languages](https://prettier.io/docs/languages)
  - [plugins](https://prettier.io/docs/plugins)
  - [options](https://prettier.io/docs/options)
  - [configuration](https://prettier.io/docs/configuration)
- prettier-plugin-toml 4.1.0 at commit `c382200f479ac6a26000928d8ae519d198e6e4a9`
  - [npm](https://www.npmjs.com/package/prettier-plugin-toml/v/4.1.0)
  - [src/config.ts](https://github.com/un-ts/prettier/blob/c382200f479ac6a26000928d8ae519d198e6e4a9/packages/toml/src/config.ts)
  - [src/options.ts](https://github.com/un-ts/prettier/blob/c382200f479ac6a26000928d8ae519d198e6e4a9/packages/toml/src/options.ts)
  - [src/index.ts](https://github.com/un-ts/prettier/blob/c382200f479ac6a26000928d8ae519d198e6e4a9/packages/toml/src/index.ts)
  - [README.md](https://github.com/un-ts/prettier/blob/c382200f479ac6a26000928d8ae519d198e6e4a9/packages/toml/README.md)
- EditorConfig
  - [editorconfig.org](https://editorconfig.org/)
  - [EditorConfig-Properties wiki](https://github.com/editorconfig/editorconfig/wiki/EditorConfig-Properties)
  - [latest specification](https://editorconfig-specification.readthedocs.io/)
