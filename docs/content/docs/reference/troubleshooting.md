---
description: Symptom-to-fix guide for toml-fmt exit codes, TOML v1.0.0 validation errors, config rejections, directive errors, and flag parsing issues.
title: Troubleshooting
---

## Exit code 1 under `--check` or `--diff`

**Symptom:** `toml-fmt --check` exits `1` and prints
`toml-fmt: <path>: would reformat` on stderr.

**Fix:** Run `toml-fmt --diff <path>` to inspect the exact formatting change,
then apply it with `toml-fmt -i <path>`.

## Exit code 2: `cannot use --in-place with stdin`

**Symptom:** Passing `-i` / `--in-place` with `-` or with no file arguments
fails with exit code `2`.

**Fix:** Provide one or more file or directory paths when using `-i`, or omit
`-i` to write formatted TOML to stdout.

## Exit code 2: invalid width/length or obsolete flag

**Symptom:** `--indent-size 0`, `--tab-width 0`, `--max-line-length 0`, or
obsolete `--indent-width` / `--line-width` fails with exit code `2`:

- `--tab-width 0`: `expected a positive integer, got 0`
- `--indent-size 0`: `expected a positive integer or "tab", got "0"`
- `--max-line-length 0`: `expected a positive integer or "off", got "0"`
- `--indent-width` / `--line-width`: unknown flag error

**Fix:** Pass an integer `>= 1` (and replace obsolete flags with the
`.editorconfig`-matching names). Only `table_blank_lines`,
`allowed_blank_lines`, `expand.table_depth`, and `collapse.table_depth` accept
`0`.

## Exit code 3: unexpected behavior with boolean flags

**Symptom:** You ran `toml-fmt --sort-keys false config.toml` and `toml-fmt`
reported a file-not-found error for `false`.

**Fix:** Value-taking boolean flags require `=` for an explicit value:

```sh
toml-fmt --sort-keys=false config.toml
```

Omitting `=<BOOL>` on these flags sets the flag to `true` and treats the next
argument as a path. Presence-only switches such as `--check` or `--in-place`
cannot be disabled with `=false`.

## Exit code 3: ``unknown field `indent_width` `` or `` `line_width` ``

**Symptom:** Putting obsolete `indent_width` or `line_width` in a project config
(`toml-fmt.toml` or `.config/toml-fmt.toml`) fails with exit code `3` and an
`invalid TOML config` diagnostic naming the unknown field.

**Fix:** Replace them with the 1:1 `.editorconfig` keys: `indent_size`
(positive integer or `"tab"`), `tab_width` (positive integer), and
`max_line_length` (positive integer or `"off"`).

## Exit code 3: `invalid TOML config` with an unknown field, wrong type, or invalid enum value

**Symptom:** `toml-fmt` fails with exit code `3` and prints `invalid TOML
config` followed by a diagnostic for a key in `toml-fmt.toml`,
`.config/toml-fmt.toml`, your XDG config, or an explicit `--config` file.

**Fix:** Check spelling and types against the
[Configuration reference](/toml-fmt/reference/configuration/). Config parsing
is strict and rejects unknown keys. Use `--config <PATH>` to bypass XDG and
project config files while isolating the issue.

Out-of-range values and invalid key paths also exit `3`, but report key-specific
messages such as `invalid value for 'tab_width'` instead of the `invalid TOML
config` prefix.

## Exit code 3: TOML v1.0.0 validation error

**Symptom:** With `--toml-version v1.0.0` (or `toml_version = "v1.0.0"`),
formatting fails with one of these messages:

- `multiline inline tables are not allowed in TOML v1.0.0`
- `trailing commas in inline tables are not allowed in TOML v1.0.0`
- `escape sequence \e is not allowed in TOML v1.0.0`
- `escape sequence \xHH is not allowed in TOML v1.0.0`
- `times without seconds are not allowed in TOML v1.0.0`

**Fix:** Either update the input to valid TOML v1.0.0 syntax or switch to the
default `--toml-version v1.1.0`.

## Exit code 3: Comment Directive errors

**Symptom:** One of these errors appears:

- `empty comment directive '# toml-fmt:'`
  — Add at least one `key = value` pair or remove the line.
- `invalid directive syntax` / `unknown directive key`
  — Format the body as a TOML inline table without outer braces (for example,
  `# toml-fmt: quote.keys = "remove", sort.method = "version_sort"`). Check
  supported keys in the
  [Comment Directives reference](/toml-fmt/reference/comment-directives/).

## `quote.style = "single"` kept double quotes

**Symptom:** Some string values stayed double-quoted after setting
`quote.style = "single"`.

**Fix:** This is intentional when single quotes cannot represent the exact value.
`toml-fmt` keeps basic quotes for single-line strings containing `'` or a
control character. Multiline basic strings stay basic when they contain `'''`,
end in `'`, contain a control character other than `\n`, or have a line-ending
backslash in the source representation.
