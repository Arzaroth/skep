# DEC-20261224-2e7be2 Hosting

**Kind** Rule

**Status** active

**Who** The maintainer chose the `Arzaroth` account over the MarcDownHQ organisation. The agent applied the usual layout of that account and kept the repository private.

**When** 2026-12-24

**What** Forgejo `Arzaroth/skep` is the source of truth. It pushes every branch to the private GitHub mirror `Arzaroth/skep`, which holds the PRs and runs CI on GitHub-hosted runners. Forgejo Actions stays off. Merge by fast-forwarding master on Forgejo to the verified head of the PR.

**Why** skep is a personal tool and belongs with the other personal tools. The runner of the organisation does not serve personal repositories. A merge on the mirror would be overwritten by the next push from Forgejo.

**Where** `.github/workflows/ci.yml`, `AGENTS.md`

**Tests** `.repo/test` is the suite the hosted CI job runs. No test compares the two hosts, so the delivering agent checks master on both after each merge.

**Evidence** The maintainer's request on 2026-12-24 and the hosting configuration for personal repositories.

**Revisit** When the repository becomes public or gains outside contributors.
