export const PAGES = {
  machines: "Machines",
  jobs: "Jobs",
  storage: "Storage",
  quotas: "Quotas",
  tokens: "Tokens",
  agents: "Agents",
  models: "Models",
  router: "Router",
  maintenance: "Versions",
  dotfiles: "Dotfiles",
  activity: "Activity",
  search: "Search",
} as const;
export type Page = keyof typeof PAGES;

export const SECTIONS: { name: string; pages: [Page, ...Page[]] }[] = [
  { name: "Machines", pages: ["machines"] },
  { name: "Jobs", pages: ["jobs"] },
  { name: "Storage", pages: ["storage"] },
  { name: "Usage", pages: ["quotas", "tokens"] },
  { name: "Tools", pages: ["agents", "models", "router", "maintenance", "dotfiles"] },
  { name: "Activity", pages: ["activity"] },
];

export type Route = { view: "nowhere" | Page } | { view: "machine"; name: string };

const MOVED: Record<string, Page> = { "": "machines", setups: "agents" };

const isPage = (text: string): text is Page => Object.hasOwn(PAGES, text);

export function read(path: string): Route {
  const [first = "", second, ...rest] = path.split("/").slice(1);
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
export const pagePath = (page: Page) => (page === "machines" ? "/" : `/${page}`);
export const sectionOf = (view: Route["view"]) =>
  SECTIONS.find(({ pages }) => pages.some((page) => page === (view === "machine" ? "machines" : view)));
