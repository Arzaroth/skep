export interface Line {
  name: string;
  look: string;
  values: (number | null)[];
}

export const WIDTH = 600;
export const HEIGHT = 120;

export function trace(values: (number | null)[], top = 1): string {
  let path = "";
  let isOpen = false;
  values.forEach((value, index) => {
    if (value === null) {
      isOpen = false;
      return;
    }
    const x = ((index / Math.max(1, values.length - 1)) * WIDTH).toFixed(1);
    const y = ((1 - value / top) * HEIGHT).toFixed(1);
    path += isOpen ? `L${x} ${y}` : `M${x} ${y}h0`;
    isOpen = true;
  });
  return path;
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
