export interface Inspection {
  installed?: boolean;
  service?: string | null;
  proxy?: { enabled: boolean; port: number | null; lan: boolean } | null;
  tools?: Record<string, string>;
  manager?: string;
  packages?: string[];
  count?: number;
  error?: string | null;
}

export const tools = ["skep", "Remuda", "TokenGauge", "Kiln"];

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

export function packages(found: Inspection, filter: string) {
  const match = filter.trim().toLowerCase();
  return (found.packages ?? []).filter((line) => line.toLowerCase().includes(match));
}
