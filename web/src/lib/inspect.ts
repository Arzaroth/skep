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
  releases?: Record<string, ReleaseCheck>;
  installed?: boolean;
  service?: string | null;
  diagnosis?: { cause: string; remedy: string; running?: string; installed?: string };
  mesh?: {
    order: string[];
    grants: number;
    fallback: { connection: boolean; quota: boolean; unavailable: boolean };
    peers: { name: string; ms: number | null; capabilities: { providers: string[]; formats: string[]; streaming: boolean } | null }[];
  } | null;
  proxy?: { enabled: boolean; port: number | null; lan: boolean } | null;
  tools?: Record<string, string>;
  manager?: string;
  packages?: string[];
  count?: number;
  error?: string | null;
}

export function meshReport(mesh: Inspection["mesh"]) {
  const strings = (list: unknown): list is string[] => Array.isArray(list) && list.every((item) => typeof item === "string");
  if (!mesh || !strings(mesh.order) || !mesh.order.length || !Number.isSafeInteger(mesh.grants) || mesh.grants < 0 ||
      !mesh.fallback || [mesh.fallback.connection, mesh.fallback.unavailable, mesh.fallback.quota].some((v) => typeof v !== "boolean") ||
      !Array.isArray(mesh.peers) || !mesh.peers.every((peer) => {
        if (!peer || typeof peer.name !== "string" || (peer.ms !== null && !Number.isFinite(peer.ms))) return false;
        const cap = peer.capabilities;
        return cap === null || (cap && strings(cap.providers) && strings(cap.formats) && typeof cap.streaming === "boolean");
      })) return null;
  const { connection, unavailable, quota } = mesh.fallback;
  return { ...mesh, fallback: { connection, unavailable, quota } };
}

export function validTime(at: unknown): at is number {
  return typeof at === "number" && Number.isInteger(at) && at > 0 && at <= 8_640_000_000_000;
}

export const tools = ["skep", "Remuda", "TokenGauge", "Kiln", "TailGauge", "Veil"];

interface ReleaseCheck {
  checked_at: number;
  current: string;
  status: string;
  latest: string;
}

const numeric = /^(0|[1-9]\d{0,8})\.(0|[1-9]\d{0,8})\.(0|[1-9]\d{0,8})$/;

export function serviceDetails(value: Inspection) {
  const detail = value.diagnosis;
  const level = ["warn", "info", "bad"].find((name) => name === value.service) ?? "unknown";
  let cause = level === "unknown" ? "The Remuda service check did not return a result." : "This agent reported no further service details.";
  switch (detail?.cause) {
    case "versions":
      if (typeof detail.running === "string" && numeric.test(detail.running) && typeof detail.installed === "string" && numeric.test(detail.installed))
        cause = `Running Remuda ${detail.running}. Installed version ${detail.installed}.`;
      break;
    case "unused": cause = "The service is stopped. Nothing configured needs it."; break;
    case "stopped": cause = "The service is stopped. Features that depend on it are unavailable."; break;
    case "terminal": cause = "Remuda is running outside its service and will stop at logout or when its terminal closes."; break;
  }
  let remedy = "Check Remuda doctor on this machine for details.";
  switch (detail?.remedy) {
    case "restart": remedy = "Restart the Remuda service to load the installed version."; break;
    case "path": remedy = "Check which Remuda comes first on PATH and update the older installation."; break;
    case "unmask": remedy = "Unmask the Remuda service before starting it."; break;
    case "enable": remedy = "Enable and start the Remuda service."; break;
  }
  return { level, cause, remedy: detail?.cause === "unused" ? "" : remedy };
}

function newer(latest: string, current: string) {
  const installed = current.split(".").map(Number);
  for (const [i, part] of latest.split(".").map(Number).entries()) {
    if (part !== installed[i]) return part > installed[i]!;
  }
  return false;
}

const RELEASE_TTL = 15 * 60;

export function freshRelease(at: unknown, now: number) {
  return validTime(at) && at <= now && now - at < RELEASE_TTL;
}

export function preview(value: Inspection | null | undefined, tool: string, now: number) {
  const current = value?.tools?.[tool];
  const check = value?.releases?.[tool];
  const blocked = (label: string) => ({ label, available: "", url: "" });
  if (typeof current !== "string" || !numeric.test(current)) return blocked("");
  if (!tools.includes(tool) || !check || (value?.reported_at ?? 0) !== 0) return blocked("Not checked");
  if (check.current !== current || !freshRelease(check.checked_at, now)) return blocked("Stale check");
  switch (check.status) {
    case "failed": return blocked("Check failed");
    case "unsupported": return blocked("Unsupported");
    case "stale": return blocked("Stale check");
  }
  const latest = check.latest;
  if (typeof latest !== "string" || !numeric.test(latest)) return blocked("Unknown");
  if (!newer(latest, current)) return blocked(check.status === "current" ? "Current" : "Unknown");
  if (check.status !== "available" && check.status !== "managed") return blocked("Unknown");
  const repo = tool === "Remuda" ? "remuda" : tool;
  const url = `https://github.com/Arzaroth/${repo}/releases/tag/v${latest}`;
  return { label: check.status === "managed" ? "Managed separately" : "", available: latest, url };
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
