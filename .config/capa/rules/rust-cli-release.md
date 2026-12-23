## Rust CLI Release

When this project ships the Rust CLI stack (anodizer + **Rust CLI Release**):

- Version bumps still land through a release PR under protected `main`. The bump
  commit and the `v*` tag must target the same commit.
- Early tag push is allowed. Prefer a merge commit so `main` keeps the tagged
  commit; after a squash or rebase merge, retarget the tag.
- **Rust CLI Release** runs only on a `v*` tag push. It builds and publishes
  forge release assets from that tagged commit. It does not create the bump or
  the tag.
- Do not use anodizer auto-tag / `tag --push` onto protected `main`.
