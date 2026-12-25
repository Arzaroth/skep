---
name: release
description: Cut a skep release, from the changelog to the published binaries.
---

How releases are built is in [Distribution](../../../brain/decisions/DEC-20261225-5410f5-distribution.md).

1. Land the work through PRs. Run `mise run audit` and `mise x -- .repo/test`.
2. On a topic branch, move Unreleased in CHANGELOG.md under the version and date.
   Bump `version` in Cargo.toml and `version()` in src/act.blood, and run `cargo check` to update Cargo.lock.
3. End the commit with `Decision: DEC-20261223-8fc560`.
4. Merge the PR once its `Release` rehearsal passed.
5. Tag the merged commit `vX.Y.Z` and push the tag to Forgejo. The mirror starts
   the build on GitHub.
6. Follow that run. Then check `skep --check-update` and `skep --update` with an
   installed older version.
