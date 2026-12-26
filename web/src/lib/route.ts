export const PAGES = {
  machines: "Machines",
  jobs: "Jobs",
  storage: "Storage",
  tokens: "Tokens",
  quotas: "Quotas",
  models: "Models",
  agents: "Agents",
  search: "Search",
  activity: "Activity",
  router: "Router",
  maintenance: "Maintenance",
} as const;
export type Page = keyof typeof PAGES;
export const GROUPS: Page[][] = [["machines", "jobs", "storage"], ["tokens", "quotas", "models", "agents"], ["search", "activity", "router", "maintenance"]];

export type Route = { view: "overview" | "nowhere" | Page } | { view: "machine"; name: string };

const MOVED: Record<string, Page> = { setups: "agents" };

const isPage = (text: string): text is Page => Object.hasOwn(PAGES, text);

export function read(path: string): Route {
  const [first = "", second, ...rest] = path.split("/").slice(1);
  if (first === "" && second === undefined) return { view: "overview" };
  if (first === "machines" && second && rest.length === 0) {
    try {
      return { view: "machine", name: decodeURIComponent(second) };
    } catch {
      return { view: "nowhere" };
    }
  }
  if (second !== undefined) return { view: "nowhere" };
  if (Object.hasOwn(MOVED, first)) return { view: MOVED[first]! };
  return { view: isPage(first) ? first : "nowhere" };
}

export const machinePath = (name: string) => `/machines/${encodeURIComponent(name)}`;
