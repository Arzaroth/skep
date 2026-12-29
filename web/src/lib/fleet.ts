import { parts } from "./comb.ts";
import type { Disk, Job, Machine, Place, Placement, Report, Sharing } from "./types.ts";

export const LATE = 60;
const WORKER_FRESH_SECONDS = 45;

export type State = "new" | "silent" | "broken" | "reserved" | "busy" | "ready";
export const STATES: Record<State, string> = {
  new: "No report yet",
  silent: "Silent",
  broken: "Cannot be read",
  reserved: "Reserved",
  busy: "Busy",
  ready: "Ready",
};

type Read = Machine & { report: Report };

export function stateOf(machine: Machine, now: number): State {
  const { report, seen } = machine;
  if (!report) return "new";
  if (now - seen > LATE) return "silent";
  if (report.error) return "broken";
  if (report.reserved && report.reserved.until > now) return "reserved";
  return report.jobs.some((job) => job.state === "running") ? "busy" : "ready";
}

export const heard = (machines: Machine[], now: number): Machine[] =>
  machines.filter((machine) => stateOf(machine, now) !== "silent");

export const readable = (machines: Machine[]): Read[] =>
  machines.filter((machine): machine is Read => machine.report !== null && !machine.report.error);

const sum = (values: number[]) => values.reduce((total, value) => total + value, 0);

export const freeForJobs = (report: Report, now: number): number =>
  parts(report, now).find(({ kind }) => kind === "free")?.bytes ?? 0;

export function platformName(report: Report | null) {
  const platform = report?.platform;
  if (!platform) return "Platform unknown";
  let system = platform.os;
  if (system === "macos") system = "macOS";
  if (system === "linux") system = "Linux";
  return [system, platform.arch].join(" · ");
}

export function sharingRule(before: Sharing, disabled: boolean, mode: "all" | "none" | "list", list: string): Sharing | null {
  if (disabled) return { disabled, projects: before.projects };
  if (mode === "all") return { disabled, projects: null };
  if (mode === "none") return { disabled, projects: [] };
  const projects = [...new Set(list.split("\n").map(line => line.trim()).filter(Boolean))];
  return projects.length ? { disabled, projects } : null;
}

export function placementRule(before: Placement, enabled: boolean, balance: boolean, workers: string[], origins: string, tasks: string): Placement | null {
  if (!enabled) return { ...before, enabled: false };
  const lines = (text: string) => [...new Set(text.split("\n").map(line => line.trim().replace(/\s+/g, " ")).filter(Boolean))];
  const projects = lines(origins);
  const exact = lines(tasks);
  if (!workers.length || !projects.length || !exact.length) return null;
  return { enabled, balance, workers, projects, tasks: exact };
}

export type Availability = "ready" | "busy" | "reserved" | "unavailable" | "local" | "paused";

export const currentReport = ({ report, seen }: Machine, now: number) =>
  report && !report.error && now - seen <= WORKER_FRESH_SECONDS ? report : null;

export function availability(machine: Machine, now: number): Availability {
  const report = currentReport(machine, now);
  if (!report) return "unavailable";
  if (!report.takes?.projects.length) return "local";
  if (report.require_ac && report.power?.source !== "AC") return "unavailable";
  if (report.paused) return "paused";
  if (report.reserved && report.reserved.until > now) return "reserved";
  if (report.jobs.length || !freeForJobs(report, now)) return "busy";
  return "ready";
}

export type Row<Value> = Value & { machine: string };

export const jobs = (machines: Machine[]): Row<Job>[] =>
  readable(machines).flatMap(({ name, report }) => report.jobs.map((job) => ({ ...job, machine: name })));

export function projectOf(folder: string): string {
  const [project = folder] = folder.split(/\/?\.worktrees(?:\/|$)/);
  return project;
}

export type DiskRow = Row<Disk> & { share: number; keeps: number; isLow: boolean };

export function disks(machines: Machine[]): DiskRow[] {
  return readable(machines)
    .flatMap(({ name, report }) =>
      report.disks
        .filter((disk) => !disk.error && disk.total > 0 && !disk.folder.startsWith("/dev/"))
        .map((disk) => {
          const keeps = disk.kept ?? report.disk_kept;
          return { ...disk, machine: name, share: 1 - disk.free / disk.total, keeps, isLow: disk.free < keeps };
        }),
    )
    .sort((a, b) => b.share - a.share);
}

export type DiskOrder = "full" | "room" | "name";

export function ordered(rows: DiskRow[], by: DiskOrder): DiskRow[] {
  return rows.toSorted((a, b) => {
    if (by === "room") return (a.free - a.keeps) - (b.free - b.keeps);
    if (by === "name") return a.machine.localeCompare(b.machine) || a.folder.localeCompare(b.folder);
    return b.share - a.share;
  });
}

export const places = (machines: Machine[]): Row<Place>[] =>
  readable(machines)
    .flatMap(({ name, report }) => (report.storage?.places ?? []).map((place) => ({ ...place, machine: name })))
    .sort((a, b) => b.size - a.size);

export function space(rows: Pick<DiskRow, "total" | "free">[]) {
  return { total: sum(rows.map((row) => row.total)), free: sum(rows.map((row) => row.free)) };
}

export function byKind(found: Pick<Place, "what" | "size">[]): [string, number][] {
  const kinds = new Map<string, number>();
  for (const { what, size } of found) kinds.set(what, (kinds.get(what) ?? 0) + size);
  return [...kinds].sort((a, b) => b[1] - a[1]);
}

export const percent = (share: number) => `${Math.round(share * 100)}%`;

export const count = (number: number, thing: string) => `${number} ${thing}${number === 1 ? "" : "s"}`;

const SYSTEM = ["/", "/usr", "/home"];

export function systemDisk(disks: Disk[]): Disk | undefined {
  const known = disks.filter((disk) => !disk.error && disk.total > 0);
  return SYSTEM.flatMap((folder) => known.filter((disk) => disk.folder === folder))[0] ?? known[0];
}

export function graphics(report: Report): { share: number; total: number; free: number } | null {
  const total = sum(report.cards.map((card) => card.total));
  const free = sum(report.cards.map((card) => card.free));
  return total ? { share: 1 - free / total, total, free } : null;
}
