import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import { test } from "node:test";

import { cellSize, line, parts, places, share, short, size, span } from "./src/lib/comb.ts";
import { machinePath, read } from "./src/lib/route.ts";
import { problems, readings } from "./src/lib/tools.ts";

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

test("a comb fills from the bottom", () => {
  const { spots } = places(33);
  assert.ok(spots[0].y > spots[16].y && spots[16].y > spots[32].y);
});

test("a gap in the history stays a gap", () => {
  const points = [{ ram: 0 }, { ram: 1 }, null, { ram: 0.5 }, null];
  assert.equal(line(points, "ram", 100, 10), "M0.0 10.0h0L25.0 0.0M75.0 5.0h0");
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
  assert.deepEqual(read("/setups"), { view: "setups" });
  for (const name of ["forge", "a b", "50%", "a/b", "é"]) {
    assert.deepEqual(read(machinePath(name)), { view: "machine", name });
  }
  for (const path of ["/nothing", "/machines", "/machines/", "/machines/a/b", "/machines/%", "/quotas/a"]) {
    assert.deepEqual(read(path), { view: "nowhere" }, path);
  }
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

test("a reported text is never turned into HTML", () => {
  const files = globSync("src/**/*.{svelte,ts}");
  assert.ok(files.length > 10);
  for (const file of files) assert.doesNotMatch(readFileSync(file, "utf8"), /@html|innerHTML|insertAdjacentHTML/, file);
});
