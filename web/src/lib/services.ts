import { count, ended, heard, jobs, percent } from "./fleet.ts";
import { dollars } from "./money.ts";
import { quotas, readings, type Reading } from "./tools.ts";
import type { Page } from "./route.ts";
import type { Machine, Setups } from "./types.ts";

export interface Service {
  page: Page;
  name: string;
  state: "good" | "warn" | "bad" | "absent";
  says: string;
  figure: string;
  what: string;
  link: string;
  at: number | null;
}

function health(readings: Reading<unknown>[]): Pick<Service, "state" | "says" | "at"> {
  const known = readings.filter(({ value }) => value !== null);
  const failed = readings.filter(({ error }) => error !== null);
  const at = readings.length ? Math.max(...readings.map(({ read_at }) => read_at)) : null;
  if (failed.length) return { state: known.length ? "warn" : "bad", says: `Fails on ${failed.map(({ name }) => name).join(", ")}`, at };
  return known.length ? { state: "good", says: "Ready", at } : { state: "absent", says: "Not installed", at };
}

export function services(machines: Machine[], setups: Setups | null, setupsLost: string | null, now: number): Service[] {
  const counted = heard(machines, now);
  const queue = jobs(counted);
  const waiting = queue.filter((job) => job.state === "waiting").length;
  const over = ended(counted);
  const read = machines.filter(({ report }) => report && !report.error);
  const gauges = readings(machines, "TokenGauge");
  const rows = quotas(gauges);
  const fullest = rows
    .flatMap((row) => row.windows.map(({ label, fraction }) => ({ name: `${row.label} ${label}`, fraction })))
    .sort((a, b) => b.fraction - a.fraction)[0];
  const today = rows.reduce((sum, row) => sum + (row.cost?.today_usd ?? 0), 0);
  const logins = readings(machines, "Remuda");
  const active = logins.reduce((sum, { value }) => sum + (value?.credentials.filter((login) => login.active).length ?? 0), 0);
  const kilns = readings(machines, "Kiln");
  const models = kilns.flatMap(({ value }) => value?.models ?? []);
  const differences = Object.values(setups?.machines ?? {}).reduce((sum, machine) => sum + machine.differences.length, 0);
  const newest = Math.max(0, ...read.map(({ seen }) => seen));

  return [
    {
      page: "jobs",
      name: "Queue",
      state: read.length === 0 ? "bad" : read.length < machines.length ? "warn" : "good",
      says: read.length && read.length === machines.length ? "Ready" : `Read on ${read.length} of ${machines.length}`,
      figure: String(queue.length - waiting),
      what: "running",
      link: waiting ? `${waiting} waiting` : `${over.length} ended in the last day`,
      at: newest || null,
    },
    {
      page: "quotas",
      name: "Usage",
      ...health(gauges),
      figure: dollars(today),
      what: "today",
      link: fullest ? `${fullest.name}: ${percent(fullest.fraction)} used` : "Quotas",
    },
    {
      page: "quotas",
      name: "Accounts",
      ...health(logins),
      figure: String(active),
      what: "signed in",
      link: "Who is signed in where",
    },
    {
      page: "models",
      name: "Local models",
      ...health(kilns),
      figure: String(models.filter((model) => model.loaded).length),
      what: "loaded",
      link: `${count(models.length, "model")} installed`,
    },
    {
      page: "agents",
      name: "Agents",
      state: setupsLost ? "bad" : setups?.baseline_at ? "good" : "absent",
      says: setupsLost ? "Cannot be read" : setups?.baseline_at ? "Compared" : "No machine to compare with",
      figure: String(differences),
      what: differences === 1 ? "difference" : "differences",
      link: setups?.baseline ? `Compared with ${setups.baseline}` : "Choose a machine to compare with",
      at: setups ? Math.min(now, Math.max(0, ...Object.values(setups.machines).map(({ at }) => at), setups.baseline_at ?? 0)) || null : null,
    },
  ];
}
