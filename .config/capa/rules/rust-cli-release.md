## Rust CLI Release

When this project ships the Rust CLI stack (anodizer + **Rust CLI Release**):

- Version bumps still land through a release PR under protected `main`. The bump
  commit and the `v*` tag must target the same commit.
- Early tag push is allowed. Prefer a merge commit so `main` keeps the tagged
  commit; after a squash or rebase merge, retarget the tag.
- On GitHub and Forgejo, **Rust CLI Snapshot** runs split snapshot build checks
  on `main`, `master`, or `dev` pushes and pull requests when Rust build paths
  change, while **Rust CLI Release** runs only on `v*` tag pushes (with no path
  filter) to merge and publish release assets (`packslip` signing runs on GitHub
  only). Both call the shared `rust-cli-build.yml` reusable workflow (requires
  Forgejo v15.0+ on Forgejo). On GitLab, **Rust CLI Release** stays single-job
  on `v*` tag pushes with `packslip` signing. It does not create the bump or
  the tag.
- Do not use anodizer auto-tag / `tag --push` onto protected `main`.
