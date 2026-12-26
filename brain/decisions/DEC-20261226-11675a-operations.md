# DEC-20261226-11675a Operations

**Kind** ADR

**Status** active

**Who** The maintainer asked for Remuda proxy information and maintenance across the machines. The agent chose the read-only checks, package sources and limits.

**When** 2026-12-26

**What** Opening Router or Maintenance asks agents for a fresh reading through the hub. Only machines allowed to take questions answer. A question selects exactly one operation. No browser input selects an executable, an argument or a file.

Router reads the store location from `remuda list --json`, the service level from `remuda doctor --json` and only enabled, port and LAN settings from the store's `.proxy.json`. A missing settings file means the default configuration. A damaged one is an error. Service status is unknown when the doctor cannot answer. The browser can open the API proxy page at a user-entered HTTPS origin or an HTTP loopback origin. It keeps no address across visits.

Maintenance asks the installed skep, Remuda, TokenGauge and Kiln versions. It uses the first available package reader from pacman, dpkg-query, rpm and Homebrew, sends the count and up to 5,000 sorted names with versions, and reports a failed read separately. The browser filters that list and shows up to 100 matches.

**Why** Periodic reports should stay small. A list of installed packages can be long and proxy settings share a file with private keys. Only Remuda can decide how to route requests and grant access.

**Where** `src/inspect.rs`, `src/inspect.blood`, `src/asked.rs`, `src/asked.blood`, `src/lib.rs`, `src/machine.rs`, `src/sources.blood`, `src/hub/mod.rs`, `src/page.blood`, `src/covered.blood`, `web/src/**`

**Tests** `tests/cli.rs`, `tests/cli/activity.rs`, `tests/cli/hub.rs`, `src/host_checks.blood`, `src/activity_tests.blood`, `src/activity_checks.blood` and `web/tests.test.ts` exercise missing programs, broken settings, filtering, private fields and links.

**Evidence** [Remuda's proxy](https://github.com/Arzaroth/remuda/blob/master/brain/features/proxy.md) documents the settings and authenticated controls. Each tool reports its own version.

**Revisit** If Remuda exposes an authenticated summary of listening status or a dedicated management link, use it.

**Alternatives** Passing Remuda sessions through the hub would give it access to accounts. Installed versions can be compared without changing the packages or fetching updates.

**Consequences** A configured proxy may still be unreachable. Opening Remuda requires its own access. Package inventories depend on programs available to the agent.
