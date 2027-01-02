# toml-fmt

[![Copier](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/copier-org/copier/refs/heads/master/img/badge/black-badge.json)](https://github.com/copier-org/copier)

A general-purpose Rust TOML formatter CLI targeting **TOML v1.1.0** by default,
built on `toml_edit` for comment-preserving structural edits.

## Install

- **With [mise](https://mise.jdx.dev/):**

```sh
mise use -g packslip:MRDGH2821/toml-fmt  # verifies packslip signature
# or: mise use -g github:MRDGH2821/toml-fmt
```

- **Prebuilt binary:** download the archive for your OS/architecture (Linux,
  macOS, or Windows; `x86_64` or `aarch64`) from
  [GitHub Releases](https://github.com/MRDGH2821/toml-fmt/releases) and place
  `toml-fmt` on your `PATH`. Releases include a signed `packslip.sigstore.json`
  bundle.
- **From source** (requires Rust edition `2024`):

```sh
cargo install --git https://github.com/MRDGH2821/toml-fmt.git
```

Verify the installation with `toml-fmt --version`.

## Quick start

`toml-fmt` prints formatted TOML to **stdout** by default. Pass `-i` /
`--in-place` to rewrite files atomically.

```sh
toml-fmt config.toml         # format to stdout
cat config.toml | toml-fmt   # read from stdin
toml-fmt -i config.toml      # rewrite atomically in place
toml-fmt --check .           # exit 1 if any .toml file needs formatting
toml-fmt --diff config.toml  # print unified diff and exit 1 if changed
toml-fmt init                # create a starter .config/toml-fmt.toml
toml-fmt migrate             # preview sorting config/directive migration
toml-fmt completion zsh      # print a shell completion script
```

## Documentation

Full guides, examples, and references live on the
[docs site](https://mrdgh2821.github.io/toml-fmt/):

- [Getting Started](https://mrdgh2821.github.io/toml-fmt/tutorials/getting-started/)
- [CLI Reference](https://mrdgh2821.github.io/toml-fmt/reference/cli/)
- [Configuration](https://mrdgh2821.github.io/toml-fmt/guides/configuration/) &
  [Configuration Reference](https://mrdgh2821.github.io/toml-fmt/reference/configuration/)
- [Comment Directives](https://mrdgh2821.github.io/toml-fmt/reference/comment-directives/)
- [Migrate to 0.3.0](https://mrdgh2821.github.io/toml-fmt/guides/migrating-to-0-3/)
- [Troubleshooting](https://mrdgh2821.github.io/toml-fmt/reference/troubleshooting/)

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md) for setup, checks, and the contribution
workflow.
