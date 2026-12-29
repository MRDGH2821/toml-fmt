---
description: Build toml-fmt from source, format your first TOML file on stdout, preview diffs, rewrite in place, and add a project config file.
title: Getting Started
---

In this tutorial, you will build `toml-fmt` from this repository, format a
sample TOML file safely on stdout, preview changes with `--diff`, rewrite the
file atomically, and save a reusable `.config/toml-fmt.toml`.

## Prerequisites

- Rust toolchain supporting edition `2024` (`cargo` and `rustc`)
- Git (if cloning from source)

## 1. Install from source

Clone the repository and install the binary into Cargo's bin directory:

```sh
git clone https://github.com/MRDGH2821/toml-fmt.git
cd toml-fmt
cargo install --path .
```

Verify the binary is on your `PATH`:

```sh
toml-fmt --version
```

You should see `toml-fmt 0.1.2`.

## 2. Create a sample file

Create `sample.toml` with inconsistent spacing and a nested table header:

```toml
# Service settings
title="demo"


[server.tls]
enabled =   true
ports = [80, 443]
```

## 3. Format to stdout

Run `toml-fmt` with the file path:

```sh
toml-fmt sample.toml
```

`toml-fmt` writes the formatted TOML to stdout and leaves `sample.toml`
unchanged on disk. Your terminal prints the cleaned output with excess blank
lines collapsed. Spacing around `=` is preserved by default; enable
`align_entries` if you want it aligned.

## 4. Preview changes with `--diff`

Check what would change without rewriting the file:

```sh
toml-fmt --diff sample.toml
```

`toml-fmt` prints a unified diff to stdout and exits with code `1` because
the file needs formatting.

## 5. Rewrite atomically in place

Apply the formatting changes to disk:

```sh
toml-fmt -i sample.toml
```

Re-run `--check` to verify the file is now formatted:

```sh
toml-fmt --check sample.toml
```

`--check` produces no output and exits with code `0`.

## 6. Add a project config file

Create `.config/toml-fmt.toml` to keep team formatting rules in one place:

```toml
indent_size = 2
max_line_length = 80
sort_keys = true

[collapse]
table_depth = 1
```

Now run `toml-fmt --diff sample.toml` again. Because `collapse.table_depth = 1`,
`[server.tls]` collapses into dotted keys under `[server]`, and `sort_keys`
sorts keys within each table.

## Next steps

- Learn how config layers interact in
  [Configuration guide](/toml-fmt/guides/configuration/).
- Reshape nested tables in
  [Table Reshaping](/toml-fmt/guides/table-reshaping/).
- Look up every flag in the [CLI reference](/toml-fmt/reference/cli/).
