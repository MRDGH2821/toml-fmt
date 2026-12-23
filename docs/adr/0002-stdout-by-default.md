# Write formatted output to stdout by default

Status: accepted

`toml-fmt` writes formatted TOML to stdout by default for both stdin and file arguments, and requires `-i` / `--in-place` (using atomic temp-file writes and rename) to overwrite files on disk.

This deliberately differs from `taplo`, `tombi`, and `rustfmt`, which rewrite files in place unless given a stdout flag. Following the `/unix-cli` `io-write-to-stdout` and `io-atomic-writes` conventions keeps the CLI safe and composable in shell pipelines by default and avoids accidental destructive writes when invoked without flags.
