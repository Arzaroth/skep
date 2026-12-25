# DEC-20261225-e66962 Report only token

**Kind** Rule

**Status** active

**Who** The maintainer wants a cloud server on their hub on which somebody else can become root. The agent chose a token that only reports.

**When** 2026-12-25

**What** `skep hub add --only-reports` makes a token that sends reports and its own agent setup. The hub refuses it everything it could learn from or act through: the comparison with the baseline and every request about jobs. Removing the machine and adding it again changes this.

**Why** Whoever is root on a machine can read its token. An ordinary token can read lines of the baseline's instructions and settings, and send jobs to machines that take the project it names. The right is kept on the hub, since a setting on the machine would bind nobody who holds the token.

**Where** `src/hub/auth.rs`, `src/hub/mod.rs`, `src/cli.rs`

**Tests** `tests/cli/setups.rs` joins such a machine and asks for the comparison and for jobs with its token.

**Evidence** Before this, `GET /api/setup` answered any known token with the lines that differ from the baseline.

**Revisit** When a machine needs some of these rights and not others.
