# DEC-20261227-ca6224 Page controls

**Kind** Rule

**Status** active

**Who** The maintainer chose changing the setup baseline, worker availability and disk details, and asked for packages on a machine that only reports. The agent chose how those packages travel.

**When** 2026-12-27

**What** A signed-in owner can change the baseline to a machine that has sent its setup. Only the hub stores that choice. A custom request header keeps a form on another site from making the change.

A machine that only reports can send an inventory once an hour if its owner enables it. The hub accepts it under the identity of that token and remembers it in memory. Versions uses the latest inventory for up to two hours. Replacing the token starts with no inventory. The agent still takes no questions or jobs.

Jobs shows what a worker accepts, its limits and its last known workload. The page subtracts partial reservations from RAM for jobs. Storage shows the space above or below the reserve and keeps old readings separate. Job history looks past equal timestamps at midnight before it says the list ends.

**Why** A baseline changes the comparison for everyone, so choosing a name and applying it are separate actions. Granting general access to a machine just to read packages would let it request and receive jobs. Sending the list separately keeps ordinary reports small.

**Where** `src/hub.blood`, `src/hub_asked.blood`, `src/agent.blood`, `src/auth.blood`, `src/settings.blood`, `src/inspect.blood`, `web/src/**`, `PRODUCT.md`

**Tests** `src/hub_checks.blood`, `src/asked_checks.blood`, `src/agent_checks.blood`, `src/activity_checks.blood`, `web/tests.test.ts`

**Evidence** A report-only machine could list 580 packages locally but Versions could not ask it a question. In a synthetic history, the 100th and 101st entries shared a second just after midnight. The page lost the next day of results when the hub stopped counting there.

**Revisit** When the owner needs fresher packages or several people can change the baseline.
