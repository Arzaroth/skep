# DEC-20261226-5a33da Strata models

**Kind** Rule

**Status** active

**Who** The maintainer reported that Models left out the Strata models that are on the disk but not loaded. The agent chose when to ask for them.

**When** 2026-12-26

**What** `kiln list` names only the model Strata is set to run. While Strata runs, the agent also asks `kiln catalog installed` and adds the models it did not have yet as not loaded. It keeps that answer until `kiln list` names another Strata model, and for one hour at most. After an error it asks again in ten minutes.

When that second question fails, the report keeps the models `kiln list` gave and carries the error beside them. A Kiln older than 1.10.0 is named as the reason.

**Why** Kiln answers by starting Python inside the Strata container. That is too much work for a list that rarely changes, and the agent reads its tools once a minute.

**Where** `src/readings.blood#Downloaded`, `src/agent.blood`, `src/agent_tests.blood`, `src/covered.blood`

**Tests** `src/agent_checks.blood#strata_models_on_the_disk_are_listed_too` counts the questions, and covers another model, an older Kiln, a failure and an answer that cannot be read.

**Evidence** On the machine of the maintainer one question took 4 seconds and 2.7 seconds of processor time, measured in the container. It listed one model more than `kiln list`.

**Revisit** When `kiln list` names the models Strata has on the disk.
