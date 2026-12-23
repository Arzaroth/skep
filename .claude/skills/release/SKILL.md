---
name: release
description: Cut a skep release once a distribution method is chosen.
---

No distribution method is chosen yet. Settle it and record it first.

1. Land the work through PRs. Run `mise run audit` and `mise x -- .repo/test`.
2. On a topic branch, move Unreleased in CHANGELOG.md under the version and date.
   Bump `version` in Cargo.toml and run `cargo check` to update Cargo.lock.
3. End the commit with `Decision: DEC-20261223-8fc560`.
4. Merge the PR, then tag its merge commit `vX.Y.Z`.
