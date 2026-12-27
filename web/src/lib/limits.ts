import type { Course, QuotaWindow } from "./types.ts";

const SILENT_AFTER = 2 * 3600;

export function courseOf(courses: Course[], account: string, window: string): Course["points"] {
  const found = courses.filter((course) => course.account === account && course.window === window);
  return found.sort((a, b) => b.points.length - a.points.length)[0]?.points ?? [];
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
  if (!match) return 0;
  const scale: Record<string, number> = { w: 604800, d: 86400, h: 3600, m: 60, s: 1 };
  return [...match[1]!.matchAll(/(\d+)([wdhms])/g)].reduce((sum, [, n, unit]) => sum + Number(n) * scale[unit!]!, 0);
}

export function projection(window: QuotaWindow) {
  const reset = seconds(window.reset ?? "");
  if (!reset || window.fraction === null || window.fraction >= 1) return null;
  const empty = seconds(/· empty in ([\dwdhms ]+)$/m.exec(window.tooltip ?? "")?.[1] ?? "");
  if (empty > 0 && empty <= reset) return { after: empty, used: 1, reset };
  const end = /· ends ~(\d+)%$/m.exec(window.tooltip ?? "");
  if (!end) return null;
  const used = Math.min(1, Number(end[1]) / 100);
  return used < window.fraction ? null : { after: reset, used, reset };
}

export function series(points: Course["points"], start: number, end: number, view: View, steps: number) {
  const step = (end - start) / steps;
  const values = sampled(points, start - step, end, steps + 1);
  return values.slice(1).map((value, i) => {
    if (value === null) return null;
    if (view === "left") return 1 - value;
    if (view === "used") return value;
    const before = values[i];
    return before == null || value < before ? null : (value - before) * 3600 / step;
  });
}
