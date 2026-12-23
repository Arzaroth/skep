# DEC-20261223-33ce41 Delivery

**Kind** Rule

**Status** active

**Who** The maintainer requires a PR for every hosted change and limits automated review. The agent applied the shared policy.

**When** 2026-12-23

**What** Deliver every change after the first publication through a topic branch and a ready PR. Allow one local OCR review and one delta per PR, over at most 30 files. Keep fixing verified defects after that.

**Why** Direct pushes bypass review. Repeated model reviews cost more than they find, while a confirmed defect still has to be fixed.

**Where** `AGENTS.md`, `.repo/reviewers.json`

**Tests** `mise-tasks/gate` applies the file limit to a branch. Review history is checked by the delivering agent.

**Evidence** The global delivery rules of the maintainer.

**Revisit** When a hosted reviewer covers this repository.
