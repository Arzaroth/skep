export interface Checkout {
  branch: string;
  head: string;
  dirty: boolean;
  upstream: string;
  ahead: number | null;
  behind: number | null;
}

export function canFastForward(repo: Checkout) {
  return repo.dirty === false && !!repo.branch && repo.branch !== "(detached)" && !!repo.head && !!repo.upstream &&
    repo.ahead != null && repo.behind != null && (!repo.ahead || !repo.behind);
}

export function position({ ahead, behind, upstream }: Checkout) {
  if (!upstream) return "No upstream";
  if (ahead == null || behind == null) return "Unknown";
  if (ahead && behind) return `Diverged · ${ahead} ahead, ${behind} behind`;
  if (ahead) return `${ahead} ahead`;
  if (behind) return `${behind} behind`;
  return "Up to date";
}

export interface Inspection {
  checkout?: Checkout;
  reported_at?: number;
  updatable?: string[];
  installed?: boolean;
  service?: string | null;
  proxy?: { enabled: boolean; port: number | null; lan: boolean } | null;
  tools?: Record<string, string>;
  manager?: string;
  packages?: string[];
  count?: number;
  error?: string | null;
}

export function validTime(at: unknown): at is number {
  return typeof at === "number" && Number.isInteger(at) && at > 0 && at <= 8_640_000_000_000;
}

export const tools = ["skep", "Remuda", "TokenGauge", "Kiln", "TailGauge", "Veil"];

export function updatable(value: Inspection | null | undefined) {
  return Array.isArray(value?.updatable) && !validTime(value.reported_at) ? value.updatable : [];
}

export function proxyPage(address: string): string | null {
  try {
    const url = new URL(address);
    if (url.protocol !== "https:" && !(url.protocol === "http:" && ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname))) return null;
    if (url.username || url.password || url.search || url.hash || url.pathname !== "/") return null;
    return url.origin + "/#/proxy";
  } catch {
    return null;
  }
}

export function hasInventory(found: Inspection) {
  return !found.error && Array.isArray(found.packages);
}

export interface Stock {
  machine: string;
  found: Inspection;
}

export interface Package {
  name: string;
  versions: Record<string, string>;
}

export function packages(stocks: Stock[]): Package[] {
  const all = new Map<string, Package>();
  for (const { machine, found } of stocks) {
    for (const line of found.packages ?? []) {
      const [name = line, version = ""] = line.split(" ");
      const one = all.get(name) ?? { name, versions: Object.create(null) };
      const known = one.versions[machine];
      one.versions[machine] = known ? `${known}, ${version}` : version;
      all.set(name, one);
    }
  }
  return [...all.values()].sort((a, b) => (a.name < b.name ? -1 : 1));
}

export function comparable(stocks: Stock[]): Stock[] {
  const groups = Map.groupBy(stocks, ({ found }) => found.manager);
  return stocks.filter(({ found }) => groups.get(found.manager)!.length > 1);
}

export function differing({ versions }: Package, stocks: Stock[]): string[] {
  const having = stocks.filter(({ machine }) => versions[machine] !== undefined);
  return [...Map.groupBy(having, ({ found }) => found.manager).values()]
    .filter((group) => new Set(group.map(({ machine }) => versions[machine])).size > 1)
    .flatMap((group) => group.map(({ machine }) => machine));
}

export function search(all: Package[], text: string): Package[] {
  const wanted = text.trim().toLowerCase();
  const rank = ({ name, versions }: Package) => {
    const at = name.toLowerCase().indexOf(wanted);
    if (at === 0) return name.length === wanted.length ? 0 : 1;
    if (at > 0) return 2;
    return Object.values(versions).some((version) => version.toLowerCase().includes(wanted)) ? 3 : 4;
  };
  return all
    .map((one) => ({ one, rank: rank(one) }))
    .filter(({ rank }) => rank < 4)
    .sort((a, b) => a.rank - b.rank)
    .map(({ one }) => one);
}
