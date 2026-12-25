# DEC-20261225-2e56dd Notifications

**Kind** Rule

**Status** active

**Who** The maintainer asked for a notification when something needs attention. The agent chose the format and when to send.

**When** 2026-12-25

**What** The hub posts the text of an alert to `notify_url`, with its title, priority and a link to the page as headers, which is what ntfy reads. It waits until an alert has lasted a minute, sends it once, and tries again if sending fails. It remembers when each alert was first seen and which ones it sent, also across a restart. Nothing is sent unless `notify_url` is set. `skep hub notify` sends a test.

**Why** ntfy can be self-hosted, has apps for phones and needs one HTTP request. A minute hides a machine that restarts or memory that is short for a moment. An alert that repeats gets ignored. The message names machines, programs and projects, so where it goes is for the owner to choose.

**Where** `src/hub/notify.rs`, `src/hub/attention.rs`, `src/hub/mod.rs`, `src/web.rs`, `src/agent.rs`, `src/settings.rs`, `src/cli.rs`, `src/lib.rs`

**Tests** `tests/cli/hub.rs` follows one alert through a failed attempt, a restart and the next alert.

**Evidence** [How ntfy reads a request](https://docs.ntfy.sh/publish/).

**Revisit** When someone needs another service that wants a different body.
