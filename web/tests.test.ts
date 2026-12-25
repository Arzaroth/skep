import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import { registerHooks, stripTypeScriptTypes } from "node:module";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { compileModule } from "svelte/compiler";

import { rows } from "./src/lib/agents.ts";
import { highest, trace } from "./src/lib/chart.ts";
import { cellSize, KEY, parts, places, share, short, size, span } from "./src/lib/comb.ts";
import * as fleet from "./src/lib/fleet.ts";
import { GLYPHS, looks, TINTS } from "./src/lib/look.ts";
import { machinePath, PAGES, read } from "./src/lib/route.ts";
import { services } from "./src/lib/services.ts";
import { problems, quotas, readings } from "./src/lib/tools.ts";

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
  Object.fromEntries(parts(value).map((part) => [part.name, part.bytes / GIB]));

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
  assert.equal(cellSize(62 * GIB), GIB);
  assert.equal(cellSize(65 * GIB), 2 * GIB);
  assert.equal(cellSize(512 * GIB), 8 * GIB);
});

test("the key names every colour of a comb", () => {
  const shown = parts(report);
  const looks = KEY.flatMap(({ looks }) => looks.map((look) => look.replace(/-\d$/, "")));
  assert.deepEqual([...new Set(looks)], [...new Set(shown.map((part) => part.kind))]);
  for (const part of shown.filter(({ kind }) => kind !== "job" && kind !== "held")) {
    assert.ok(KEY.some(({ name, looks }) => name === part.name && looks.includes(part.kind)));
  }
});

test("a comb fills from the bottom", () => {
  const { spots } = places(33);
  assert.ok(spots[0].y > spots[16].y && spots[16].y > spots[32].y);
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
  assert.deepEqual(read("/"), { view: "overview" });
  assert.deepEqual(read("/setups"), { view: "agents" });
  for (const page of Object.keys(PAGES)) assert.deepEqual(read(`/${page}`), { view: page });
  for (const name of ["forge", "a b", "50%", "a/b", "é"]) {
    assert.deepEqual(read(machinePath(name)), { view: "machine", name });
  }
  for (const path of ["/nothing", "/toString", "/machines/", "/machines/a/b", "/machines/%", "/quotas/a"]) {
    assert.deepEqual(read(path), { view: "nowhere" }, path);
  }
});

const built = (own: object = {}) => ({
  error: null, threads: 8, processor: 0.5, ram_total: 32 * GIB, ram_free: 8 * GIB, ram_kept: 2 * GIB, disk_kept: 10 * GIB,
  cards: [], disks: [], held: [], reserved: null, jobs: [], ended: [], tools: {}, storage: null, ...own,
});
const machine = (name: string, own: object | null = {}, seen = 100) =>
  ({ name, seen, peak: null, report: own && built(own) }) as never;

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
  assert.deepEqual(fleet.memory(machines), { total: 32 * GIB, free: 8 * GIB });
});

test("a silent machine is left out of what is counted now", () => {
  const machines = [machine("a", {}, 100), machine("b", {}, 10), machine("c", null)];
  assert.deepEqual(fleet.heard(machines, 100).map(({ name }) => name), ["a", "c"]);
  assert.deepEqual(fleet.memory(fleet.heard(machines, 100)), { total: 32 * GIB, free: 8 * GIB });
});

test("the jobs of a worktree are listed with their project", () => {
  const folders = ["/r/skep", "/r/skep.worktrees/feat/a", "/r/other", "/r/skep.worktrees", "/r/skep/.worktrees/b"];
  const groups = fleet.byProject(folders, (folder) => folder);
  assert.deepEqual(groups.map(([project, rows]) => [project, rows.length]), [["/r/skep", 4], ["/r/other", 1]]);
});

test("the fullest disk comes first and memory disks are left out", () => {
  const disk = (folder: string, free: number, own = {}) => ({ folder, total: 100 * GIB, free: free * GIB, kept: null, error: null, ...own });
  const found = fleet.disks([
    machine("a", { disks: [disk("/", 50), disk("/dev/shm", 1), disk("/gone", 0, { error: "no answer" })] }),
    machine("b", { disks: [disk("/", 9), disk("/usr", 9, { kept: GIB })] }),
  ]);
  assert.deepEqual(found.map(({ machine, folder, isLow }) => [machine, folder, isLow]), [["b", "/", true], ["b", "/usr", false], ["a", "/", false]]);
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

test("a service that fails somewhere is not shown as ready", () => {
  const kiln = (error: string | null, value: object | null) => ({ tools: { Kiln: { read_at: 5, error, value } } });
  const models = { models: [{ id: "m", loaded: true }], services: {} };
  const found = (...machines: never[]) => {
    const all = services(machines, null, null, 100);
    return Object.fromEntries(all.map(({ name, state, says }) => [name, [state, says]]));
  };
  assert.deepEqual(found(machine("a", kiln(null, models)))["Local models"], ["good", "Ready"]);
  assert.deepEqual(found(machine("a", kiln("no answer", null)))["Local models"], ["bad", "Fails on a"]);
  assert.deepEqual(found(machine("a", kiln(null, models)), machine("b", kiln("no answer", null)))["Local models"], ["warn", "Fails on b"]);
  assert.deepEqual(found(machine("a"))["Local models"], ["absent", "Not installed"]);
  assert.deepEqual(found(machine("a"), machine("b", null))["Queue"], ["warn", "Read on 1 of 2"]);
  assert.deepEqual(found()["Queue"], ["bad", "Read on 0 of 0"]);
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
