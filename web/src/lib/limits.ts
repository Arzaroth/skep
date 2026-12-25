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
