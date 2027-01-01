import assert from "node:assert/strict";
import { globSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { registerHooks, stripTypeScriptTypes } from "node:module";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { compileModule } from "svelte/compiler";

import { handoff, rows } from "./src/lib/agents.ts";
import { ceiling, ends, highest, trace } from "./src/lib/chart.ts";
import { askedCells, cellSize, hexagon, KEY, parts, places, share, short, size, span } from "./src/lib/comb.ts";
import { compareMachines, fleetMemory, summary, type Column } from "./src/lib/comparison.ts";
import * as fleet from "./src/lib/fleet.ts";
import { courseOf, forecast, sampled } from "./src/lib/limits.ts";
import { DEVICES, GLYPHS, deviceSymbol, looks, TINTS } from "./src/lib/look.ts";
import { machinePath, pagePath, PAGES, read, sectionOf, SECTIONS, type Page } from "./src/lib/route.ts";
import { problems, quotas, readings } from "./src/lib/tools.ts";
import * as usage from "./src/lib/usage.ts";

const GIB = 2 ** 30;

const report = {
  ram_total: 64 * GIB,
  ram_free: 20 * GIB,
  ram_kept: 4 * GIB,
  held: [{ name: "postgres", ram: 10 * GIB }],
  jobs: [
    { program: "cargo", folder: "/a", state: "running", ram: 9 * GIB, ram_used: 5 * GIB },
    { program: "gradle", folder: "/b", state: "ended", ram: 9 * GIB, ram_used: GIB },
    { program: "npm", folder: "/c", state: "waiting", ram: 30 * GIB, ram_used: 0 },
  ],
};

const amounts = (value) =>
  Object.fromEntries(parts(value, 0).map((part) => [part.name, part.bytes / GIB]));

test("all the memory of a machine is accounted for once", () => {
  const shown = amounts(report);
  assert.deepEqual(shown, {
    cargo: 5,
    gradle: 1,
    "Promised to jobs": 4,
    postgres: 10,
    "Everything else": 28,
    "Free for jobs": 12,
    "Stays free": 4,
  });
  assert.equal(Object.values(shown).reduce((sum, value) => sum + value), 64);
});

test("a machine below its reserve has nothing free for jobs", () => {
  const shown = amounts({ ...report, ram_free: 3 * GIB });
  assert.equal(shown["Free for jobs"], undefined);
  assert.equal(shown["Stays free"], 3);
});

test("cells add up whatever the parts round to", () => {
  const thirds = [{ bytes: 1 }, { bytes: 1 }, { bytes: 1 }];
  assert.deepEqual(share(thirds, 64), [22, 21, 21]);
  assert.deepEqual(share([{ bytes: 0 }], 4), [0]);
});

test("a large machine gets larger cells and not more of them", () => {
  assert.equal(cellSize(94 * GIB), GIB);
  assert.equal(cellSize(97 * GIB), 2 * GIB);
  assert.equal(cellSize(512 * GIB), 8 * GIB);
  assert.equal(cellSize(0), GIB);
});

test("the key names every colour of a comb", () => {
  const shown = parts(report, 0);
  const looks = KEY.flatMap(({ looks }) => looks.map((look) => look.replace(/-\d$/, "")));
  assert.deepEqual([...new Set(looks)], [...new Set(shown.map((part) => part.kind))]);
  for (const part of shown.filter(({ kind }) => kind !== "job" && kind !== "held")) {
    assert.ok(KEY.some(({ name, looks }) => name === part.name && looks.includes(part.kind)));
  }
});

test("a comb fills from the left, one column after the other", () => {
  const { spots, columns } = places(10, 3);
  assert.equal(columns, 4);
  assert.equal(spots[0]!.y, spots[3]!.y);
  assert.ok(spots[0]!.y < spots[1]!.y && spots[1]!.y < spots[2]!.y);
  assert.ok(spots[0]!.x < spots[3]!.x && spots[3]!.x < spots[9]!.x);
});

test("RAM hover targets share edges horizontally and across staggered rows", () => {
  const { spots } = places(48, 3);
  const corners = (index: number) => hexagon(spots[index]!).split(" ");
  for (const [a, b] of [[0, 3], [0, 1], [3, 1], [1, 2], [1, 5]] as const) {
    assert.equal(corners(a).filter((corner) => corners(b).includes(corner)).length, 2);
  }
});

test("a job is drawn as the RAM it asked for", () => {
  assert.deepEqual(askedCells(8.3 * GIB, 12 * GIB, GIB), { used: 8, all: 12 });
  assert.deepEqual(askedCells(0.1 * GIB, 0.2 * GIB, GIB), { used: 1, all: 1 });
  assert.deepEqual(askedCells(0, 16 * GIB, GIB), { used: 0, all: 16 });
  assert.deepEqual(askedCells(9 * GIB, 8 * GIB, GIB), { used: 8, all: 8 });
  assert.deepEqual(askedCells(48 * GIB, 960 * GIB, GIB), { used: 5, all: 96 });
});

test("shading a trend closes each run of samples independently", () => {
  assert.equal(trace([null, null], 1, true), "");
  assert.equal(trace([0.5, 1, null, null, 0.75, 0], 1, true),
    "M0.0 60.0h0L120.0 0.0V120H0.0ZM480.0 30.0h0L600.0 120.0V120H480.0Z");
  assert.equal(trace([null, 5, null], 10, true), "M300.0 60.0h0V120H300.0Z");
});

test("a gap in the history stays a gap", () => {
  assert.equal(trace([0.5, 1, null, 0.75, null]), "M0.0 60.0h0L150.0 0.0M450.0 30.0h0");
  assert.equal(trace([5], 10), "M0.0 60.0h0");
  assert.equal(highest([null, 0.2, 0.7]), 0.7);
  assert.equal(highest([null]), null);
});

test("figures are short", () => {
  assert.equal(size(9.25 * GIB), "9.3 GiB");
  assert.equal(size(1860 * GIB), "1.8 TiB");
  assert.equal(size(0), "0 KiB");
  assert.equal(span(-3), "0 s");
  assert.equal(span(5400), "1 h");
  assert.equal(short("/home/me/repos/skep: it failed"), "~/repos/skep: it failed");
  assert.equal(short("/srv/data"), "/srv/data");
});

test("every address opens its own view", () => {
  assert.deepEqual(read("/"), { view: "machines" });
  assert.deepEqual(read("/setups"), { view: "agents" });
  for (const page of Object.keys(PAGES)) assert.deepEqual(read(`/${page}`), { view: page });
  for (const page of Object.keys(PAGES) as Page[]) assert.deepEqual(read(pagePath(page)), { view: page });
  for (const name of ["forge", "a b", "50%", "a/b", "é"]) {
    assert.deepEqual(read(machinePath(name)), { view: "machine", name });
  }
  for (const path of ["/nothing", "/toString", "/machines/", "/machines/a/b", "/machines/%", "/quotas/a"]) {
    assert.deepEqual(read(path), { view: "nowhere" }, path);
  }
});

test("every page but the search is in one part of the menu", () => {
  const listed = SECTIONS.flatMap(({ pages }) => pages);
  assert.deepEqual([...listed, "search"].sort(), Object.keys(PAGES).sort());
  assert.equal(sectionOf("machine")?.name, "Machines");
  assert.equal(sectionOf("tokens")?.name, "Usage");
  assert.equal(sectionOf("search"), undefined);
  assert.equal(sectionOf("nowhere"), undefined);
});

const built = (own: object = {}) => ({
  error: null, threads: 8, processor: 0.5, ram_total: 32 * GIB, ram_free: 8 * GIB, ram_kept: 2 * GIB, disk_kept: 10 * GIB,
  cards: [], disks: [], held: [], reserved: null, jobs: [], ended: [], tools: {}, storage: null, ...own,
});
const machine = (name: string, own: object | null = {}, seen = 100) =>
  ({ name, seen, peak: null, report: own && built(own) }) as never;

test("fleet totals count readable machines and cap the largest ready worker by its per-job limit", () => {
  const takes = { projects: ["*"], ram: 3 * GIB, cpus: null };
  const machines = [
    machine("worker", { takes }), machine("local"), machine("paused", { takes, paused: true }),
    machine("stale worker", { takes }, 54), machine("offline", { takes }, 39),
    machine("broken", { error: "unreadable" }), machine("new", null),
    machine("jobs", { takes, jobs: [{ state: "running", ram: GIB, ram_used: 0 }, { state: "waiting" }] }),
  ];
  const { current, ...totals } = summary(machines, 100);
  assert.equal(current.length, 5);
  const workers = compareMachines(machines, new Map(), 100, "", "worker", "", "none", null);
  assert.deepEqual(workers[0]?.rows.map(m => m.name), ["worker"]);
  assert.deepEqual(totals, { free: 29 * GIB, threads: 40, ready: 1, largest: 3 * GIB, running: 1, waiting: 1 });
  assert.equal(summary([machine("worker", { takes: { ...takes, ram: null } })], 100).largest, 6 * GIB);
  assert.equal(summary([machine("worker", { takes, require_ac: true })], 100).ready, 0);
});

test("fleet RAM counts only current readings and separates promised, used and reserved bytes", () => {
  const machines = [
    machine("active", { jobs: [{ state: "running", ram: 7 * GIB, ram_used: 3 * GIB }, { state: "waiting", ram: GIB }] }),
    machine("booked", { reserved: { whole: true, until: 102 } }),
    machine("old", {}, 30), machine("failed", { error: "unreadable" }), machine("new", null),
  ];
  const fleet = summary(machines, 100);
  assert.deepEqual(fleetMemory(fleet.current, 100), {
    total: 64 * GIB, used: 3 * GIB, promised: 4 * GIB, free: 2 * GIB, other: 55 * GIB,
  });
  assert.equal(fleetMemory(fleet.current, 102)?.free, 8 * GIB);
  assert.deepEqual(fleetMemory([], 100), { total: 0, used: 0, promised: 0, free: 0, other: 0 });
});

test("incomplete RAM capacity suppresses only the fleet breakdown", () => {
  const full = machine("full", { ram_total: 8 * GIB, ram_free: 8 * GIB, ram_kept: 0 });
  for (const ram_total of [0, GIB]) {
    const partial = machine("partial", { ram_total, ram_free: 2 * GIB, ram_kept: 0 });
    const fleet = summary([full, partial], 100);
    assert.equal(fleetMemory(fleet.current, 100), null);
    assert.equal(fleet.free, 10 * GIB);
    assert.equal(fleet.current.length, 2);
  }
});

test("the fleet illustration caps overlapping job readings at each machine's physical use", () => {
  const { current } = summary([machine("worker", {
    jobs: [{ state: "running", ram: 48 * GIB, ram_used: 36 * GIB }],
  }), machine("second")], 100);
  assert.deepEqual(fleetMemory(current, 100), {
    total: 64 * GIB, used: 24 * GIB, promised: 6 * GIB, free: 6 * GIB, other: 28 * GIB,
  });
});

test("comparison filters combine across identity, status and platform and preserve the original order", () => {
  const linux = { platform: { os: "linux", arch: "x86_64" } };
  const machines = [machine("a", linux), machine("b", linux, 5), machine("c", null)];
  const identity = looks(["a", "b", "c"]);
  identity.set("a", { ...identity.get("a")!, group: "__proto__", role: "Builder" });
  identity.set("b", { ...identity.get("b")!, group: "Office" });
  const compare = (q: string, state = "", platform = "") =>
    compareMachines(machines, identity, 100, q, state, platform, "group", null);
  assert.deepEqual(compare(" BUILD ", "ready", "Linux · x86_64"), [{ key: "__proto__", rows: [machines[0]] }]);
  assert.deepEqual(compare("office", "silent"), [{ key: "Office", rows: [machines[1]] }]);
  assert.equal(compare("office", "ready").length, 0);
  assert.deepEqual(compare("", "", "Platform unknown"), [{ key: "", rows: [machines[2]] }]);
  const groups = compareMachines(machines, identity, 100, "", "", "", "platform", null);
  assert.deepEqual(groups.map(group => group.rows.length), [2, 1]);
  assert.deepEqual(compareMachines(machines, identity, 100, "", "", "", "none", null)[0]?.rows, machines);
});

test("resource sorting leaves unavailable or stale readings last in either direction", () => {
  const make = (name: string, n: number, seen = 100) => machine(name, {
    ram_total: n * 16 * GIB, ram_free: n * 4 * GIB, processor: n / 10,
    jobs: Array.from({ length: n }, () => ({ state: "waiting" })),
    cards: [{ free: n, total: 32 }], disks: [{ folder: "/", total: 32, free: n }],
  }, seen);
  const rows = [make("low", 1), machine("new", null), make("high", 3), make("old", 9, 1)];
  const names = (by: Column, descending: boolean) => compareMachines(rows, new Map(), 100, "", "", "", "none", { by, descending })[0]!.rows.map(m => m.name);
  for (const column of ["cpu", "ram", "free", "gpu", "disk", "jobs"] as const) {
    assert.deepEqual(names(column, true), ["high", "low", "new", "old"]);
    assert.deepEqual(names(column, false), ["low", "high", "new", "old"]);
  }
  assert.deepEqual(names("name", false), ["high", "low", "new", "old"]);
  assert.deepEqual(names("name", true), ["old", "new", "low", "high"]);
});

test("a machine is only ready when it was just read", () => {
  const running = { jobs: [{ state: "running" }] };
  const states = [
    machine("a", null),
    machine("b", {}, 39),
    machine("c", { error: "no /proc" }),
    machine("d", { reserved: { until: 101 }, ...running }),
    machine("e", { reserved: { until: 99 }, ...running }),
    machine("f", { jobs: [{ state: "waiting" }] }),
  ].map((one) => fleet.stateOf(one, 100));
  assert.deepEqual(states, ["new", "silent", "broken", "reserved", "busy", "ready"]);
});

test("a machine that cannot be read adds nothing to the totals", () => {
  const machines = [machine("a"), machine("b", { error: "no /proc" }), machine("c", null)];
  assert.deepEqual(fleet.readable(machines).map(({ name }) => name), ["a"]);
});

test("a silent machine is left out of what is counted now", () => {
  const machines = [machine("a", {}, 100), machine("b", {}, 10), machine("c", null)];
  assert.deepEqual(fleet.heard(machines, 100).map(({ name }) => name), ["a", "c"]);
});

test("what is free for jobs leaves out the reserve and what is promised", () => {
  const running = { program: "cargo", folder: "/a", state: "running", ram: 5 * GIB, ram_used: 2 * GIB };
  assert.equal(fleet.freeForJobs(built() as never, 0), 6 * GIB);
  assert.equal(fleet.freeForJobs(built({ jobs: [running] }) as never, 0), 3 * GIB);
  assert.equal(fleet.freeForJobs(built({ jobs: [{ ...running, state: "waiting" }] }) as never, 0), 6 * GIB);
  assert.equal(fleet.freeForJobs(built({ ram_free: GIB }) as never, 0), 0);
  const reserved = { until: 100, whole: true, ram: 0, vram: 0, cpus: 0 };
  assert.equal(fleet.freeForJobs(built({ reserved }) as never, 50), 0);
  assert.equal(fleet.freeForJobs(built({ reserved }) as never, 100), 6 * GIB);
  assert.equal(fleet.freeForJobs(built({ reserved: { ...reserved, whole: false } }) as never, 50), 6 * GIB);
});

test("the jobs of a worktree are listed with their project", () => {
  const folders = ["/r/skep", "/r/skep.worktrees/feat/a", "/r/other", "/r/skep.worktrees", "/r/skep/.worktrees/b"];
  assert.deepEqual(folders.map(fleet.projectOf), ["/r/skep", "/r/skep", "/r/other", "/r/skep", "/r/skep"]);
});

test("sharing preserves filters when disabled and distinguishes all, none and selected", () => {
  const prior = { disabled: false, projects: ["host/team/*"] };
  assert.deepEqual(fleet.sharingRule(prior, true, "none", ""), { ...prior, disabled: true });
  assert.deepEqual(fleet.sharingRule(prior, false, "all", ""), { disabled: false, projects: null });
  assert.deepEqual(fleet.sharingRule(prior, false, "none", ""), { disabled: false, projects: [] });
  assert.deepEqual(fleet.sharingRule(prior, false, "list", "  host/team/*\n\nhost/team/* "), prior);
  assert.equal(fleet.sharingRule(prior, false, "list", "  "), null);
});

test("placement needs explicit projects, exact tasks and a worker in the chosen order", () => {
  const workers = ["small", "large"];
  const before = { enabled: true, balance: true, workers, projects: ["host/app"], tasks: ["check"] };
  assert.equal(fleet.placementRule(before, true, false, [], "host/app", "test"), null);
  assert.equal(fleet.placementRule(before, true, false, workers, " ", "test"), null);
  assert.equal(fleet.placementRule(before, true, false, workers, "host/app", ""), null);
  assert.deepEqual(fleet.placementRule(before, true, false, workers, " host/app\nhost/app ", " tool   target\n tool target\n\ncheck"), {
    enabled: true, balance: false, workers, projects: ["host/app"], tasks: ["tool target", "check"],
  });
  assert.deepEqual(fleet.placementRule(before, false, false, [], "bad origin", "/invalid"), {
    enabled: false, balance: true, workers, projects: ["host/app"], tasks: ["check"],
  });
});

test("platforms distinguish operating systems, architectures and older reports", () => {
  assert.equal(fleet.platformName(null), "Platform unknown");
  assert.equal(fleet.platformName(built({})), "Platform unknown");
  assert.equal(fleet.platformName(built({ platform: { os: "macos", arch: "aarch64" } })), "macOS · aarch64");
  assert.equal(fleet.platformName(built({ platform: { os: "linux", arch: "x86_64" } })), "Linux · x86_64");
});

test("availability separates local machines, stale workers and partial reservations", () => {
  const takes = { projects: ["*"] };
  const reserved = { ram: GIB, until: 170, whole: false };
  const workers = [
    machine("new", null), machine("gone", { takes }, 54), machine("broken", { takes, error: "lost" }),
    machine("local"), machine("held", { takes, reserved }), machine("full", { takes, ram_free: GIB }),
    machine("busy", { takes, jobs: [{ state: "waiting" }] }), machine("ready", { takes }, 55),
  ];
  assert.deepEqual(workers.map((one) => fleet.availability(one, 100)),
    ["unavailable", "unavailable", "unavailable", "local", "reserved", "busy", "busy", "ready"]);
  assert.equal(fleet.freeForJobs(built({ reserved }), 100), 5 * GIB);
  assert.equal(fleet.freeForJobs(built({ reserved }), 170), 6 * GIB);
  assert.equal(fleet.freeForJobs(built({ reserved: { ...reserved, whole: true } }), 100), 0);
});

test("the fullest disk comes first and memory disks are left out", () => {
  const disk = (folder: string, free: number, own = {}) => ({ folder, total: 100 * GIB, free: free * GIB, kept: null, error: null, ...own });
  const found = fleet.disks([
    machine("a", { disks: [disk("/", 50), disk("/dev/shm", 1), disk("/gone", 0, { error: "no answer" })] }),
    machine("b", { disks: [disk("/", 9), disk("/usr", 9, { kept: GIB })] }),
  ]);
  assert.deepEqual(found.map(({ machine, folder, isLow }) => [machine, folder, isLow]), [["b", "/", true], ["b", "/usr", false], ["a", "/", false]]);
  assert.deepEqual(fleet.ordered(found, "name").map((disk) => disk.machine), ["a", "b", "b"]);
  assert.deepEqual(fleet.ordered(found.toReversed(), "room").map((disk) => disk.folder), ["/", "/usr", "/"]);
  assert.equal(fleet.ordered(found, "room")[0].isLow, true);
  assert.equal(fleet.systemDisk([disk("/data", 1), disk("/", 2)] as never)?.folder, "/");
  assert.equal(fleet.systemDisk([disk("/data", 1)] as never)?.folder, "/data");
});

test("what can be cleaned is added up by kind", () => {
  const kinds = fleet.byKind([{ what: "Cache", size: 1 }, { what: "Node packages", size: 5 }, { what: "Cache", size: 2 }]);
  assert.deepEqual(kinds, [["Node packages", 5], ["Cache", 3]]);
});

test("each machine keeps a look of its own", () => {
  const names = ["sunkeeper", "oddjob", "zemmour", "plain", "other", "sixth"];
  const found = looks(names);
  assert.equal(new Set([...found.values()].map(({ tint }) => tint)).size, names.length);
  assert.equal(new Set([...found.values()].map(({ glyph }) => glyph)).size, names.length);
  assert.deepEqual(looks(names.toReversed()), found);
  for (const { tint, glyph } of found.values()) assert.ok(tint >= 1 && tint <= TINTS && GLYPHS[glyph]);
});

test("an agent missing on a machine is not shown as the same", () => {
  const difference = (agent: string, item: string | null | undefined, what: string) => ({ agent, item, what, parts: [], lines: [] });
  const [claude, codex, pi] = rows({
    baseline: "a",
    baseline_at: 1,
    baseline_agents: ["Claude", "Codex"],
    machines: {
      b: { at: 1, agents: ["Claude", "Pi"], differences: [difference("Codex", null, "missing"), difference("Pi", undefined, "extra")] },
      c: { at: 1, agents: ["Claude", "Codex"], differences: [difference("Codex", "AGENTS.md", "differs")] },
    },
  } as never);
  const states = (row: typeof claude) => [...row!.cells.values()].map(({ state }) => state);
  assert.deepEqual(states(claude), ["same", "same"]);
  assert.deepEqual(states(codex), ["missing", "differs"]);
  assert.deepEqual(states(pi), ["extra", "absent"]);
});

test("a tool that fails or is absent is told apart from one never read", () => {
  const machine = (name: string, tools: object) => ({ name, seen: 1, peak: null, report: { tools } as never });
  const found = readings(
    [
      machine("a", { Kiln: { read_at: 5, error: "no answer", value: null } }),
      machine("b", { Kiln: { read_at: 5, error: null, value: null } }),
      machine("c", { Kiln: { read_at: 0, error: null, value: null } }),
      { name: "d", seen: 1, peak: null, report: null },
    ],
    "Kiln",
  );
  assert.deepEqual(problems("Kiln", found), ["Kiln fails on a: no answer.", "Kiln is not installed on b."]);
});

test("a quota without a figure still says what is wrong", () => {
  const window = (label: string, value: string, fraction: number | null) => ({ label, value, fraction });
  const row = (label: string, ...overview: object[]) => ({ label, overview });
  const gauge = (name: string, read_at: number, ...rows: object[]) =>
    ({ name, read_at, error: null, value: { rows, errors: [] } }) as never;
  const found = quotas([
    gauge("a", 5, row("Claude", window("Weekly", "10%", 0.1))),
    gauge("b", 9, row("Claude", window("Login expired", "", null)), row("Codex", window("Stale", "2h", null), window("Weekly", "40%", 0.4)), row("Cursor")),
  ]);
  assert.deepEqual(
    found.map(({ label, read_at, windows, notes }) => [label, read_at, windows.map((window) => window.label), notes]),
    [
      ["Claude", 9, [], ["Login expired"]],
      ["Codex", 9, ["Weekly"], ["Stale: 2h"]],
    ],
  );
});

test("quotas that share a name are shown once, by the fullest", () => {
  const window = (label: string, fraction: number) => ({ label, value: `${fraction * 100}%`, fraction });
  const overview = [window("Session", 0), window("Session", 0.7), window("Session", 0.2), window("Weekly", 0)];
  const gauge = { name: "a", read_at: 5, error: null, value: { rows: [{ label: "Antigravity", overview }], errors: [] } } as never;
  assert.equal(quotas([gauge], 125)[0]?.stale, false);
  assert.equal(quotas([gauge], 126)[0]?.stale, true);
  assert.equal(quotas([gauge], 4).length, 0);
  assert.deepEqual(quotas([gauge])[0]?.windows.map(({ label, fraction }) => [label, fraction]), [["Session", 0.7], ["Weekly", 0]]);
});

test("a reported text is never turned into HTML", () => {
  const files = globSync("src/**/*.{svelte,ts}");
  assert.ok(files.length > 10);
  for (const file of files) assert.doesNotMatch(readFileSync(file, "utf8"), /@html|innerHTML|insertAdjacentHTML/, file);
});

registerHooks({
  load(url, context, next) {
    if (!url.endsWith(".svelte.ts")) return next(url, context);
    const code = stripTypeScriptTypes(readFileSync(fileURLToPath(url), "utf8"));
    return { format: "module", source: compileModule(code, { filename: url }).js.code, shortCircuit: true };
  },
});

const day = (date: string, models: [string, number][], devices: [string, number][]) => ({
  date,
  tokens: models.reduce((sum, [, tokens]) => sum + tokens, 0),
  usd: 1,
  by_model: models.map(([model, tokens]) => ({ model, tokens, usd: tokens / 10 })),
  by_device: devices.map(([label, tokens]) => ({ label, tokens, usd: tokens / 10 })),
});
const past = (id: string, tokens: string[]) => ({
  id,
  points: tokens.map((tokens, index) => ({
    key: `2026-10-${String(index + 1).padStart(2, "0")}`, fraction: 0, usd: "$1.50", tokens, partial: index === 4,
  })),
});
const account = (label: string, tokens: string[], days: object[] = []) => ({
  label,
  cost: {
    weekly_history: days,
    monthly_models: [{ model: `${label}-big`, tokens: 90, usd: 9 }, { model: "other", tokens: 10, usd: 1 }],
    by_device: [{ label: "forge", tokens: 100, usd: 10 }],
  },
  history: { series: [past("90d", tokens), past("12m", tokens)] },
});
const reported = (machines: Record<string, object[]>) =>
  ({ now: 0, limits: [], machines: Object.fromEntries(Object.entries(machines).map(([name, rows]) => [name, { value: { rows } }])) }) as never;

test("the amounts of TokenGauge are read back as numbers", () => {
  assert.deepEqual(
    ["$1,651", "$50.79", "1.6B", "123.8M", "1.2K", "812", "", "none"].map(usage.amount),
    [1651, 50.79, 1.6e9, 123.8e6, 1200, 812, 0, 0],
  );
  assert.deepEqual([0, 812, 1200, 999_999, 123.8e6, 1.6e9].map(usage.tokens), ["0", "812", "1.2K", "1M", "124M", "1.6B"]);
});

test("an account that several machines report is counted once", () => {
  const all = usage.accounts(
    reported({ anvil: [account("Codex", ["1K"]), account("Unused", ["0"])], forge: [account("Codex", ["5K"]), account("Claude", ["2K"])] }),
  );
  assert.deepEqual(all.map(({ label }) => label), ["Claude", "Codex"]);
  assert.equal(usage.total(usage.slices(all, "12m", "account")).tokens, 7000);
  const uneven = usage.accounts(reported({ anvil: [account("Claude", ["1K"]), account("Codex", ["1K", "1K", "1K", "1K", "1K"])] }));
  assert.deepEqual(usage.slices(uneven, "12m", "account").map(({ isPartial }) => isPartial), [false, false, false, false, true]);
});

test("days are split by model, by machine and by account", () => {
  const all = usage.accounts(
    reported({
      forge: [
        account("Codex", ["1K"], [day("2026-10-02", [["m", 5]], [["forge", 5]]), day("2026-10-01", [["m", 3]], [["anvil", 3]])]),
        account("Claude", ["1K"], [day("2026-10-02", [["n", 7], ["other", 1]], [["forge", 8]])]),
      ],
    }),
  );
  const week = (by: usage.By) =>
    usage.slices(all, "7d", by).map(({ key, isPartial, parts }) => [key, isPartial, Object.fromEntries(parts.map(({ name, tokens }) => [name, tokens]))]);
  assert.deepEqual(week("model"), [["2026-10-01", false, { m: 3 }], ["2026-10-02", true, { m: 5, n: 7, Other: 1 }]]);
  assert.deepEqual(week("machine"), [["2026-10-01", false, { anvil: 3 }], ["2026-10-02", true, { forge: 13 }]]);
  assert.deepEqual(week("account"), [["2026-10-01", false, { Codex: 3 }], ["2026-10-02", true, { Claude: 8, Codex: 5 }]]);
  assert.deepEqual(usage.order(all, "model"), ["Claude-big", "Codex-big", "m", "n"]);
  assert.deepEqual(usage.month(all, "model").map(({ name, tokens }) => [name, tokens]), [["Claude-big", 90], ["Codex-big", 90], ["Other", 20]]);
  assert.deepEqual(usage.month(all, "machine").map(({ name, tokens }) => [name, tokens]), [["forge", 200]]);
  assert.deepEqual(usage.grouped([{ name: "m", tokens: 1, usd: 1 }, { name: "x", tokens: 2, usd: 1 }], ["m"]).map(({ name }) => name), ["m", "Other"]);
});

test("full days are compared with the full days before them", () => {
  const all = usage.accounts(reported({ forge: [account("Codex", ["1K", "1K", "2K", "1K", "9K"])] }));
  assert.equal(usage.change(all, 2, "tokens"), 0.5);
  assert.equal(usage.change(all, 3, "tokens"), null);
});

test("the signs at the end of the lines of a chart keep apart and inside it", () => {
  const line = (name: string, ...values: (number | null)[]) => ({ name, look: "", values });
  const at = (...lines: ReturnType<typeof line>[]) => ends(lines, 0.1).map(({ name, at }) => [name, Number(at.toFixed(2))]);
  assert.deepEqual(at(line("a", 0.2, 0.5), line("b", 0.9, null), line("c", null)), [["b", 0.1], ["a", 0.5]]);
  assert.deepEqual(at(line("a", 0.5), line("b", 0.52)), [["b", 0.48], ["a", 0.58]]);
  assert.deepEqual(at(line("a", 0), line("b", 0.01), line("c", 0.02)), [["c", 0.8], ["b", 0.9], ["a", 1]]);
  const many = at(...Array.from({ length: 12 }, (_, index) => line(String(index), 0.5)));
  assert.equal(many.length, 12);
  assert.ok(many.every(([, place]) => Number(place) >= 0 && Number(place) <= 1));
});

test("the top of a chart is a round figure above the highest one", () => {
  assert.deepEqual([0, 0.7, 1, 2.4e9, 9.5, 41].map(ceiling), [1, 0.8, 1, 3e9, 10, 60]);
});

const HOUR = 3600;
const every = (hours: [number, number][]) => hours.map(([hour, used]) => ({ at: hour * HOUR, used }));

test("the forecast of a quota is the one of TokenGauge", () => {
  const told = (fraction: number, tooltip: string | null) => forecast({ fraction, tooltip } as never);
  assert.deepEqual(told(0.6, "Session · 60% used\nResets in 2h 58m · empty in 1h 31m"), { text: "Runs out in 1h 31m at this pace", isOut: true });
  assert.deepEqual(told(0.7, "Weekly · 70% used\nResets in 1h 18m · ends ~76%"), { text: "About 76% used by the reset", isOut: false });
  assert.deepEqual(told(1, null), { text: "Used up", isOut: true });
  assert.deepEqual(told(0.1, "Weekly · 10% used\nResets in 6d"), { text: "", isOut: false });
});

test("the history of a quota keeps its gaps", () => {
  assert.deepEqual(sampled(every([[1, 0.1], [2, 0.2], [7, 0.3]]), 0, 8 * HOUR, 8), [0.1, 0.2, 0.2, 0.2, null, null, 0.3, 0.3]);
  const course = (machine: string, count: number) => ({ machine, account: "Codex", window: "Weekly", points: every(Array(count).fill([1, 0.1])) });
  assert.equal(courseOf([course("anvil", 1), course("forge", 3)], "Codex", "Weekly").length, 3);
  assert.deepEqual(courseOf([], "Codex", "Weekly"), []);
});

type Answer = (status: number, body: unknown) => void;
const NOW = { now: 1_800_000_000, machines: [], attention: [] };

async function open() {
  const asked: { path: string; answer: Answer }[] = [];
  Object.assign(globalThis, {
    document: { hidden: true },
    fetch: (path: string) =>
      new Promise((resolve) => {
        const answer: Answer = (status, body) => resolve(new Response(typeof body === "string" ? body : JSON.stringify(body), { status }));
        asked.push({ path, answer });
      }),
  });
  const { hub } = await import("./src/lib/hub.svelte.ts");
  const next = (path: string) => {
    const index = asked.findIndex((request) => request.path.startsWith(path));
    assert.notEqual(index, -1, `${path} was not asked for`);
    return asked.splice(index, 1)[0]!.answer;
  };
  return { hub, next };
}

const settled = () => new Promise((resolve) => setImmediate(resolve));

test("hostname fallback chooses specific device names ahead of shorter matches", () => {
  const local = looks(["blue-macbook", "home-nas", "workstation-01", "vps-02"]);
  assert.deepEqual([...local.values()].map(item => item.glyph), ["macbook", "nas", "vm", "workstation"]);
});

test("hub symbols override hardware and unknown readings keep the browser fallback", () => {
  const local = "sun";
  const choose = (symbol: string, device: string) => deviceSymbol({ symbol, report: { device } } as never, local);
  for (const key of Object.keys(DEVICES)) {
    assert.ok(Object.hasOwn(GLYPHS, key));
    assert.deepEqual(choose("", key), { detected: key, manual: "", glyph: key });
  }
  for (const key of Object.keys(GLYPHS)) assert.equal(choose(key, "laptop").glyph, key);
  assert.deepEqual(choose("nas", "vm"), { detected: "vm", manual: "nas", glyph: "nas" });
  assert.equal(choose("constructor", "rack").glyph, "rack");
  assert.equal(choose("", "toString").glyph, local);
  assert.equal(choose("", "moon").glyph, local);
  assert.equal(deviceSymbol(machine("old"), local).glyph, local);
  assert.equal(deviceSymbol(machine("new", null), local).glyph, local);
});

test("a poll that began before a symbol change cannot undo the refreshed choice", async () => {
  const { hub, next } = await open();
  const earlier = hub.refresh();
  const answer = next("/api/state");
  const latest = hub.refresh();
  next("/api/state")(200, { ...NOW, machines: [{ name: "tower", symbol: "nas", report: null }] });
  await latest;
  next("/api/setups")(200, {});
  answer(200, NOW);
  await earlier;
  assert.equal(hub.symbols.get("tower")?.glyph, "nas");
  const leaving = hub.logOut();
  next("/api/logout")(200, {});
  await leaving;
});

test("an answer that comes after a log out is not shown", async () => {
  const { hub, next } = await open();
  const reading = hub.refresh();
  const leaving = hub.logOut();
  next("/api/logout")(200, {});
  await leaving;
  next("/api/state")(200, { now: 1_800_000_000, machines: [], attention: [] });
  await reading;
  assert.equal(hub.state, null);
  assert.equal(hub.isOut, true);
});

test("token use is read once a minute and says when it cannot be", async () => {
  const { hub, next } = await open();
  const reading = hub.refresh();
  next("/api/state")(200, NOW);
  await reading;
  const setup = next("/api/setups");
  const second = hub.refresh();
  next("/api/state")(200, NOW);
  await second;
  assert.throws(() => next("/api/setups"), /was not asked for/);
  setup(500, { error: "no setup" });
  const first = hub.loadUsage();
  next("/api/usage")(500, { error: "no usage" });
  await first;
  assert.equal(hub.usageLost, "no usage");
  await hub.loadUsage();
  assert.throws(() => next("/api/usage"), /was not asked for/);
});

test("a search shows each machine as it answers", async () => {
  const { next } = await open();
  const { finder, phrases, pieces, sessions } = await import("./src/lib/search.svelte.ts");
  assert.deepEqual(phrases('parser "last row"  x "'), ["parser", "last row", "x"]);
  const parts = (text: string) => pieces(text, ["Parser", "last row"]).map(({ text, isMatch }) => (isMatch ? `<${text}>` : text)).join("");
  assert.equal(parts("the [parser] drops a[0] and the [last] [row]"), "the <parser> drops a[0] and the <last> <row>");
  const one = (session: string, at: number) => ({ agent: "Codex", folder: "/a", session, resume: "", at, matches: 1, shown: [] });
  const value = (...found: object[]) => ({ error: null, value: { spaces: [], space: null, found, notes: [] } });

  finder.text = "parser";
  const finding = finder.find(0);
  next("/api/ask")(200, { id: "7" });
  await settled();
  next("/api/ask?id=7")(200, { machines: { anvil: value(one("a", 5)), forge: null } });
  await settled();
  assert.deepEqual(sessions(finder.replies!).map(({ machine, session }) => [machine, session]), [["anvil", "a"]]);
  assert.equal(finder.isAsking, true);
  await new Promise((resolve) => setTimeout(resolve, 5));
  next("/api/ask?id=7")(200, { machines: { anvil: value(one("a", 5)), forge: value(one("b", 9)) } });
  await finding;
  assert.equal(finder.isAsking, false);
  assert.deepEqual(sessions(finder.replies!).map(({ session }) => session), ["b", "a"]);

  const failing = finder.find(0);
  next("/api/ask")(500, { error: "no search" });
  await failing;
  assert.equal(finder.problem, "no search");
  finder.space = "work";
  const late = finder.find(0);
  finder.text = '""';
  await finder.find(0);
  assert.equal(finder.isAsking, true);
  finder.forget();
  assert.deepEqual([finder.space, finder.isAsking], ["", false]);
  next("/api/ask")(200, { id: "8" });
  await late;
  assert.equal(finder.replies, null);
});

test("a history or a comparison that cannot be read says so", async () => {
  const { hub, next } = await open();
  const reading = hub.refresh();
  next("/api/state")(200, { now: 1_800_000_000, machines: [], attention: [] });
  await reading;
  next("/api/setups")(500, { error: "no setups" });
  const first = hub.loadHistory("forge");
  next("/api/history")(500, { error: "no history" });
  await first;
  await settled();
  assert.equal(hub.setupsLost, "no setups");
  assert.deepEqual(hub.past("forge"), { hours: 24, history: null, lost: "no history" });
  hub.hours = 168;
  assert.equal(hub.past("forge"), undefined);
});

test("a baseline change wins over an older read and cannot restore data after logout", async () => {
  const { hub, next } = await open();
  const reading = hub.refresh();
  next("/api/state")(200, NOW);
  await reading;
  const previous = next("/api/setups");
  const change = hub.chooseBaseline("moor");
  await hub.chooseBaseline("ignored");
  next("/api/baseline")(200, { baseline: "moor", machines: {} });
  await change;
  previous(200, { baseline: "forge" });
  await settled();
  assert.equal(hub.setups?.baseline, "moor");
  const failed = hub.chooseBaseline("unknown");
  next("/api/baseline")(400, { error: "no setup" });
  await failed;
  assert.match(hub.setupsLost, /no setup/);
  assert.equal(hub.setups?.baseline, "moor");
  const late = hub.chooseBaseline("forge");
  const leaving = hub.logOut();
  next("/api/logout")(200, {});
  await leaving;
  next("/api/baseline")(200, { baseline: "forge" });
  await late;
  assert.equal(hub.setups, null);
  assert.equal(hub.savingBaseline, false);
});

test("a log in whose figures cannot be read says so", async () => {
  const { hub, next } = await open();
  const leaving = hub.logOut();
  next("/api/logout")(200, {});
  await leaving;
  const entering = hub.logIn("secret");
  next("/api/login")(200, {});
  await settled();
  next("/api/state")(502, "<h1>Bad gateway</h1>");
  await entering;
  assert.equal(hub.isOut, false);
  assert.equal(hub.lost, "The hub answers with error 502");
});

test("a log in that the browser does not keep says so", async () => {
  const { hub, next } = await open();
  const entering = hub.logIn("secret");
  next("/api/login")(200, {});
  await settled();
  next("/api/state")(401, { error: "log in first" });
  await assert.rejects(entering, /did not keep the log in/);
  assert.equal(hub.isOut, true);
});

test("a log out that the hub does not confirm says so and hides the figures", async () => {
  const { hub, next } = await open();
  const reading = hub.refresh();
  next("/api/state")(200, NOW);
  await reading;
  const leaving = hub.logOut();
  next("/api/logout")(502, "");
  await leaving;
  assert.equal(hub.state, null);
  assert.equal(hub.isOut, true);
  assert.equal(hub.stillIn, true);
  const again = hub.logOut();
  next("/api/logout")(401, { error: "log in first" });
  await again;
  assert.equal(hub.stillIn, false);
});

test("activity keeps the newest request and drops late replies on logout", async () => {
  const { next } = await open();
  const { past, lines, byDay } = await import("./src/lib/activity.svelte.ts");
  const now = new Date(2026, 9, 3, 12).getTime() / 1000;
  const first = past.load(now);
  const old = next("/api/activity?days=1");
  past.days = 7;
  const second = past.load(now);
  next("/api/activity?days=7")(200, { now, events: [], left_out: 3 });
  await second;
  old(500, { error: "late" });
  await first;
  assert.equal(past.lost, null);
  assert.equal(past.activity?.left_out, 3);
  await past.load(now + 1);
  assert.throws(() => next("/api/activity"), /was not asked for/);
  past.days = 30;
  const failed = past.load(now + 2);
  assert.equal(past.activity, null);
  next("/api/activity?days=30")(500, { error: "unreadable" });
  await failed;
  assert.equal(past.lost, "unreadable");
  const logs = past.readLogs();
  next("/api/ask")(200, { id: "4" });
  await settled();
  const reply = (at: number) => ({ error: null, value: { notes: [], entries: [{ at, from: "skep", is_bad: false, text: "ready" }] } });
  next("/api/ask?id=4")(200, { machines: { tower: reply(now - 86400), leaf: reply(now) } });
  await logs;
  const rows = lines(past.log.replies!);
  assert.deepEqual(rows.map(({ machine }) => machine), ["leaf", "tower"]);
  assert.deepEqual(byDay(rows, now).map(([day]) => day), ["Today", "Yesterday"]);
  const late = past.load(now + 60);
  past.forget();
  next("/api/activity")(200, { now, events: [], left_out: 1 });
  await late;
  assert.deepEqual([past.days, past.lost, past.activity, past.log.replies], [1, null, null, null]);
});

test("inventory counts distinguish empty lists from failed reads in both agents", async () => {
  const { hasInventory, validTime } = await import("./src/lib/inspect.ts");
  for (const bad of [0, -1, 1.1, "1", null, Infinity, 8_640_000_000_001]) assert.equal(validTime(bad), false);
  assert.equal(validTime(1_800_000_000), true);
  assert.equal(hasInventory({ packages: [], error: null }), true);
  assert.equal(hasInventory({ packages: [], error: "pacman failed" }), false);
  assert.equal(hasInventory({ error: "pacman failed" }), false);
  assert.equal(hasInventory({ tools: {} }), false);
});

test("packages are compared between machines that share a package manager", async () => {
  const { comparable, differing, packages, search } = await import("./src/lib/inspect.ts");
  const stocks = [
    { machine: "a", found: { manager: "pacman", packages: ["curl 8.1", "git 2.4", "libgit 1.0", "vi 9"] } },
    { machine: "b", found: { manager: "pacman", packages: ["curl 8.2", "git 2.4", "python 3.1", "python 3.2"] } },
    { machine: "c", found: { manager: "brew", packages: ["git 2.5"] } },
    { machine: "d", found: {} },
  ];
  const all = packages(stocks);
  assert.deepEqual(all.map(({ name }) => name), ["curl", "git", "libgit", "python", "vi"]);
  assert.deepEqual({ ...all[1].versions }, { a: "2.4", b: "2.4", c: "2.5" });
  assert.equal(all[3].versions.b, "3.1, 3.2");
  assert.deepEqual(comparable(stocks).map(({ machine }) => machine), ["a", "b"]);
  assert.deepEqual(all.map((one) => differing(one, stocks)), [["a", "b"], [], [], [], []]);
  const names = (text: string) => search(all, text).map(({ name }) => name);
  assert.deepEqual([names(" GIT "), names("i"), names("8.2"), names("nothing")], [["git", "libgit"], ["git", "libgit", "vi"], ["curl"], []]);
  assert.deepEqual(search(packages([stocks[0]]), "8.2"), []);
  assert.deepEqual(packages([]), []);
});

test("proxy links keep keys out of URLs", async () => {
  const { proxyPage } = await import("./src/lib/inspect.ts");
  assert.equal(proxyPage("https://remuda.example.org/"), "https://remuda.example.org/#/proxy");
  assert.equal(proxyPage("http://127.0.0.1:7429"), "http://127.0.0.1:7429/#/proxy");
  for (const bad of ["", "http://box", "https://user@box", "https://box?key=x", "https://box/#x", "https://box/path", "javascript:void(0)"]) {
    assert.equal(proxyPage(bad), null);
  }
});

test("older ended jobs stay listed only while the newest page reaches them", async () => {
  const { renew } = await import("./src/lib/ended.svelte.ts");
  const page = (next: number | null, ...ats: number[]) => ({ next, jobs: ats.map((at) => ({ at, machine: "a", run: null })) });
  const ats = (list: { jobs: { at: number }[]; next: number | null }) => [list.next, ...list.jobs.map(({ at }) => at)];
  assert.deepEqual(ats(renew(null, page(8, 9, 8))), [8, 9, 8]);
  assert.deepEqual(ats(renew(page(3, 9, 8, 5, 3), page(9, 10, 9))), [3, 10, 9, 8, 5, 3]);
  assert.deepEqual(ats(renew(page(3, 9, 8, 3), page(10, 11, 10))), [10, 11, 10]);
  assert.deepEqual(ats(renew(page(3, 9, 3), page(null, 9))), [null, 9]);
  assert.deepEqual(ats(renew(page(8, 9, 8), page(8, 9, 8))), [8, 9, 8]);
  assert.deepEqual(ats(renew(page(3, 9), page(null))), [null]);
});

test("ended jobs are read on from where the list stops", async () => {
  const { EndedJobs } = await import("./src/lib/ended.svelte.ts");
  const asked: string[] = [];
  let answer: () => Response = () => Response.json({ jobs: [{ at: 9, machine: "a", run: null }], next: 9 });
  globalThis.fetch = (async (url: string) => (asked.push(url), answer())) as typeof fetch;
  const past = new EndedJobs();
  await past.open("a", true);
  answer = () => Response.json({ jobs: [{ at: 4, machine: "a", run: null }], next: null });
  await past.more();
  await past.more();
  assert.deepEqual(asked, ["/api/ended?machine=a&killed=1", "/api/ended?machine=a&killed=1&before=9"]);
  assert.deepEqual(past.list?.jobs.map(({ at }) => at), [9, 4]);
  answer = () => Response.json({ error: "no" }, { status: 500 });
  await past.open("a", true);
  assert.equal(asked.at(-1), "/api/ended?machine=a&killed=1&since=4");
  assert.equal(past.list?.jobs.length, 2);
  assert.ok(past.lost);
  let reply = (_: Response) => {};
  globalThis.fetch = ((url: string) => (asked.push(url), new Promise((resolve) => (reply = resolve)))) as typeof fetch;
  past.list = { jobs: [{ at: 90009, machine: "a", run: null }, { at: 9, machine: "a", run: null }], next: 9 };
  const older = past.more();
  await past.open("a", true);
  const count = asked.length;
  reply(Response.json({ jobs: [{ at: 4, machine: "a", run: null }], next: null }));
  await new Promise((resolve) => setTimeout(resolve));
  assert.deepEqual([asked.length, asked.at(-1)], [count + 1, "/api/ended?machine=a&killed=1&since=9"]);
  reply(Response.json({ jobs: [{ at: 90009, machine: "a", run: null }, { at: 9, machine: "a", run: null }], next: 9 }));
  await older;
  assert.deepEqual(past.list?.jobs.map(({ at }) => at), [90009, 9, 4]);
  globalThis.fetch = (async () => answer()) as unknown as typeof fetch;
  await past.open("", false);
  assert.equal(past.list, null);
});

test("controls need a fresh report and a visible preference", async () => {
  const { hub } = await open();
  const { canClean, canSync, enabled } = await import("./src/lib/actions.svelte.ts");
  const worker = machine("forge", { takes: { projects: ["*"] }, controls: true, paused: true }, 55);
  assert.equal(fleet.availability(worker, 100), "paused");
  for (const source of ["Battery", "Unknown", "AC"]) {
    const laptop = machine("laptop", { controls: true, takes: { projects: ["*"] }, require_ac: true, power: { source } });
    hub.state = { now: 100, attention: [], machines: [laptop] };
    hub.now = 100;
    assert.equal(enabled("laptop"), true);
    assert.equal(fleet.currentReport(laptop, 146), null);
    assert.equal(fleet.availability(laptop, 100), source === "AC" ? "ready" : "unavailable");
  }
  hub.state = { now: 100, attention: [], machines: [worker] };
  hub.now = 100;
  assert.equal(enabled("forge"), true);
  assert.equal(enabled("other"), false);
  assert.equal(canClean("forge"), false);
  hub.state = { ...hub.state, machines: [{ ...worker, report: { ...worker.report!, cleanup: true } }] };
  assert.equal(canClean("forge"), true);
  hub.now = 101;
  assert.equal(enabled("forge"), false);
  assert.equal(canClean("forge"), false);
  hub.state = null;
  const part = { name: "model", found: "small", wanted: "large" };
  assert.equal(canSync("Codex", "config.toml", part), true);
  assert.equal(canSync("Claude Code", "settings.json", { ...part, wanted: "hidden #01234567" }), false);
  assert.equal(canSync("Codex", "config.toml", { ...part, name: "approval_policy" }), false);
  assert.equal(canSync("OpenCode", "opencode.json", { ...part, found: null }), false);
});

test("actions are posted once and a dismissed request ignores late replies", async () => {
  const { next } = await open();
  const { Asking } = await import("./src/lib/asking.svelte.ts");
  const request = new Asking<boolean>();
  const pending = request.send({ kind: "pause", machine: "forge" }, 1, true);
  next("/api/action")(200, { id: "abc" });
  await settled();
  request.forget();
  const following = request.send({ kind: "resume", machine: "moor" }, 1, true);
  next("/api/action")(200, { id: "another" });
  await settled();
  next("/api/ask?id=another")(200, { machines: { moor: { value: true } } });
  await following;
  next("/api/ask?id=abc")(200, { machines: { forge: { value: true } } });
  await pending;
  assert.deepEqual(request.replies, { moor: { value: true } });
  assert.equal(request.isAsking, false);
});

test("a Mac job keeps its full start identifier through the browser", async () => {
  const { Asking } = await import("./src/lib/asking.svelte.ts");
  const calls: string[] = [];
  globalThis.fetch = async (path, init) => {
    if (path === "/api/action") {
      calls.push(JSON.parse(String(init?.body)).started);
      assert.equal(new Headers(init?.headers).get("X-Skep-Action"), "control");
      return Response.json({ id: "job" });
    }
    return Response.json({ machines: { forge: { value: true } } });
  };
  const id = "17048944059592619554";
  const worker = machine("forge", { jobs: [{ pid: 501, started: id, state: "running" }] });
  const [job] = fleet.jobs(JSON.parse(JSON.stringify([worker])));
  await new Asking<boolean>().send({ kind: "stop", machine: job!.machine, pid: job!.pid, started: job!.started }, 1, true);
  assert.deepEqual(calls, [id]);
});

test("machine identity survives a new neighbour and a reload, even for custom looks", async (t) => {
  const { remember, layout, saveLayout, updateIdentity } = await import("./src/lib/look.ts");
  const entries = new Map<string, string>();
  const original = Object.getOwnPropertyDescriptor(globalThis, "localStorage");
  t.after(() => {
    if (original) Object.defineProperty(globalThis, "localStorage", original);
    else Reflect.deleteProperty(globalThis, "localStorage");
  });
  const value = { getItem: (id: string) => entries.get(id), setItem: (id: string, text: string) => entries.set(id, text) };
  Object.defineProperty(globalThis, "localStorage", { value, configurable: true });
  assert.equal(layout(), "list");
  saveLayout("grid");
  assert.equal(layout(), "grid");
  const initial = looks(["mini", "gpu", "rack"]);
  assert.deepEqual([...initial.values()].map(({ glyph }) => glyph), ["chip", "mini", "rack"]);
  assert.deepEqual(looks(["a", "mini", "gpu", "rack"]).get("rack"), initial.get("rack"));
  const chosen = { tint: 6, glyph: "tower", favourite: true };
  remember("rack", chosen);
  assert.deepEqual(looks(["rack"]).get("rack"), chosen);
  updateIdentity("rack", initial.get("rack")!, { tint: 2 });
  assert.deepEqual(looks(["rack"]).get("rack"), { ...chosen, tint: 2 });
  assert.ok(!JSON.stringify([...entries]).includes("skep.look.rack"));
  const write = value.setItem;
  value.setItem = () => { throw new Error("storage full"); };
  const recoloured = updateIdentity("rack", chosen, { tint: 4 });
  const changed = updateIdentity("rack", recoloured, { glyph: "mini" });
  assert.deepEqual(changed, { tint: 4, glyph: "mini", favourite: true });
  value.setItem = write;
  updateIdentity("rack", changed, { favourite: false });
  assert.deepEqual(looks(["rack"]).get("rack"), { tint: 4, glyph: "mini", favourite: false });
  updateIdentity("rack", changed, { group: "Office", role: "Builder" });
  updateIdentity("rack", chosen, { tint: 5 });
  assert.deepEqual(looks(["rack"]).get("rack"), { tint: 5, glyph: "mini", favourite: false, group: "Office", role: "Builder" });
  updateIdentity("rack", chosen, { group: "", role: "" });
  assert.equal(looks(["rack"]).get("rack")?.group, undefined);
  remember("rack", { tint: 230, glyph: "constructor" });
  assert.equal(looks(["rack"]).get("rack")?.glyph, "rack");
  Object.defineProperty(globalThis, "localStorage", { get() { throw new Error("blocked"); }, configurable: true });
  assert.equal(layout(), "list");
  assert.deepEqual(looks(["a", "rack"], initial).get("rack"), initial.get("rack"));
});

test("the browser remembers only known themes and tolerates blocked storage", async (t) => {
  const { chooseTheme, restoreTheme, themes } = await import("./src/lib/theme.ts");
  const saved = new Map<string, string>();
  const root = { dataset: { theme: "" } };
  const globals = {
    document: { documentElement: root },
    localStorage: { getItem: (key: string) => saved.get(key), setItem: (key: string, value: string) => saved.set(key, value) },
  };
  for (const [name, value] of Object.entries(globals)) {
    const original = Object.getOwnPropertyDescriptor(globalThis, name);
    Object.defineProperty(globalThis, name, { value, configurable: true });
    t.after(() => {
      if (original) Object.defineProperty(globalThis, name, original);
      else Reflect.deleteProperty(globalThis, name);
    });
  }
  assert.equal(restoreTheme(), "System");
  for (const name of themes) {
    chooseTheme(name);
    assert.equal(root.dataset.theme, name);
    assert.equal(restoreTheme(), name);
  }
  saved.set("skep.theme", "Unknown");
  assert.equal(restoreTheme(), "System");
  Object.defineProperty(globalThis, "localStorage", { get() { throw new Error("blocked"); }, configurable: true });
  chooseTheme("Dusk");
  assert.equal(root.dataset.theme, "Dusk");
  assert.equal(restoreTheme(), "System");
});

test("a cleanup dialog sends only the chosen folder and forgets it on close", async () => {
  const { actions, cleanupRequest } = await import("./src/lib/actions.svelte.ts");
  const targets = [
    { path: "/app/web/node_modules", stamp: "first", size: 100 },
    { path: "/app/docs/node_modules", stamp: "second", size: 200 },
  ];
  const request = { machine: "forge", kind: "clean" as const, what: "Node packages", targets };
  actions.selected = { ...request };
  assert.equal(cleanupRequest(actions.selected), null);
  actions.selected.choice = targets[1]!.path;
  assert.deepEqual(cleanupRequest(actions.selected), {
    machine: "forge", kind: "clean", path: "/app/docs/node_modules", stamp: "second",
  });
  actions.selected = null;
  actions.selected = { ...request };
  assert.equal(cleanupRequest(actions.selected), null);
  assert.equal(cleanupRequest({ ...request, choice: "/app" }), null);
  assert.equal(cleanupRequest({ ...request, targets: targets.slice(0, 1) })?.stamp, "first");
  actions.selected = null;
});

test("an action belongs to its machine until confirmed, even across a storage refresh", async () => {
  const { hub, next } = await open();
  const { actions, current, running, submit, withPendingCleanup, forgetActions } = await import("./src/lib/actions.svelte.ts");
  const targets = [{ path: "/app/node_modules", stamp: "123", size: 100 }];
  const place = { folder: "/app", what: "Node packages", used: 2, size: 100, targets };
  const clean = { machine: "forge", kind: "clean" as const, what: place.what, targets, place };
  const machines = ["forge", "moor"].map((name) => machine(name, { controls: true, cleanup: true }, 99));
  hub.now = 100;
  hub.lost = null;
  hub.state = { now: 100, attention: [], machines };
  const pending = submit(clean);
  assert.ok(pending);
  assert.equal(submit(clean), undefined);
  assert.equal(current(clean), pending);
  assert.equal(running("forge"), pending);
  assert.equal(withPendingCleanup(machines).length, 1);
  assert.equal(withPendingCleanup(machines.slice(1)).length, 0);
  assert.equal(submit({ machine: "forge", kind: "pause" }), undefined);
  next("/api/action")(200, { id: "del" });
  await settled();
  const other = submit({ machine: "moor", kind: "pause" });
  next("/api/action")(409, { error: "Already paused" });
  next("/api/ask?id=del")(200, { machines: { forge: { value: true } } });
  await settled();
  assert.equal(other?.problem, "Already paused");
  assert.equal(running("forge"), undefined);
  assert.equal(withPendingCleanup(machines).length, 0);
  assert.equal(submit(clean), undefined);
  submit({ machine: "moor", kind: "resume" });
  forgetActions();
  next("/api/action")(200, { id: "expired" });
  await settled();
  assert.equal(actions.tasks.length, 0);
  hub.state = null;
});

test("quota history follows the latest machine and projects only a reported forecast", async () => {
  const { projection, seconds } = await import("./src/lib/limits.ts");
  const weekly = { machine: "forge", account: "Codex", window: "Weekly", points: every([[1, 0], [2, .5]]) };
  const newer = { ...weekly, machine: "moor", points: every([[2, .25]]) };
  assert.deepEqual(courseOf([weekly, newer], "Codex", "Weekly", "moor"), newer.points);
  assert.deepEqual(courseOf([weekly], "Codex", "Weekly", "moor"), []);
  assert.equal(seconds("in 1d 3h 2m"), 27 * HOUR + 120);
  assert.equal(seconds("tomorrow"), null);
  const window = { fraction: .5, label: "Weekly", value: "50%", marker: null, reset: "2h" };
  assert.equal(projection(window), null);
  assert.equal(projection({ ...window, tooltip: "Weekly · ends ~35%" }), null);
  assert.deepEqual(projection({ ...window, tooltip: "Weekly · ends ~76%" }), { after: 7200, used: .76, reset: 7200 });
  assert.deepEqual(projection({ ...window, tooltip: "Weekly · empty in 45m" }), { after: 2700, used: 1, reset: 7200 });
});

test("drain uses measured intervals and leaves gaps at resets and outages", async () => {
  const { series } = await import("./src/lib/limits.ts");
  const points = every([[0, .25], [.5, .5], [1, .5], [2, .25], [5, .5], [5.5, .75]]);
  assert.deepEqual(series(points, 0, 6 * HOUR, "drain", 6), [.25, null, null, null, null, .5]);
  assert.deepEqual(series(points, 0, 2 * HOUR, "left", 2), [.5, .75]);
  assert.deepEqual(series(points, 0, 2 * HOUR, "used", 2), [.5, .25]);
  assert.deepEqual(series([], 0, HOUR, "drain", 1), [null]);
});

test("the setup inventory counts installed files separately from missing files and repository drift", async () => {
  const { overview, settingLabel } = await import("./src/lib/agents.ts");
  const instruction = { agent: "Codex", item: "AGENTS.md", unreadable: false };
  const skill = { agent: "Shared", item: "skills/build", unreadable: false };
  const [base, other] = overview({
    baseline: "forge", baseline_at: 4, baseline_agents: ["Codex", "Shared"],
    inventory: {
      forge: { files: [instruction, skill], repositories: {} },
      moor: { files: [{ ...instruction, unreadable: true }], repositories: { skills: { checkout: "Behind", "skills/build": "Missing" } } },
    },
    machines: { moor: { at: 5, agents: ["Codex"], differences: [{ agent: "Shared", what: "missing", parts: [], lines: [] }] } },
  });
  assert.equal(base!.changes.length, 0);
  assert.equal(other!.changes.length, 2);
  assert.equal(other!.list[0]!.item, "skills/build");
  assert.deepEqual(other!.counts[2], { title: "Skills", total: 0, differences: 1 });
  assert.deepEqual(other!.issues, [["skills/build", "Missing"]]);
  assert.equal(settingLabel("model_reasoning_effort"), "Reasoning effort");
});

test("a pending tool update is tied to the exact version and blocks another update on that machine", async () => {
  const { hub, next } = await open();
  const { current, submit, forgetActions } = await import("./src/lib/actions.svelte.ts");
  hub.now = 100;
  hub.lost = null;
  hub.state = { now: 100, attention: [], machines: [machine("moor", { controls: true }, 99)] };
  const target = { machine: "moor", kind: "update" as const, tool: "TailGauge", version: "1.0.0", available: "1.1.0", checked_at: 99 };
  const pending = submit(target);
  assert.equal(pending?.subject, "TailGauge 1.0.0 → 1.1.0");
  assert.equal(current(target), pending);
  assert.equal(current({ ...target, version: "2.0" }), undefined);
  assert.equal(submit({ ...target, tool: "Veil" }), undefined);
  next("/api/action")(200, { id: "update" });
  await settled();
  next("/api/ask?id=update")(200, { machines: { moor: { value: true } } });
  await settled();
  assert.equal(pending?.finished, 100);
  forgetActions();
  hub.state = null;
});

test("quota countdowns expire with the reading, even if the usage request has failed", async () => {
  const { outlook } = await import("./src/lib/limits.ts");
  const window = { fraction: .5, label: "Session", value: "50%", marker: null, reset: "1h", tooltip: "Session · empty in 15m" };
  assert.deepEqual(outlook(window, 600, false), { reset: "50m", projected: true, isOut: true, text: "Runs out in 5m at this pace" });
  assert.equal(outlook(window, 900, false)?.projected, false);
  assert.equal(outlook(window, 1800, false)?.text, "");
  assert.equal(outlook(window, 3600, false), null);
  assert.equal(outlook({ ...window, reset: "0m" }, 0, false), null);
  assert.equal(outlook({ ...window, reset: null }, 0, false)?.reset, null);
  assert.equal(outlook({ ...window, reset: "1d" }, 7201, false), null);
  assert.equal(outlook(window, 0, true), null);
});

test("older hubs can report matching setups without file inventories", async () => {
  const { overview, category } = await import("./src/lib/agents.ts");
  const fleet = overview({ baseline: "forge", baseline_at: 4, baseline_agents: ["OpenCode"],
    machines: { moor: { at: 5, agents: ["OpenCode"], differences: [] } } });
  assert.equal(fleet[1]!.matches, true);
  assert.equal(fleet[1]!.counts[0]!.total, undefined);
  assert.equal(category("opencode.jsonc"), "Settings");
});

test("matching installations can both be behind, four upgrades across fifteen tools", async () => {
  const { hub } = await open();
  const { updateTargets, forgetActions } = await import("./src/lib/actions.svelte.ts");
  const { preview } = await import("./src/lib/inspect.ts");
  const names = ["sun", "dragon", "third"];
  hub.now = 2000;
  hub.lost = null;
  hub.state = { now: hub.now, attention: [], machines: names.map((name) => machine(name, { controls: true }, 1999)) };
  const latest = { skep: "0.8.0", Remuda: "0.58.0", TokenGauge: "0.72.0", Kiln: "1.11.0", TailGauge: "1.2.0" };
  const plan = names.flatMap((name, i) => {
    const tools = { ...latest, ...(i < 2 ? { Kiln: "1.10.1" } : { Remuda: "0.50.2", TokenGauge: "0.68.0" }) };
    const releases = Object.fromEntries(Object.entries(latest).map(([key, target]) => {
      const current = tools[key as keyof typeof tools];
      return [key, { checked_at: 1999, status: current === target ? "current" : "available", latest: target, current }];
    }));
    return updateTargets(name, { tools, releases });
  });
  assert.deepEqual(plan.map(({ machine, tool, version, available }) => [machine, tool, version, available]), [
    ["sun", "Kiln", "1.10.1", "1.11.0"], ["dragon", "Kiln", "1.10.1", "1.11.0"],
    ["third", "Remuda", "0.50.2", "0.58.0"], ["third", "TokenGauge", "0.68.0", "0.72.0"],
  ]);
  const check = { current: "1.10.1", latest: "1.11.0", checked_at: 1999, status: "available" };
  const report = (change = {}) => ({ tools: { Kiln: "1.10.1" }, releases: { Kiln: { ...check, ...change } } });
  assert.equal(preview(report(), "Kiln", 2000).url, "https://github.com/Arzaroth/Kiln/releases/tag/v1.11.0");
  for (const change of [{ checked_at: 1100 }, { checked_at: 2001 }, { current: "1.10.0" }, { latest: "1.9.9" },
      { latest: "1.10.1" }, { latest: "1.11.0?x" }, ...["failed", "current", "unknown", "stale", "unsupported", "managed"].map(status => ({ status }))])
    assert.deepEqual(updateTargets("sun", report(change)), []);
  assert.deepEqual(updateTargets("sun", { ...report(), reported_at: 1000 }), []);
  forgetActions();
  hub.state = null;
});

test("doctor output cannot inject a diagnostic or an executable remedy", async () => {
  const { serviceDetails } = await import("./src/lib/inspect.ts");
  const diagnosis = { cause: "versions", running: "0.55.0", installed: "0.58.0", remedy: "restart" };
  const warning = serviceDetails({ service: "warn", diagnosis });
  assert.match(warning.cause, /0.55.0.*0.58.0/);
  assert.match(warning.remedy, /Restart the Remuda service/);
  const hostile = serviceDetails({ service: "private", diagnosis: { ...diagnosis, running: "<img>", remedy: "private" } });
  assert.doesNotMatch(JSON.stringify(hostile), /img|private/);
  assert.match(serviceDetails({ service: "warn" }).cause, /no further/);
});

test("only proven aliases of the same missing skill share one change", async () => {
  const { overview } = await import("./src/lib/agents.ts");
  const files = ["Shared", "Claude Code", "Codex", "OpenCode", "Pi", "Gemini"].map((agent, i) =>
    ({ agent, item: "skills/voice", shared: i > 0 && i < 5, unreadable: agent === "Pi" }));
  const [, other] = overview({ baseline: "a", baseline_at: 1, baseline_agents: [],
    inventory: { a: { files, repositories: {} }, b: { files: [], repositories: {} } },
    machines: { b: { at: 2, agents: [], differences: files.map((file) => ({ ...file, what: "missing", parts: [], lines: [] })) } } });
  assert.equal(other!.list.length, 6);
  assert.equal(other!.changes.length, 3);
  assert.deepEqual(other!.changes.find((file) => file.agent === "Shared")!.aliases, ["Claude Code", "Codex", "OpenCode"]);
  assert.ok(other!.changes.some((file) => file.unreadable));
  const sharedOnly = other!.list.filter((file) => file.agent === "Shared");
  assert.doesNotMatch(handoff("b", "a", sharedOnly), /Codex/);
  assert.equal(handoff("b", "a", other!.changes).match(/Codex/g)?.length, 1);
  assert.equal(handoff("b", "a", other!.list).match(/Codex/g)?.length, 1);
});

test("installed-only reports from older agents cannot confirm upgrades", async () => {
  const { preview } = await import("./src/lib/inspect.ts");
  const reply = { tools: { skep: "1.2.0", Veil: "1.1.0" }, updatable: ["Veil"] };
  assert.equal(preview(reply, "Veil", 100).label, "Not checked");
  assert.equal(preview({ ...reply, reported_at: 12 }, "Veil", 100).available, "");
});

test("a setup command carries only the chosen local permissions and a one-time code", async () => {
  const { setupCommand } = await import("./src/lib/setup.ts");
  const code = "a".repeat(64), origin = "https://hub.example.org:7077";
  const report = setupCommand(origin, code, "linux", true, true, true, true);
  assert.match(report, /linux report packages$/);
  assert.ok(report.startsWith("printf") && report.includes(origin) && report.includes("/setup.sh"));
  assert.match(setupCommand(origin, code, "mac", false, false, true, true), /mac trusted none$/);
  assert.match(setupCommand(origin, code, "mac", false, true, true, true), /mac trusted cleanup$/);
  assert.equal(setupCommand("https://127.0.0.1", code, "linux", false, false, false, false), "");
  assert.equal(setupCommand("https://[::1]", code, "linux", false, false, false, false), "");
  assert.equal(setupCommand("http://hub", code, "linux", false, false, false, false), "");
  assert.equal(setupCommand(origin + "';ls", code, "linux", false, false, false, false), "");
  assert.equal(setupCommand(origin, "wrong", "linux", false, false, false, false), "");
});

test("dotfiles plans bind clean checkouts to their machine, branch, upstream and commit", async () => {
  const { hub, next } = await open();
  const { dotfiles, dotfilesTargets, updateMany, running, actions, forgetActions } = await import("./src/lib/actions.svelte.ts");
  const { position } = await import("./src/lib/inspect.ts");
  hub.now = 100;
  hub.lost = null;
  hub.state = { now: 100, attention: [], machines: ["moor", "forge", "bay"].map((name) =>
    machine(name, { controls: name !== "bay" }, 99)) };
  const clean = { branch: "main", head: "a".repeat(40), upstream: "origin/main", dirty: false, ahead: 0, behind: 0 };
  for (const change of [{ dirty: true }, { ahead: 2, behind: 3 }, { upstream: "" }, { branch: "(detached)" }, { behind: null }]) {
    assert.deepEqual(dotfilesTargets("moor", { ...clean, ...change }), []);
  }
  assert.deepEqual(dotfilesTargets("bay", clean), []);
  assert.deepEqual(dotfilesTargets("moor", undefined), []);
  assert.equal(position({ ...clean, ahead: 2, behind: 3 }), "Diverged · 2 ahead, 3 behind");
  assert.equal(position({ ...clean, behind: null }), "Unknown");
  assert.equal(position({ ...clean, upstream: "" }), "No upstream");
  const plan = [dotfilesTargets("moor", clean), dotfilesTargets("forge", { ...clean, behind: 1 })];
  assert.deepEqual(plan[0], [{ kind: "update", tool: "Dotfiles", machine: "moor", version: clean.head, stamp: "main origin/main" }]);
  const revision = dotfiles.revision;
  assert.ok(updateMany(plan));
  assert.deepEqual(dotfilesTargets("moor", clean), []);
  next("/api/action")(200, { id: "m" });
  next("/api/action")(409, { error: "Diverged" });
  await settled();
  next("/api/ask?id=m")(200, { machines: { moor: { value: true } } });
  await settled();
  assert.equal(dotfiles.revision, revision + 2);
  assert.equal(running("moor"), undefined);
  assert.deepEqual(actions.updates, []);
  assert.equal(actions.tasks.find((t) => t.target.machine === "forge")?.problem, "Diverged");
  assert.equal(dotfilesTargets("moor", { ...clean, branch: "next" }).length, 1);
  forgetActions();
  hub.state = null;
});

test("a second upgrade cannot leave the queue after its preview expires", async () => {
  const { hub, next } = await open();
  const { running, updateTargets, updateMany, forgetActions } = await import("./src/lib/actions.svelte.ts");
  hub.now = 999;
  hub.lost = null;
  hub.state = { now: hub.now, attention: [], machines: [machine("moor", { controls: true }, 995)] };
  const offer = { current: "1.0.0", latest: "1.1.0", status: "available", checked_at: 100 };
  const stock = { tools: { skep: offer.current, Kiln: offer.current }, releases: { skep: offer, Kiln: offer } };
  const steps = updateTargets("moor", stock);
  assert.equal(steps.length, 2);
  assert.equal(steps[1]!.checked_at, 100);
  assert.ok(updateMany([steps]));
  const task = running("moor")!;
  next("/api/action")(200, { id: "step" });
  await settled();
  hub.now = 1000;
  next("/api/ask?id=step")(200, { machines: { moor: { value: true } } });
  await settled();
  assert.match(task.problem, /expired/);
  assert.equal(task.attempted, 1);
  assert.throws(() => next("/api/action"));
  forgetActions();
  hub.state = null;
});

test("bulk updates run serially per machine, isolate failures and abandon queued work on logout", async () => {
  const { hub, next } = await open();
  const { running, updateTargets, updateMany, forgetActions, submit } = await import("./src/lib/actions.svelte.ts");
  hub.now = 100;
  hub.lost = null;
  hub.state = { now: 100, attention: [], machines: ["moor", "forge", "vale", "pine", "loft", "bay"].map((name) =>
    machine(name, { controls: name !== "bay" }, 99)) };
  const tools = { skep: "1.1.0", TailGauge: "1.2.0", Veil: "Not installed", Extra: "3.4.0", Kiln: "1.3.0" };
  const stock = { tools, releases: Object.fromEntries(Object.entries(tools).map(([name, current]) =>
    [name, { current, latest: "4.0.0", status: "available", checked_at: 99 }])) };
  const list = (name: string) => updateTargets(name, stock);
  assert.deepEqual(list("bay"), []);
  assert.deepEqual(updateTargets("moor", { ...stock, reported_at: 20 }), []);
  assert.deepEqual(list("moor").map((tool) => tool.tool), ["skep", "Kiln", "TailGauge"]);
  const groups = ["moor", "forge", "vale", "pine", "loft"].map(list);
  assert.ok(updateMany(groups));
  assert.equal(updateMany(groups), false);
  assert.equal(submit({ machine: "loft", kind: "pause" }), undefined);
  assert.equal(running("loft")?.queued, true);
  const first = running("moor")!;
  const other = running("forge")!;
  for (const id of ["m", "f", "v", "p"]) next("/api/action")(200, { id });
  await settled();
  assert.throws(() => next("/api/action"));
  next("/api/ask?id=m")(200, { machines: { moor: { value: true } } });
  await settled();
  assert.equal(first.subject, "2 of 3 · Kiln 1.3.0 → 4.0.0");
  next("/api/action")(409, { error: "Version changed" });
  await settled();
  assert.equal(first.problem, "Version changed");
  assert.equal(first.confirmed, 1);
  assert.equal(first.attempted, 2);
  assert.deepEqual(list("moor").map((tool) => tool.tool), ["Kiln", "TailGauge"]);
  assert.equal(submit(groups[0]![0]!), undefined);
  assert.equal(running("moor"), undefined);
  assert.equal(running("loft")?.queued, false);
  next("/api/action")(200, { id: "l" });
  next("/api/ask?id=f")(200, { machines: { forge: { value: true } } });
  await settled();
  assert.equal(other.index, 1);
  const { actions, inspectedUpdates } = await import("./src/lib/actions.svelte.ts");
  actions.tasks = actions.tasks.filter((task) => task !== first);
  assert.equal(actions.updates.length, 2);
  assert.deepEqual(list("moor").map((tool) => tool.tool), ["Kiln", "TailGauge"]);
  assert.equal(inspectedUpdates([...actions.updates], { forge: { error: "timeout", value: null } }), 2);
  assert.equal(inspectedUpdates([...actions.updates], { moor: { error: null, value: stock } }), 1);
  assert.deepEqual(actions.updates.map((item) => item.machine), ["forge"]);
  const late = next("/api/action");
  forgetActions();
  late(200, { id: "late" });
  await settled();
  assert.throws(() => next("/api/ask?id=late"));
  assert.throws(() => next("/api/action"));
  hub.state = null;
});

test("the setup command verifies the release, pairs privately and enables a user service", async (t) => {
  const { setupCommand } = await import("./src/lib/setup.ts");
  const script = readFileSync(new URL("./public/setup.sh", import.meta.url), "utf8");
  for (const platform of ["linux", "mac"] as const) {
    const home = mkdtempSync(tmpdir() + "/test-install-");
    t.after(() => rmSync(home, { recursive: true, force: true }));
    const stub = (name: string, text: string) => writeFileSync(home + "/" + name, "#!/bin/bash\nset -eu\n" + text, { mode: 0o700 });
    stub("uname", platform === "mac" ? 'if [[ $1 == -m ]]; then echo arm64; else echo Darwin; fi' :
      'if [[ $1 == -m ]]; then echo x86_64; else echo Linux; fi');
    for (const tool of ["systemctl", "launchctl", "plutil"]) {
      stub(tool, 'echo "$*" >> "$HOME/services"\nif [[ $1 == -create ]]; then touch "$3"; fi');
    }
    stub("release", 'if [[ $1 == --version ]]; then echo "skep 1.0.0"; else [[ $1 == join && $2 == https://hub && $(cat) == "$TOKEN" ]]; fi');
    stub("curl", [
      'case "$*" in',
      '*setup.sh) cat "$HOME/installer"; if [[ $ANSWER == fail ]]; then exit 18; fi ;;',
      '*SHA256SUMS*) echo "$CHECKSUM  $ASSET" > "$6" ;;',
      '*download/skep-*) [[ $4 == */"$ASSET" ]] && cp "$HOME/release" "$6" ;;',
      '*api/enroll) [[ $(cat) == "$CODE" ]] && echo "$TOKEN" ;;',
      '*) exit 1 ;; esac',
    ].join("\n"));
    writeFileSync(home + "/installer", script.replace("read -r answer </dev/tty", 'answer="$ANSWER"').replace(">/dev/tty", ">/dev/null"));
    const code = "c".repeat(64), token = "b".repeat(64);
    const command = setupCommand("https://hub", code, platform, platform === "mac", true, true, true);
    const checksum = (await import("node:crypto")).createHash("sha256").update(readFileSync(home + "/release")).digest("hex");
    const run = (answer: string, sum: string) => spawnSync("bash", ["-c", command], { encoding: "utf8", env: {
      HOME: home, PATH: home + ":/usr/bin:/bin", CODE: code, TOKEN: token, CHECKSUM: sum, ANSWER: answer,
      ASSET: platform === "mac" ? "skep-macos-aarch64" : "skep-linux-x86_64",
    } });
    const recovery = home + "/.local/state/skep/pending-token";
    mkdirSync(home + "/.local/state/skep", { recursive: true });
    writeFileSync(recovery, "keep");
    assert.match(run("y", checksum).stderr, /pending-token already exists/);
    assert.equal(readFileSync(recovery, "utf8"), "keep");
    rmSync(recovery);
    assert.equal(run("fail", checksum).status, 18);
    assert.match(run("n", checksum).stderr, /Cancelled/);
    assert.match(run("y", "0".repeat(64)).stderr, /checksum mismatch/);
    const result = run("y", checksum);
    assert.equal(result.status, 0, result.stderr);
    assert.ok(!result.stdout.includes(token));
    assert.match(readFileSync(home + "/.config/skep/config.toml", "utf8"), platform === "mac" ? /share_packages = true/ : /allow_cleanup = true/);
    assert.match(readFileSync(home + "/services", "utf8"), platform === "mac" ? /bootstrap gui/ : /enable --now skep-agent/);
    assert.match(run("y", checksum).stderr, /already exists/);
  }
});

test("switching the newest machine keeps matching fleet and hub readings across resets", async () => {
  const { historyOf } = await import("./src/lib/limits.ts");
  const account = "Codex", window = "Weekly", profile = "same";
  const gauge = (name: string, read_at: number) => ({
    name, read_at, error: null, value: { profiles: { Codex: profile }, rows: [{ label: account, overview: [{ label: window, fraction: .5 }] }] },
  }) as never;
  const full = { profile, account, window, machine: "desk", points: every([[1, .91], [2, .99], [4, .15]]) };
  const trail = { profile, window, points: every([[3, .1], [4, .2], [8, .2], [9, .5]]) };
  const usage = {
    now: 9 * HOUR,
    limits: [full, { ...full, machine: "away", points: every([[9, .5]]) },
      { ...full, profile: "other", points: every([[2, .42]]) }, { ...full, profile: undefined, points: every([[2, .6]]) }],
    machines: { away: { read_at: 20, error: null, value: { rows: [], trails: [trail, trail,
      { ...trail, profile: "other", points: every([[4, .9]]) }, { ...trail, window: "Session", points: every([[4, .8]]) }] } } },
  };
  for (const latest of ["away", "desk"]) {
    const row = quotas([gauge("desk", 20), gauge("away", latest === "away" ? 21 : 19)])[0]!;
    assert.equal(row.machine, latest);
    assert.deepEqual(historyOf(usage, row, window), every([[1, .91], [2, .99], [3, .1], [4, .2], [5, .2], [6, .2], [7, .2], [8, .2], [9, .5]]));
  }
  assert.deepEqual(historyOf(usage, { label: account, machine: "desk" }, window), every([[2, .6]]));
  assert.deepEqual(historyOf(usage, { label: account, machine: "away" }, window), []);
  assert.deepEqual(historyOf(null, { label: account, machine: "desk", profile }, window), []);
});

test("separate trails and changing readings leave genuine gaps", async () => {
  const { historyOf } = await import("./src/lib/limits.ts");
  const row = { label: "Claude", machine: "away", profile: "work" };
  const trail = (points: ReturnType<typeof every>) => ({ profile: "work", window: "Session", points });
  const trails = [trail(every([[1, .2]])), trail(every([[5, .2], [9, .5], [10, 1]]))];
  const usage = { now: 9 * HOUR, limits: [], machines: { desk: { read_at: 4, error: null, value: { rows: [], trails } } } };
  const points = historyOf(usage, row, "Session");
  assert.deepEqual(sampled(points, 0, 9 * HOUR, 9), [.2, .2, .2, null, .2, .2, .2, null, .5]);
});

test("a compressed flat interval cannot overwrite or extend across a real reading", async () => {
  const { historyOf } = await import("./src/lib/limits.ts");
  const row = { label: "Codex", machine: "desk", profile: "same" };
  const trail = { profile: row.profile, window: "Weekly", points: every([[1, .2], [9, .2]]) };
  const limits = [{ ...trail, account: row.label, machine: "away", points: every([[3, .4]]) }];
  const usage = { now: 9 * HOUR, limits, machines: { desk: { read_at: 4, error: null, value: { rows: [], trails: [trail] } } } };
  assert.deepEqual(historyOf(usage, row, trail.window), every([[1, .2], [3, .4], [9, .2]]));
});

test("flat coverage belongs to the confirmed percentage at a shared timestamp", async () => {
  const { historyOf } = await import("./src/lib/limits.ts");
  const row = { label: "Codex", machine: "desk", profile: "same" };
  const trail = { profile: row.profile, window: "Weekly", points: every([[1, .2], [9, .2]]) };
  const trails = [trail, { ...trail, points: every([[1, .4]]) }, { ...trail, points: every([[5, .4]]) }];
  const usage = { now: 9 * HOUR, limits: [], machines: { desk: { read_at: 4, error: null, value: { rows: [], trails } } } };
  assert.deepEqual(historyOf(usage, row, trail.window), every([[1, .4], [5, .4], [9, .2]]));
});

test("a handoff includes scope without copying reported instructions or settings", () => {
  const change = { agent: "Shared", item: "skills/build", aliases: ["Codex", "Claude Code"], lines: ["sensitive"] };
  const task = handoff("target", "base", [change]);
  assert.match(task, /target.*base/);
  assert.match(task, /Shared.*Codex.*Claude Code.*skills\/build/);
  assert.ok(!task.includes("sensitive"));
});

test("partial mesh reports are unavailable without breaking other machines", async () => {
  const { meshReport } = await import("./src/lib/inspect.ts");
  const mesh = { grants: 0, order: ["local"], fallback: { connection: true, quota: false, unavailable: false }, peers: [] };
  assert.deepEqual(meshReport(mesh), mesh);
  const extended = { ...mesh, fallback: { ...mesh.fallback, timeout: true } };
  assert.deepEqual(meshReport(extended), mesh);
  assert.equal(meshReport({ order: ["local"] } as never), null);
  assert.equal(meshReport({ ...mesh, peers: [{ name: "test", ms: 1, capabilities: {} as never }] }), null);
});
