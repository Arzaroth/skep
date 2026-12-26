# DEC-20261225-feeae9 Tools

**Kind** Rule

**Status** active

**Who** The maintainer owns Remuda, TokenGauge and Kiln and wants skep to show them in one place. The agent chose how they are read and what is kept.

**When** 2026-12-25

**What** The agent of each machine runs `remuda list --json`, `tokengauge --json` and `kiln list --json` once a minute, each for 20 seconds at most. It keeps a fixed list of fields and drops the rest before anything leaves the machine: no email address, account number, token or raw error. A tool that fails is reported with its error, one that is not installed says so, and neither hides the others. Quotas are shown once, from the newest reading, because TokenGauge counts an account over all machines.

**Why** Each tool owns its subject, so skep reads what it prints and computes nothing again. A list of what may leave is safer than a list of what may not, since these tools can gain fields.

**Where** `src/tools.blood`, `src/agent.blood`, `src/kiln.blood`, `src/machine.blood`, `src/cli.blood`, `src/act.blood`, `src/attention.blood`, `web/src/*`

**Tests** `src/hub_checks.blood` and `src/agent_checks.blood` cover tools with private fields, a failure and a missing one. `src/kiln_checks.blood` covers Kiln.

**Evidence** The three commands take 0.3 seconds together on the machine of the maintainer.

**Revisit** When one of them offers a stable API made for this, or when a reading takes longer than a second.
