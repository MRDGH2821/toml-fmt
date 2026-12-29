# Add `init` for a commented-out starter config and fail fast on bare TTY

Status: accepted

`toml-fmt init` writes a complete, commented-out starter configuration to
`.config/toml-fmt.toml` by default. Every key accepted by strict config
parsing is present with its documented default, except `expand.table_depth`
and `collapse.table_depth`, which are shown as commented example values
because their defaults are unset. A commented Array-of-Tables Sort Rule
example and commented `[override."..."]` examples are included.
Commenting out every key means running `init` never overrides existing
`.editorconfig` or XDG user settings until the user enables a key.

The default target is the project-level `.config/toml-fmt.toml` path, and
missing parent directories are created automatically. Without `--force`, an
existing target file is never overwritten and exits `3`
(`EXIT_IO_OR_PARSE`). Writes go through `atomic::write_file_atomically`, which
now also supports creating a new target file. `-o` / `--output <PATH>` writes
elsewhere, and `-o -` prints the template to stdout without touching disk.
When the default target is written while a sibling `toml-fmt.toml` exists in
the current directory, `init` still writes `.config/toml-fmt.toml` and warns
on stderr that `.config/toml-fmt.toml` takes precedence in project config
discovery.

`init` is mounted as a `usage-rs` subcommand alongside `completion`, reusing
the strict `args_conflicts_with_subcommands = true` setting so formatting,
mode, and `--config` flags fail with exit `2` instead of being silently
ignored. Literal files named `init` remain formattable via `./init` and
`-- init`. The starter config still omits `#:schema`. It was originally deferred while
the published schema URL depended on #21 and GitHub Pages deployment; the
schema is now committed at `docs/public/schema.json` and documented in the
Configuration reference.

Invoking `toml-fmt` with no positional paths from an interactive terminal now
prints a concise usage hint pointing to `toml-fmt --help` and `toml-fmt init`
and exits `2` (`EXIT_USAGE`) instead of silently waiting for EOF. Piped stdin,
empty non-TTY stdin, and explicit `-` remain unchanged and keep writing
formatted output to stdout, preserving
[ADR 0002](./0002-stdout-by-default.md).
