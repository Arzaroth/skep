# DEC-20261225-39ca1a Agent setups

**Kind** Rule

**Status** active

**Who** The maintainer asked to compare the instructions, configuration and skills of each machine with a baseline, to show the difference and change nothing. The agent chose the baseline, what is compared and what may leave a machine.

**When** 2026-12-25

**What** One machine is the baseline, chosen on the hub. Agents send their setup when it changes and the hub compares. Instructions travel as text with secrets hidden, settings one by one, files of skills as checksums. A setting that may be secret, by its place, name or look, travels as a short checksum. A machine only sees its own comparison, and can keep its setup to itself.

**Why** The best setup is the one in use somewhere, so a machine is a better baseline than a copy that has to be kept up to date. Text is needed to show what differs, and instructions are written to be read. Settings hold keys, so what is not known to be harmless is only compared. skep does not copy files between machines, because a difference can be meant.

**Where** `src/setups.blood`, `src/secrets.blood`, `src/agent.blood`, `src/hub.blood`, `src/settings.blood`, `src/cli.blood`, `src/act.blood`, `web/src/*`, `brain/impact.json`

**Tests** `src/drift_checks.blood` and `src/setups_checks.blood` compare made-up machines, and `src/program_checks.blood` does so through a hub. `src/secrets_checks.blood` lists what is hidden and what is not.

**Evidence** Reading the setups of six agents on the machine of the maintainer took under a second and gave 300 KB. All 142 values it would show were read through and none was a secret.

**Revisit** When a difference that is meant keeps showing up, or when an agent moves its files.

**Alternatives** A git repository as the baseline, which many already have but which holds templates and not what is in use. Fixing the differences, which the maintainer ruled out.
