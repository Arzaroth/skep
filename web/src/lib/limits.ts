import type { Course, QuotaWindow, Usage } from "./types.ts";

const HOUR = 3600;
const SILENT_AFTER = 2 * HOUR;
const HISTORY_SPAN = 8 * 24 * HOUR;

export function courseOf(courses: Course[], account: string, window: string, machine?: string): Course["points"] {
  const found = courses.filter((course) => course.account === account && course.window === window && (!machine || course.machine === machine));
  return found.sort((a, b) => b.points.length - a.points.length)[0]?.points ?? [];
}

export function historyOf(usage: Usage | null, row: { label: string; machine: string; profile?: string }, window: string): Course["points"] {
  if (!usage) return [];
  const { profile, label, machine } = row;
  if (!profile) return courseOf(usage.limits.filter((c) => !c.profile), label, window, machine);

  const readings = new Map<number, number>();
  for (const course of usage.limits) {
    if (course.account !== label || course.window !== window || course.profile !== profile) continue;
    for (const { at, used } of course.points) readings.set(at, used);
  }
  const flatUntil = new Map<string, number>();
  for (const { value } of Object.values(usage.machines)) {
    if (!Array.isArray(value?.trails)) continue;
    for (const trail of value.trails) {
      if (trail?.profile !== profile || trail.window !== window || !Array.isArray(trail.points)) continue;
      let previous: Course["points"][number] | undefined;
      for (const point of trail.points) {
        if (!point || !Number.isSafeInteger(point.at) || point.at < 0 || point.at > usage.now || !Number.isFinite(point.used) || point.used < 0 || point.used > 1) continue;
        const { at, used } = point;
        if (previous?.used === used) {
          const key = `${previous.at}:${used}`;
          flatUntil.set(key, Math.max(at, flatUntil.get(key) ?? 0));
        }
        readings.set(at, used);
        previous = point;
      }
    }
  }
  const points: Course["points"] = [];
  let until = 0;
  for (const [at, used] of Array.from(readings).sort(([a], [b]) => a - b)) {
    const previous = points.at(-1);
    if (previous?.used === used && at <= until) {
      const start = Math.max(previous.at, usage.now - HISTORY_SPAN);
      for (let t = start + HOUR; t < at; t += HOUR) points.push({ at: t, used });
    } else {
      until = 0;
    }
    points.push({ at, used });
    until = Math.max(until, flatUntil.get(`${at}:${used}`) ?? 0);
  }
  return points;
}

export function sampled(points: Course["points"], start: number, end: number, count: number): (number | null)[] {
  let next = 0;
  let last: Course["points"][number] | undefined;
  return Array.from({ length: count }, (_, index) => {
    const at = start + ((end - start) * (index + 1)) / count;
    while (points[next] && points[next]!.at <= at) last = points[next++];
    return last && at - last.at <= SILENT_AFTER ? last.used : null;
  });
}

export function forecast({ fraction, tooltip }: QuotaWindow): { text: string; isOut: boolean } {
  if ((fraction ?? 0) >= 1) return { text: "Used up", isOut: true };
  const [, empty] = /· empty in ([\dwdhms ]+)$/m.exec(tooltip ?? "") ?? [];
  if (empty) return { text: `Runs out in ${empty.trim()} at this pace`, isOut: true };
  const [, ends] = /· ends ~(\d+%)$/m.exec(tooltip ?? "") ?? [];
  return { text: ends ? `About ${ends} used by the reset` : "", isOut: false };
}

export type View = "left" | "used" | "drain";

export function seconds(value: string) {
  const match = value.trim().match(/^(?:in )?((?:\d+[wdhms]\s*)+)$/);
  if (!match) return null;
  const scale: Record<string, number> = { w: 604800, d: 86400, h: 3600, m: 60, s: 1 };
  return [...match[1]!.matchAll(/(\d+)([wdhms])/g)].reduce((sum, [, n, unit]) => sum + Number(n) * scale[unit!]!, 0);
}

function remaining(duration: number) {
  const minutes = Math.ceil(duration / 60);
  if (minutes < 60) return minutes + "m";
  const hours = Math.floor(minutes / 60);
  if (hours >= 24) return Math.floor(hours / 24) + "d" + (hours % 24 ? " " + hours % 24 + "h" : "");
  return hours + "h" + (minutes % 60 ? " " + minutes % 60 + "m" : "");
}

export function outlook(window: QuotaWindow, age: number, stale: boolean) {
  const elapsed = Math.max(0, age);
  const reset = seconds(window.reset ?? "");
  if (stale || elapsed > SILENT_AFTER || (reset !== null && elapsed >= reset)) return null;
  const next = forecast(window);
  const future = projection(window, reset);
  if (next.isOut && (window.fraction ?? 0) < 1) {
    next.text = future && future.after > elapsed ? "Runs out in " + remaining(future.after - elapsed) + " at this pace" : "";
  }
  return { ...next, reset: reset ? remaining(reset - elapsed) : window.reset,
    projected: !!future && future.after > elapsed };
}

export function projection(window: QuotaWindow, reset = seconds(window.reset ?? "")) {
  if (!reset || window.fraction === null || window.fraction >= 1) return null;
  const empty = seconds(/· empty in ([\dwdhms ]+)$/m.exec(window.tooltip ?? "")?.[1] ?? "");
  if (empty && empty <= reset) return { after: empty, used: 1, reset };
  const end = /· ends ~(\d+)%$/m.exec(window.tooltip ?? "");
  if (!end) return null;
  const used = Math.min(1, Number(end[1]) / 100);
  return used < window.fraction ? null : { after: reset, used, reset };
}

export function series(points: Course["points"], start: number, end: number, view: View, steps: number) {
  const step = (end - start) / steps;
  if (view !== "drain")
    return sampled(points, start, end, steps).map((v) => v === null || view === "used" ? v : 1 - v);
  const used = Array<number>(steps).fill(0);
  const duration = Array<number>(steps).fill(0);
  const gaps = new Set<number>();
  for (let i = 1; i < points.length; i++) {
    const a = points[i - 1]!, b = points[i]!;
    if (b.at <= start || a.at >= end || b.at <= a.at) continue;
    const rate = (b.used - a.used) / (b.at - a.at);
    for (let bin = Math.max(0, Math.floor((a.at - start) / step)); bin < steps; bin++) {
      const left = start + bin * step;
      if (left >= b.at) break;
      if (rate < 0 || b.at - a.at > SILENT_AFTER) {
        gaps.add(bin);
        continue;
      }
      const seconds = Math.min(left + step, b.at) - Math.max(left, a.at);
      used[bin]! += rate * seconds;
      duration[bin]! += seconds;
    }
  }
  return used.map((v, i) => gaps.has(i) || !duration[i] ? null : v * 3600 / duration[i]!);
}
