# DEC-20261225-1bf889 Memory held outside skep

**Kind** Rule

**Status** active

**Who** The maintainer asked for the whole roadmap, which lists saying what holds the memory and asking Kiln to unload an idle model. It left open who may trigger that. The agent chose that only the owner may, by hand or in the settings.

**When** 2026-12-25

**What** `skep machine` and a job that waits for RAM name what holds it, up to five of at least 512 MiB: control groups outside skep, named after the service or the largest program in them, and folders kept in RAM. When unloading a model of Kiln would make enough room, the job names it and says whether it is idle. skep runs `kiln unload` itself only if `unload_idle_after` is set, once the model was idle that long while a job waited. Idle means that its container used less than a twentieth of a processor between two looks. Failing to ask Kiln never stops a job.

**Why** Counting per process misses memory shared by a container, which cannot be read from outside. Control groups count it. A file in `/tmp` counts for the group that wrote it as well, so the amounts are not added up. An agent cannot know whether the owner is about to use a model, and unloading one at work breaks an answer. Kiln does not report whether a model is in use.

**Where** `src/holders.blood`, `src/kiln.blood`, `src/settings.blood#unload_idle_after`, `src/machine.blood#ram_folders`

**Tests** `src/holders_checks.blood` covers the names. `src/kiln_checks.blood` covers an idle model, one at work, the setting and a failing Kiln.

**Evidence** On 2026-12-25 a model server in a container held 31.2 GiB, of which its processes showed 2.5 GiB. It used a full processor while the GPU was at 97%.

**Revisit** When Kiln reports the size and last use of a model.
