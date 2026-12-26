# DEC-20261224-040e40 Agent skill

**Kind** Rule

**Status** active

**Who** The maintainer approved a skill that tells agents to run heavy commands through skep. The agent chose where it lives and what it asks for.

**When** 2026-12-24

**What** The skill is `skills/skep` in this repository. It asks agents to queue any command likely to need 2 GB of RAM or a GPU, in the background with a longest wait, and never to go around the queue or stop a job of another agent.

**Why** skep only helps when agents use it. The skill describes the options and exit codes, so it changes with them. Kept apart, in the general skills repository, the two would drift.

**Where** `skills/skep/SKILL.md`

**Tests** `src/docs_checks.blood` checks that every command and option shown in the skill, the README and the feature pages exists. `src/cli_checks.blood`, `src/run_checks.blood` and `src/program_checks.blood` cover the exit codes, the untouched arguments and the kept environment that the skill promises.

**Evidence** On 2026-12-24 an agent given only the skill handled ten situations. It showed that a short wait in the foreground lets a tool limit kill a build that has just started, so the skill now asks for the background.

**Revisit** When agents are seen skipping skep. A hook that catches heavy commands is still open in the roadmap.
