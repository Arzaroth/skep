import { parts } from "./comb.ts";
import { availability, freeForJobs, graphics, heard, platformName, readable, stateOf, systemDisk } from "./fleet.ts";
import type { Identity } from "./look.ts";
import type { Machine } from "./types.ts";

export const columns = {
  name: "Machine", ram: "RAM", free: "Free for jobs", cpu: "Processor",
  jobs: "Jobs", gpu: "GPU memory", disk: "System disk",
} as const;
export type Column = keyof typeof columns;
export type Order = { by: Column; descending: boolean };
export type Grouping = "none" | "group" | "platform";

export function summary(machines: Machine[], now: number) {
  const current = readable(heard(machines, now));
  let free = 0, threads = 0, ready = 0, largest = 0, running = 0, waiting = 0;
  for (const machine of current) {
    const { report } = machine;
    const room = freeForJobs(report, now);
    free += room;
    threads += report.threads;
    for (const job of report.jobs) {
      if (job.state === "waiting") waiting++;
      else running++;
    }
    if (availability(machine, now) === "ready") {
      ready++;
      largest = Math.max(largest, Math.min(room, report.takes?.ram ?? room));
    }
  }
  return { current, free, threads, ready, largest, running, waiting };
}

function value(machine: Machine, by: Column, now: number) {
  const { report } = machine;
  if (by === "name") return machine.name;
  if (!report || report.error || stateOf(machine, now) === "silent") return null;
  switch (by) {
    case "ram": return report.ram_total;
    case "free": return freeForJobs(report, now);
    case "cpu": return report.processor;
    case "jobs": return report.jobs.length;
    case "gpu": return graphics(report)?.free ?? null;
    case "disk": return systemDisk(report.disks)?.free ?? null;
  }
}

export function compareMachines(
  machines: Machine[], looks: Map<string, Identity>, now: number,
  search: string, status: string, platform: string, grouping: Grouping, order: Order | null,
) {
  const query = search.trim().toLowerCase();
  const grouped = new Map<string, Machine[]>();
  for (const machine of machines) {
    const look = looks.get(machine.name);
    const system = platformName(machine.report);
    if (platform && system !== platform) continue;
    if (status === "worker") {
      if (availability(machine, now) !== "ready") continue;
    } else if (status && stateOf(machine, now) !== status) continue;
    if (query && ![machine.name, look?.role, look?.group, system].some(word => word?.toLowerCase().includes(query))) continue;
    const key = grouping === "platform" ? system : grouping === "group" ? look?.group ?? "" : "";
    const rows = grouped.get(key) ?? [];
    rows.push(machine);
    grouped.set(key, rows);
  }
  return [...grouped].sort(([a], [b]) => Number(!a) - Number(!b) || a.localeCompare(b)).map(([key, rows]) => {
    if (order) {
      const values = new Map(rows.map(machine => [machine, value(machine, order.by, now)]));
      rows.sort((a, b) => {
        const x = values.get(a), y = values.get(b);
        if (x == null || y == null) return Number(x == null) - Number(y == null);
        const delta = typeof x === "string" ? x.localeCompare(String(y)) : x - Number(y);
        return order.descending ? -delta : delta;
      });
    }
    return { key, rows };
  });
}

export function fleetMemory(current: ReturnType<typeof readable>, now: number) {
  let total = 0, used = 0, promised = 0, free = 0;
  for (const { report } of current) {
    if (!(report.ram_total > 0 && report.ram_free >= 0 && report.ram_free <= report.ram_total)) return null;
    total += report.ram_total;
    let jobs = 0;
    for (const part of parts(report, now)) {
      if (part.kind === "job") jobs += part.bytes;
      if (part.kind === "promised") promised += part.bytes;
      if (part.kind === "free") free += part.bytes;
    }
    used += Math.min(jobs, Math.max(0, report.ram_total - report.ram_free));
  }
  const other = total - used - promised - free;
  if (![total, used, promised, free, other].every(bytes => Number.isSafeInteger(bytes) && bytes >= 0)) return null;
  return { total, used, promised, free, other };
}
