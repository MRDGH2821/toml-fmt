# Migrate CLI parser from `clap` 4 to `usage-rs` 7.x

Status: accepted

`toml-fmt` replaces `clap` (`4.6.10`) with `usage-rs` (`7.8.0`, `features = ["completions"]`) for CLI parsing, self-contained shell completions, and Usage spec export.

## Context

The initial offline evaluation (`.agents/research/usage-rs-migration-eval.md`) leaned toward keeping `clap` 4 because raw `usage-rs` crate internals could not be verified without network access (completion runtime dependency, binary size, `Option<bool>` semantics, quoted-comma preservation, exit-code-`2` formatting, and optional subcommand disambiguation).

A throwaway spike against `usage-rs` 7.8.0 answered those questions directly:

- `clap` and its 17 transitive packages were removed cleanly, shrinking `Cargo.lock` from `288` to `184` lines.
- Release binary size dropped from `2,263,256` bytes (`clap 4.6.10`) to `2,030,544` bytes in the spike (`-10.3%`), and `2,132,312` bytes (`-5.8%`) after mounting the `completion` subcommand.
- Generated completion scripts call `toml-fmt __complete_word__` directly with zero runtime dependency on the external `usage` CLI binary.
- All existing integration tests passed (with whitespace normalization for 80-column help wrapping).

## Decision

1. Derive `usage_rs::Cli` and `usage_rs::ValueEnum` with explicit strict settings:
   - `unknown_flags = "error"` (because `usage-rs` defaults to treating unknown flags as values),
   - `args_override_self = false` (reject duplicate scalar flags instead of last-one-wins),
   - `args_conflicts_with_subcommands = true` (reject combining formatting, mode, or `--config` flags with subcommands),
   - `completion` (enables the `__complete_word__` runtime endpoint).
2. Keep `require_equals` + `default_missing = "true"` on all `Option<bool>` flags, `conflicts("--check", "--diff")` on `-i` / `--in-place`, and `var` (no auto comma-splitting) on `--expand-tables` and `--collapse-tables` so `split_unquoted_commas()` keeps quoted TOML keys containing commas intact.
3. Pass full `argv` (including `argv[0]`) to `Cli::try_parse_from`, route `__complete_word__` and help/version flags through `Cli::parse()` (exit `0`), and render parse/usage failures via `usage_rs::render_failure_plain` with the `toml-fmt:` stderr prefix (respecting color detection) and exit code `2` (`EXIT_USAGE`).
4. Mount `usage_rs::completion::Completion` as an optional `#[usage(subcommand)]` variant (`Commands::Completion`), leaving room for future subcommands (`Commands::Init` was later added in [ADR 0003](./0003-init-and-bare-tty.md)). Dispatch via `Completion::run_split` so scripts write strictly to stdout, `--install` reports write strictly to stderr, and install/IO/foreign-file failures exit `3`.
5. Commit `docs/public/toml-fmt.usage.kdl` and guard it with unit tests in `src/main.rs`:
   - `usage_spec_matches_committed_kdl` fails `cargo test --locked` on drift and regenerates the file when `UPDATE_USAGE_SPEC=1` is set.
   - `cli_reference_covers_all_visible_flags_and_choices` verifies that every visible flag, short flag, subcommand, and `ValueEnum`/arg choice in `Cli::spec()` appears in the hand-curated `docs/content/docs/reference/cli.md`.

## Trade-offs

- **API churn:** `usage-rs` moves quickly within `7.x` (and outside `jdx`, adoption is still young). Keeping all `usage-rs` attributes confined to `src/main.rs` and pinning `Cargo.lock` contains upgrade effort.
- **Version bumps:** Because `docs/public/toml-fmt.usage.kdl` embeds `version`, bumping `Cargo.toml` requires regenerating the spec (`UPDATE_USAGE_SPEC=1 cargo test`).
- **Subcommand word disambiguation:** Mounting subcommands causes bare `completion` and `init` (and the built-in `help` subcommand word) to be matched when no positional file has been parsed yet. Literal files named `completion`, `init`, or `help` are formatted with `./name` or `-- name` (for example, `./completion`, `-- completion`, `./init`, `-- init`, `./help`, or `-- help`).
- **Generated CLI docs and man page:** External `usage` CLI generation of `man/toml-fmt.1` (bundled into release archives via `.anodizer.yaml` `defaults.archives.manpages.copy`) and `docs/content/docs/reference/cli-generated.md` (committed alongside the hand-curated `cli.md`) is handled by the `gen-cli-docs` `mise` task and freshness-checked by `check-cli-docs` in `mise run check` (see #24).
