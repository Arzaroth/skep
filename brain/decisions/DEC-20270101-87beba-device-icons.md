# DEC-20270101-87beba Device icons

**Kind** ADR

**Status** active

**Who** The maintainer asked for automatic device illustrations and a shared override for each machine.

**When** 2027-01-01

**What** The agent checks the device once when it starts reporting and sends an optional category. The owner can choose a symbol in machine details or clear the choice with Automatic. A saved hub choice wins over detection. Unknown or absent detection keeps the browser’s previous symbol or the existing name-based assignment. Only the symbol override is shared.

**Why** Names identify the owner's machines but rarely say what kind of hardware they are. Different browsers should agree on an explicitly selected symbol. A VM can report virtualization without knowing who hosts it. A NAS or GPU workstation describes an intended use that hardware alone cannot establish.

**Where** `src/device.blood`, `src/sources.blood`, `src/main.blood`, `src/agent.blood`, `src/report.blood`, `src/auth.blood`, `src/hub.blood`, `web/src/lib/look.ts`, `web/src/lib/types.ts`, `web/src/lib/hub.svelte.ts`, `web/src/parts/Badge.svelte`, `web/src/parts/Device.svelte`, `web/src/parts/MachineDetails.svelte`, `web/src/parts/SymbolPicker.svelte`

**Tests** `src/agent_checks.blood`, `src/hub_checks.blood`, `web/tests.test.ts`

**Evidence** Linux exposes [SMBIOS chassis types](https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/win32-systemenclosure) and [virtualization](https://www.freedesktop.org/software/systemd/man/latest/systemd-detect-virt.html). Apple lists [Mac mini identifiers](https://support.apple.com/en-gb/102852). A desktop, notebook, rack server and KVM guest gave distinct results.

**Revisit** When more hardware types are needed or the owner wants shared settings for colours and groups too.

**Alternatives** Guessing from names alone loses hardware information. Uploading model names would expose more information than the illustration needs.

**Consequences** The owner endpoint checks the expected previous choice under the registration lock and removes the setting on machine removal. Agents cannot set an override. Existing local choices stay available for fallback because earlier browsers recorded both generated and manual symbols in the same field.
