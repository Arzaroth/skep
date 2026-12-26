import type { Account, Usage } from "./types.ts";

export type By = "account" | "model" | "machine";
export type Range = "7d" | "30d" | "90d" | "12m";
export interface Part { name: string; tokens: number; usd: number }
export interface Slice { key: string; isPartial: boolean; parts: Part[] }

export const OTHER = "Other";
const MOST = 7;
const UNITS: Record<string, number> = { K: 1e3, M: 1e6, B: 1e9, T: 1e12 };

export function amount(text: string): number {
  const [, number = "", unit = ""] = /^\$?([\d.,]+)\s*([KMBT]?)$/i.exec(text.trim()) ?? [];
  return (Number(number.replaceAll(",", "")) || 0) * (UNITS[unit.toUpperCase()] ?? 1);
}

const past = (account: Account, id: Range) => account.history?.series.find((series) => series.id === id)?.points ?? [];
const weight = (account: Account) => past(account, "12m").reduce((sum, { tokens }) => sum + amount(tokens), 0);

export function accounts(usage: Usage): Account[] {
  const fullest = new Map<string, Account>();
  for (const { value } of Object.values(usage.machines)) {
    for (const row of value?.rows ?? []) {
      const known = fullest.get(row.label);
      if (!known || weight(row) > weight(known)) fullest.set(row.label, row);
    }
  }
  return [...fullest.values()].filter((row) => weight(row) > 0).sort((a, b) => a.label.localeCompare(b.label));
}

function merged(parts: Part[]): Part[] {
  const all = new Map<string, Part>();
  for (const { name, tokens, usd } of parts) {
    const known = all.get(name) ?? { name, tokens: 0, usd: 0 };
    all.set(name, { name, tokens: known.tokens + tokens, usd: known.usd + usd });
  }
  return [...all.values()];
}

const model = ({ model, tokens, usd }: { model: string; tokens: number; usd: number }): Part => ({
  name: model === "other" ? OTHER : model,
  tokens,
  usd,
});
const device = ({ label, tokens, usd }: { label: string; tokens: number; usd: number }): Part => ({ name: label, tokens, usd });

function week(all: Account[], by: By): Slice[] {
  const slices = new Map<string, Part[]>();
  for (const { label, cost } of all) {
    for (const day of cost?.weekly_history ?? []) {
      const parts =
        by === "model" ? day.by_model.map(model)
        : by === "machine" ? day.by_device.map(device)
        : [{ name: label, tokens: day.tokens, usd: day.usd }];
      slices.set(day.date, [...(slices.get(day.date) ?? []), ...parts]);
    }
  }
  const days = [...slices].sort(([a], [b]) => a.localeCompare(b));
  return days.map(([key, parts], index) => ({ key, isPartial: index === days.length - 1, parts: merged(parts) }));
}

export function slices(all: Account[], range: Range, by: By): Slice[] {
  if (range === "7d") return week(all, by);
  const found = new Map<string, Slice>();
  for (const account of all) {
    for (const { key, partial, tokens, usd } of past(account, range)) {
      const slice = found.get(key) ?? { key, isPartial: false, parts: [] };
      slice.isPartial ||= partial;
      slice.parts.push({ name: account.label, tokens: amount(tokens), usd: amount(usd) });
      found.set(key, slice);
    }
  }
  return [...found.values()].sort((a, b) => a.key.localeCompare(b.key));
}

export function month(all: Account[], by: By): Part[] {
  const parts = all.flatMap(({ label, cost }) => {
    const models = (cost?.monthly_models ?? []).map(model);
    if (by === "model") return models;
    if (by === "machine") return (cost?.by_device ?? []).map(device);
    return models.map((part) => ({ ...part, name: label }));
  });
  return ranked(merged(parts));
}

export const ranked = (parts: Part[]) => parts.toSorted((a, b) => b.tokens - a.tokens || a.name.localeCompare(b.name));
export const total = (all: Slice[]) => {
  const parts = all.flatMap(({ parts }) => parts);
  return {
    tokens: parts.reduce((sum, part) => sum + part.tokens, 0),
    usd: parts.reduce((sum, part) => sum + part.usd, 0),
  };
};
export const together = (all: Slice[]) => ranked(merged(all.flatMap(({ parts }) => parts)));

export function order(all: Account[], by: By): string[] {
  if (by === "account") return all.map(({ label }) => label);
  const known = month(all, by).map(({ name }) => name);
  const recent = together(week(all, by)).map(({ name }) => name);
  return [...new Set([...known, ...recent])].filter((name) => name !== OTHER).slice(0, MOST);
}

export function grouped(parts: Part[], names: string[]): Part[] {
  return merged(parts.map((part) => (names.includes(part.name) ? part : { ...part, name: OTHER })));
}

export function change(all: Account[], days: number, of: "tokens" | "usd"): number | null {
  const spent = slices(all, "90d", "account").map((slice) => total([slice])[of]);
  const sum = (values: number[]) => values.reduce((total, value) => total + value, 0);
  const before = sum(spent.slice(-2 * days - 1, -days - 1));
  return spent.length <= 2 * days || before === 0 ? null : sum(spent.slice(-days - 1, -1)) / before - 1;
}

export function tokens(count: number): string {
  const [name, unit] = Object.entries(UNITS).toReversed().find(([, unit]) => count >= unit * 0.9995) ?? ["", 1];
  const value = count / unit;
  return `${value >= 100 ? Math.round(value) : Number(value.toFixed(1))}${name}`;
}
