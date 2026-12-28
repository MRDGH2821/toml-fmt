# Docs plan

- Status: completed (historical record of the initial Starlight docs build; current documentation lives in `docs/content/docs/`)
- Format: `markdown`
- Site: Starlight (`docs/content/docs/`, `base: "/toml-fmt"`)
- Domain: `developer` (CLI end users)

## Pages

| Page                              | Mode            | DITA type | Domain    | Job                                                                                                                                  | Format   | Depends on                      | Action |
| --------------------------------- | --------------- | --------- | --------- | ------------------------------------------------------------------------------------------------------------------------------------ | -------- | ------------------------------- | ------ |
| `index.mdx`                       | landing         | —         | developer | Orient new readers and route them to Getting Started and CLI Reference                                                               | markdown | —                               | update |
| `tutorials/getting-started.md`    | tutorial        | —         | developer | Install from source, format a first file, preview `--diff`, apply `-i`, add `.config/toml-fmt.toml`                                  | markdown | F01–F05, F15                    | new    |
| `guides/configuration.md`         | how-to          | —         | developer | Set up layered user/project/`.editorconfig` configuration and override with CLI flags                                                | markdown | F09, F12–F16, F21–F22           | new    |
| `guides/table-reshaping.md`       | how-to          | —         | developer | Collapse or expand tables with `table_depth`, overrides, and edge-case options                                                       | markdown | F23–F25                         | new    |
| `guides/sorting-and-quoting.md`   | how-to          | —         | developer | Sort keys, tables, arrays, `[[...]]` rules, and normalize quotes                                                                     | markdown | F26–F29                         | new    |
| `guides/comment-directives.md`    | how-to          | —         | developer | Override config per file or scope with `# toml-fmt:` Comment Directives                                                              | markdown | F30–F31                         | new    |
| `guides/ci-and-editorconfig.md`   | how-to          | —         | developer | Enforce formatting in CI (`--check`/`--diff`) and wire `.editorconfig`                                                               | markdown | F05–F06, F10, F21–F22           | new    |
| `explanation/concepts.md`         | concept         | —         | developer | Explain Table Depth, Table Collapse/Expansion, precedence, `version_sort`, cross-type order, v1.0.0 vs v1.1.0, and pass order        | markdown | F12–F13, F17, F23–F24, F26, F33 | new    |
| `reference/cli.md`                | reference       | —         | developer | Look up all CLI flags, defaults, boolean `=BOOL` rules, exit codes, and stdin/directory behavior                                     | markdown | F03–F11, F17–F29                | new    |
| `reference/configuration.md`      | reference       | —         | developer | Look up every `toml-fmt.toml` key, type, default, `[[sort.array_of_tables]]` schema, JSONPath subset, and `.editorconfig` properties | markdown | F12–F29                         | new    |
| `reference/comment-directives.md` | reference       | —         | developer | Look up directive syntax, placement, supported keys, Disable Masks, and scoping                                                      | markdown | F30–F31, F34                    | new    |
| `reference/troubleshooting.md`    | troubleshooting | —         | developer | Diagnose exit codes 1/2/3, v1.0.0 rejections, unknown keys, and directive errors                                                     | markdown | F06–F09, F16–F17, F21, F30–F31  | new    |
| `guides/example.md`               | —               | —         | —         | Starlight scaffold placeholder                                                                                                       | markdown | —                               | delete |
| `reference/example.md`            | —               | —         | —         | Starlight scaffold placeholder                                                                                                       | markdown | —                               | delete |

## Build order

1. Update `astro.config.mjs` sidebar and `docs/content/docs/index.mdx`; delete placeholder `guides/example.md` and `reference/example.md`.
2. Write Reference pages (`reference/cli.md`, `reference/configuration.md`, `reference/comment-directives.md`, `reference/troubleshooting.md`).
3. Write Explanation page (`explanation/concepts.md`).
4. Write Tutorial (`tutorials/getting-started.md`) and How-to Guides (`guides/configuration.md`, `guides/table-reshaping.md`, `guides/sorting-and-quoting.md`, `guides/comment-directives.md`, `guides/ci-and-editorconfig.md`).
5. Run `docs-humanizer`, `accuracy-verifier`, `docs-lint-check`, `docs-reviewer`, and `docs-quality-scorer` passes.
6. Build with `bun run docs:build`, check with `hk check`, and verify internal links.
