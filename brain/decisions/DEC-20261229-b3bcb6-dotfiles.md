# DEC-20261229-b3bcb6 Dotfiles

**Kind** ADR

**Status** active

**Who** The maintainer requested per-machine and fleet updates with Git versions and dirty state. The agent proposed fast-forward updates from each checkout’s own upstream and the maintainer accepted.

**When** 2026-12-29

**What** Tools → Dotfiles asks full agents for the local branch, commit, dirty flag and last fetched upstream position of `~/dotfiles`. A confirmed update uses the existing controls permission and queue. Check branch, upstream, commit, tracked and untracked changes before and after fetching the configured remote branch. Only fast-forward to the verified fetched commit. Refuse to overwrite ignored files.

**Why** Different machines may intentionally use different branches. Reading the dashboard should require no remote credentials. Checkout contents, paths of changed files and Git diagnostics can expose private data. An old reading cannot authorize replacing subsequent local work.

**Where** `src/dotfiles.blood#read`, `src/dotfiles.blood#update`, `src/project.blood#git`, `src/inspect.blood#inspect`, `src/actions.blood#apply`, `src/page.blood#is_view`, `web/src/App.svelte`, `web/src/lib/route.ts`, `web/src/lib/inspect.ts#canFastForward`, `web/src/lib/actions.svelte.ts#dotfilesTargets`, `web/src/parts/UpdateTools.svelte`, `web/src/views/Inspection.svelte`, `brain/impact.json`

**Tests** `src/dotfiles_checks.blood#dotfiles_only_fast_forward`, `src/asked_tests.blood`, `src/hub_checks.blood`, `src/covered.blood`, `web/tests.test.ts`

**Evidence** At 3cf518e the agent setup inventory checked tracked changes for cc-plans and skills. Versions ran installed tool updaters. Neither reported the dotfiles checkout.

**Revisit** If owners need report-only snapshots, another checkout location or an explicit installation step.

**Alternatives** Fetching on inspection would contact remote hosts on each visit. Resetting to a fleet baseline could discard local commits or apply another machine’s configuration.

**Consequences** The displayed counts can lag the remote. An update can discover divergence and stop after fetching. Missing or unreadable checkouts and unavailable machines remain visible. Credentials for noninteractive fetch must be available to the agent.
