import type { Machine, QuotaRow, QuotaWindow, Tool, Tools } from "./types.ts";

type Value<Name extends keyof Tools> = NonNullable<NonNullable<Tools[Name]>["value"]>;
export type Reading<V> = Tool<V> & { name: string };

export function readings<Name extends keyof Tools>(machines: Machine[], tool: Name): Reading<Value<Name>>[] {
  return machines.flatMap(({ name, report }) => {
    const reading = report?.tools?.[tool] as Tool<Value<Name>> | undefined;
    return reading?.read_at ? [{ name, ...reading }] : [];
  });
}

type Known = QuotaWindow & { fraction: number };
export type Quota = QuotaRow & { profile?: string; read_at: number; windows: Known[]; notes: string[]; machine: string };

function fullest(windows: Known[]): Known[] {
  const known = new Map<string, Known>();
  for (const window of windows) {
    if (window.fraction > (known.get(window.label)?.fraction ?? -1)) known.set(window.label, window);
  }
  return [...known.values()];
}

export function quotas(gauges: Reading<Value<"TokenGauge">>[], now?: number): Quota[] {
  const newest = new Map<string, QuotaRow & { profile?: string; read_at: number; machine: string }>();
  for (const { name, value, read_at, error } of gauges.toSorted((a, b) => b.read_at - a.read_at || (a.name < b.name ? -1 : a.name > b.name ? 1 : 0))) {
    if (error || (now !== undefined && read_at > now)) continue;
    for (const row of value?.rows ?? []) if (!newest.has(row.label)) newest.set(row.label, { ...row, read_at, machine: name, profile: value?.profiles?.[row.label] });
  }
  return [...newest.values()]
    .filter((row) => row.overview.length)
    .map((row) => ({
      ...row,
      stale: row.stale || (now !== undefined && now - row.read_at > 120),
      windows: fullest(row.overview.filter((window): window is Known => window.fraction !== null)),
      notes: row.overview
        .filter((window) => window.fraction === null)
        .map(({ label, value }) => (value ? `${label}: ${value}` : label)),
    }));
}

export function problems(tool: string, readings: Reading<unknown>[]): string[] {
  return readings.flatMap(({ name, error, value }) => {
    if (error) return [`${tool} fails on ${name}: ${error}.`];
    return value === null ? [`${tool} is not installed on ${name}.`] : [];
  });
}
