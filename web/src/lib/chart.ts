export interface Line {
  name: string;
  look: string;
  isMachine?: boolean;
  values: (number | null)[];
}

export const WIDTH = 600;
export const HEIGHT = 120;

export function trace(values: (number | null)[], top = 1, fill = false): string {
  let path = "";
  let isOpen = false;
  let first = "";
  const close = () => fill && isOpen ? `V${HEIGHT}H${first}Z` : "";
  values.forEach((value, index) => {
    if (value === null) {
      path += close();
      isOpen = false;
      return;
    }
    const x = ((index / Math.max(1, values.length - 1)) * WIDTH).toFixed(1);
    const y = ((1 - value / top) * HEIGHT).toFixed(1);
    if (!isOpen) first = x;
    path += isOpen ? `L${x} ${y}` : `M${x} ${y}h0`;
    isOpen = true;
  });
  return path + close();
}

export function ceiling(value: number): number {
  if (value <= 0) return 1;
  const unit = 10 ** Math.floor(Math.log10(value));
  return ([1, 2, 3, 4, 6, 8].find((step) => step * unit >= value) ?? 10) * unit;
}

export function highest(values: (number | null)[]): number | null {
  const known = values.filter((value) => value !== null);
  return known.length ? Math.max(...known) : null;
}

export function ends(lines: Line[], gap: number): { name: string; at: number }[] {
  const known = lines
    .flatMap(({ name, values }) => {
      const last = values.findLast((value) => value !== null);
      return last === null || last === undefined ? [] : [{ name, at: 1 - last }];
    })
    .sort((a, b) => a.at - b.at);
  const apart = Math.min(gap, 1 / Math.max(1, known.length - 1));
  known.forEach((end, index) => {
    if (index) end.at = Math.max(end.at, known[index - 1]!.at + apart);
  });
  let most = 1;
  for (const end of known.toReversed()) {
    end.at = Math.min(end.at, most);
    most = end.at - apart;
  }
  return known;
}
