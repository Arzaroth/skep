import assert from "node:assert/strict";
import { test } from "node:test";

import { cellSize, line, parts, places, share, short, size, span } from "../src/hub/page/comb.js";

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
