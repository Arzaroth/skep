import type { Report } from "./types.ts";

export interface Part {
  kind: "job" | "promised" | "held" | "other" | "free" | "kept";
  name: string;
  bytes: number;
  where?: string;
  pid?: number;
}

export interface Spot {
  x: number;
  y: number;
}

export const NAMES = {
  promised: "Promised to jobs",
  other: "Everything else",
  free: "Free for jobs",
  kept: "Stays free",
};

export const KEY: { looks: string[]; name: string }[] = [
  { looks: ["job"], name: "Used by jobs" },
  { looks: ["promised"], name: NAMES.promised },
  { looks: ["held-1", "held-2", "held-3", "held-4"], name: "Biggest other programs" },
  { looks: ["other"], name: NAMES.other },
  { looks: ["free"], name: NAMES.free },
  { looks: ["kept"], name: NAMES.kept },
];

const GIB = 2 ** 30;
const MOST_CELLS = 96;
const RADIUS = 10;
const WIDTH = Math.sqrt(3) * RADIUS;
const ROW = RADIUS * 1.5;

export function parts(
  report: Pick<Report, "ram_total" | "ram_free" | "ram_kept" | "held" | "jobs"> & Partial<Pick<Report, "reserved">>,
  now: number,
): Part[] {
  const running = report.jobs.filter((job) => job.state !== "waiting");
  const jobs = running.map((job): Part => ({
    kind: "job",
    name: job.program,
    where: job.folder,
    pid: job.pid,
    bytes: job.ram_used,
  }));
  const promised = running.reduce(
    (sum, job) => sum + (job.state === "running" ? Math.max(0, job.ram - job.ram_used) : 0),
    0,
  );
  const held = report.held.map(({ name, ram }): Part => ({ kind: "held", name, bytes: ram }));
  const used = report.ram_total - report.ram_free;
  const named = [...jobs, ...held].reduce((sum, part) => sum + part.bytes, 0);
  const extra = report.reserved && report.reserved.until > now ? (report.reserved.ram ?? 0) : 0;
  const kept = Math.min(report.ram_free, report.ram_kept + extra);
  const spoken = Math.min(report.ram_free - kept, promised);
  const rest = report.ram_free - kept - spoken;
  const isClosed = !!report.reserved?.whole && report.reserved.until > now;
  const all: Part[] = [
    ...jobs,
    { kind: "promised", name: NAMES.promised, bytes: spoken },
    ...held,
    { kind: "other", name: NAMES.other, bytes: Math.max(0, used - named) },
    { kind: "free", name: NAMES.free, bytes: isClosed ? 0 : rest },
    { kind: "kept", name: NAMES.kept, bytes: isClosed ? kept + rest : kept },
  ];
  return all.filter((part) => part.bytes > 0);
}

export function cellSize(total: number): number {
  let size = GIB;
  while (total / size > MOST_CELLS) size *= 2;
  return size;
}

export function share(parts: Pick<Part, "bytes">[], cells: number): number[] {
  const total = parts.reduce((sum, part) => sum + part.bytes, 0);
  if (total === 0) return parts.map(() => 0);
  const exact = parts.map((part) => (part.bytes / total) * cells);
  const counts = exact.map(Math.floor);
  const left = cells - counts.reduce((sum, count) => sum + count, 0);
  exact
    .map((value, index) => ({ index, rest: value - counts[index]! }))
    .sort((a, b) => b.rest - a.rest)
    .slice(0, left)
    .forEach(({ index }) => (counts[index]! += 1));
  return counts;
}

export function places(cells: number, rows: number): { spots: Spot[]; columns: number } {
  const spots = Array.from({ length: cells }, (_, index) => {
    const row = index % rows;
    return { x: Math.floor(index / rows) * WIDTH + WIDTH / 2 + (row % 2 ? WIDTH / 2 : 0), y: row * ROW + RADIUS };
  });
  return { spots, columns: Math.ceil(cells / rows) };
}

export const fieldWidth = (columns: number) => columns * WIDTH + WIDTH / 2;
export const fieldHeight = (rows: number) => (rows - 1) * ROW + 2 * RADIUS;

export function askedCells(used: number, asked: number, cell: number): { used: number; all: number } {
  const scale = Math.max(cell, asked / MOST_CELLS);
  const all = Math.max(1, Math.round(asked / scale));
  return { all, used: used > 0 ? Math.min(all, Math.max(1, Math.round(used / scale))) : 0 };
}

export function hexagon({ x, y }: Spot, radius = RADIUS): string {
  const corners = [0, 1, 2, 3, 4, 5].map((corner) => {
    const angle = (Math.PI / 3) * corner - Math.PI / 2;
    return `${(x + radius * Math.cos(angle)).toFixed(2)},${(y + radius * Math.sin(angle)).toFixed(2)}`;
  });
  return corners.join(" ");
}

export function size(bytes: number): string {
  const units: [number, string][] = [
    [2 ** 40, "TiB"],
    [GIB, "GiB"],
    [2 ** 20, "MiB"],
  ];
  const [unit, name] = units.find(([unit]) => bytes >= unit) ?? [1024, "KiB"];
  const value = bytes / unit;
  return `${value >= 100 ? Math.round(value) : Number(value.toFixed(1))} ${name}`;
}

export function short(text: string): string {
  return text.replace(/^\/(home|Users)\/[^/:]+/, "~");
}

export function span(seconds: number): string {
  const units: [number, string][] = [
    [86400, "d"],
    [3600, "h"],
    [60, "min"],
  ];
  const [unit, name] = units.find(([unit]) => seconds >= unit) ?? [1, "s"];
  return `${Math.floor(Math.max(0, seconds) / unit)} ${name}`;
}
