interface Glyph {
  words: string[];
  path: string;
}

export const TINTS = 8;

export const GLYPHS: Record<string, Glyph> = {
  sun: { words: ["sun", "day"], path: "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9 7 7M17 17l2.1 2.1M4.9 19.1 7 17M17 7l2.1-2.1" },
  moon: { words: ["moon", "night", "zz"], path: "M20 14.5A8.5 8.5 0 1 1 9.5 4a7 7 0 0 0 10.5 10.5zM15 4h4l-4 5h4" },
  wrench: { words: ["job", "work", "tool"], path: "M14.5 6.5a4 4 0 0 1 5-3.8L17 5.2l1.8 1.8 2.5-2.5a4 4 0 0 1-5.3 5L7 18.5a2.1 2.1 0 0 1-3-3z" },
  laptop: { words: ["mac", "book", "laptop", "air", "pro"], path: "M5 5h14v10H5zM2 19h20" },
  mountain: { words: ["mount", "peak", "hill", "stone", "rock"], path: "M2 19 9 6l4.5 8L16 10l6 9zM7.2 9.4 9 11l1.8-1.6" },
  wave: { words: ["sea", "wave", "bay", "ocean", "river"], path: "M2 9c3.3 0 3.3-3 6.7-3S12 9 15.3 9 18.7 6 22 6M2 14c3.3 0 3.3-3 6.7-3s3.3 3 6.6 3 3.4-3 6.7-3M2 19c3.3 0 3.3-3 6.7-3s3.3 3 6.6 3 3.4-3 6.7-3" },
  tree: { words: ["tree", "wood", "forest", "pine"], path: "M12 2 6 10h3l-5 7h16l-5-7h3zM12 17v5" },
  star: { words: ["star", "nova"], path: "m12 3 2.6 6 6.4.6-4.9 4.3 1.5 6.3L12 16.8l-5.6 3.4 1.5-6.3L3 9.6 9.4 9z" },
  flame: { words: ["fire", "flame", "forge", "hot"], path: "M12 3c1 4 5.5 5.5 5.5 11a5.5 5.5 0 0 1-11 0c0-2.5 1.3-3.8 2.5-5 .3 1.8 1 2.6 2 3 .6-3-.5-6 1-9z" },
  anchor: { words: ["port", "ship", "dock", "anchor"], path: "M12 8v13M12 3a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5zM8 11h8M4 14c0 4 3.6 7 8 7s8-3 8-7" },
  leaf: { words: ["leaf", "garden", "green"], path: "M5 19C4 9 10 4 20 4c0 10-5 16-15 15zM5 19c3-5 6-8 10-10" },
  tower: { words: ["tower", "box", "server", "node", "desk"], path: "M6 3h12v18H6zM9.5 7h5M9.5 11h5M12 17h.01" },
};

export interface Look {
  tint: number;
  glyph: string;
}

export function looks(names: string[]): Map<string, Look> {
  const sorted = names.toSorted();
  const taken = new Set<string>();
  const chosen = new Map<string, string>();
  for (const name of sorted) {
    const own = Object.entries(GLYPHS).find(
      ([glyph, { words }]) => !taken.has(glyph) && words.some((word) => name.toLowerCase().includes(word)),
    );
    if (own) {
      chosen.set(name, own[0]);
      taken.add(own[0]);
    }
  }
  const left = Object.keys(GLYPHS).filter((glyph) => !taken.has(glyph));
  return new Map(
    sorted.map((name, index) => [
      name,
      { tint: (index % TINTS) + 1, glyph: chosen.get(name) ?? left.shift() ?? "tower" },
    ]),
  );
}
