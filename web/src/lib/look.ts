import type { Machine } from "./types.ts";

interface Glyph {
  words: string[];
  path: string;
}

export const TINTS = 8;

export const GLYPHS: Record<string, Glyph> = {
  rack: { words: ["rack", "server"], path: "M3 4h18v6H3zM3 14h18v6H3zM6 7h1m-1 10h1M13 7h5m-5 10h5" },
  chip: { words: ["gpu", "cuda", "spark"], path: "M5 5h14v14H5zM9 9h6v6H9zM8 2v3m8-3v3M8 19v3m8-3v3M2 8h3m-3 8h3M19 8h3m-3 8h3" },
  mini: { words: ["mini", "studio", "nuc"], path: "M2 7q0-2 2-2h16q2 0 2 2v10H2zM5 17v2h14v-2M6 13h3m8 0h.1" },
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
  vm: { words: ["vps", "virtual"], path: "M6 17a4 4 0 0 1-1-8 7 7 0 0 1 13 0 4 4 0 0 1 0 8M9 15l3-2 3 2v4l-3 2-3-2z" },
  nas: { words: ["nas", "storage"], path: "M3 4h18v16H3zM9 4v16m6-16v16M6 8v1m6-1v1m6-1v1" },
  pi: { words: ["raspberry"], path: "M2 5h19v14H2zM6 9h6v6H6zM17 8h5v3h-5zM17 14h5v2h-5z" },
  macbook: { words: ["macbook"], path: "M4 5h16v12H4zM2 19h20M11 5v1h2V5" },
  workstation: { words: ["workstation"], path: "M3 5h18v13H3zM7 18v2h5v-2M11 11.5a3 3 0 1 1-6 0 3 3 0 1 1 6 0m8 0a3 3 0 1 1-6 0 3 3 0 1 1 6 0" },
  tower: { words: ["tower", "box", "server", "node", "desk"], path: "M6 3h12v18H6zM9.5 7h5M9.5 11h5M12 17h.01" },
};

export const DEVICES: Record<string, string> = {
  tower: "Desktop", laptop: "Laptop", rack: "Rack server", mini: "Mini PC",
  vm: "VM / VPS", nas: "NAS", pi: "Raspberry Pi", macbook: "MacBook", workstation: "GPU workstation",
};

export function deviceSymbol(machine: Machine, fallback: string) {
  const device = machine.report?.device;
  const detected = device && Object.hasOwn(DEVICES, device) ? device : null;
  const manual = machine.symbol && Object.hasOwn(GLYPHS, machine.symbol) ? machine.symbol : "";
  return { detected, manual, glyph: manual || detected || fallback };
}

export interface Look {
  tint: number;
  glyph: string;
}

export type Layout = "grid" | "list";
export type Identity = Look & { favourite?: boolean; role?: string; group?: string };

function key(name: string) {
  let hash = 5381n;
  for (const char of name) hash = BigInt.asUintN(64, hash * 257n + BigInt(char.charCodeAt(0)));
  return "skep.look." + hash.toString(36);
}

const layoutKey = "skep.layout";

export function saveLayout(value: Layout) {
  save(layoutKey, value);
}

function save(key: string, value: string) {
  try {
    localStorage.setItem(key, value);
    return true;
  } catch {
    return false;
  }
}

export function layout(): Layout {
  try {
    return localStorage.getItem(layoutKey) === "grid" ? "grid" : "list";
  } catch {
    return "list";
  }
}

export function remember(name: string, look: Identity) {
  return save(key(name), JSON.stringify(look));
}

function saved(name: string): Identity | undefined {
  try {
    const value = JSON.parse(localStorage.getItem(key(name)) ?? "null");
    if (Number.isInteger(value?.tint) && value.tint > 0 && value.tint <= TINTS &&
      typeof value.glyph === "string" && Object.hasOwn(GLYPHS, value.glyph)) {
      const identity: Identity = { glyph: value.glyph, tint: value.tint, favourite: value.favourite === true };
      if (typeof value.role === "string" && value.role) identity.role = value.role.slice(0, 48);
      if (typeof value.group === "string" && value.group) identity.group = value.group.slice(0, 32);
      return identity;
    }
  } catch {
    return;
  }
}

const unsaved = new WeakMap<Identity, Partial<Identity>>();

export function updateIdentity(name: string, before: Identity, change: Partial<Identity>): Identity {
  const patch = { ...unsaved.get(before), ...change };
  const look = { ...(saved(name) ?? before), ...patch };
  if (!remember(name, look)) unsaved.set(look, patch);
  return look;
}

export function looks(names: string[], previous = new Map<string, Identity>()): Map<string, Identity> {
  const sorted = names.toSorted();
  const result = new Map<string, Identity>();
  const taken = new Set<string>();
  const colours = new Set<number>();
  for (const name of sorted) {
    const look = previous.get(name) ?? saved(name);
    if (!look) continue;
    result.set(name, look);
    taken.add(look.glyph);
    colours.add(look.tint);
  }
  const glyphs = Object.keys(GLYPHS);
  const own = new Map<string, string>();
  for (const name of sorted) {
    if (result.has(name)) continue;
    const lower = name.toLowerCase();
    const glyph = glyphs.filter(id => !taken.has(id))
      .flatMap(id => GLYPHS[id]!.words.filter(word => lower.includes(word)).map(word => ({ id, word })))
      .sort((a, b) => b.word.length - a.word.length)[0]?.id;
    if (glyph) {
      own.set(name, glyph);
      taken.add(glyph);
    }
  }
  const left = glyphs.filter((glyph) => !taken.has(glyph));
  for (const name of sorted) {
    if (result.has(name)) continue;
    let tint = 1;
    while (tint <= TINTS && colours.has(tint)) tint++;
    if (tint > TINTS) tint = (result.size % TINTS) + 1;
    colours.add(tint);
    const look = { tint, glyph: own.get(name) ?? left.shift() ?? "tower", favourite: false };
    remember(name, look);
    result.set(name, look);
  }
  return result;
}
