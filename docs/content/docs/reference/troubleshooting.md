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

## Exit code 2: `expected a positive integer, got 0`

**Symptom:** `--indent-width 0` or `--line-width 0` fails with exit code `2`.

**Fix:** Pass an integer `>= 1`. Only `table_blank_lines`,
`allowed_blank_lines`, and `table_depth` accept `0`.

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

## Exit code 3: `unknown field 'trim_trailing_whitespace'`

**Symptom:** Putting `trim_trailing_whitespace = true` in a project config
(`toml-fmt.toml` or `.config/toml-fmt.toml`) fails with exit code `3` and an
`invalid TOML config` diagnostic naming the unknown field.

**Fix:** Remove it from `toml-fmt.toml` or `.config/toml-fmt.toml` and set it in
`.editorconfig` instead:

```ini
[*.toml]
trim_trailing_whitespace = true
```

To suppress trimming for a particular file without changing `.editorconfig`,
use document-level `# toml-fmt: disable-file = ["trim_trailing_whitespace"]`.

## Exit code 3: `invalid TOML config` with an unknown field, wrong type, or invalid enum value

**Symptom:** `toml-fmt` fails with exit code `3` and prints `invalid TOML
config` followed by a diagnostic for a key in `toml-fmt.toml`,
`.config/toml-fmt.toml`, your XDG config, or an explicit `--config` file.

**Fix:** Check spelling and types against the
[Configuration reference](/toml-fmt/reference/configuration/). Config parsing
is strict and rejects unknown keys. Use `--config <PATH>` to bypass XDG and
project config files while isolating the issue.

Out-of-range values and invalid key paths also exit `3`, but report key-specific
messages such as `invalid value for 'indent_width'` instead of the `invalid TOML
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
  `# toml-fmt: quote.keys = "remove", sort_method = "version_sort"`). Check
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
