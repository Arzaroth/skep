export const PAGES = {
  quotas: "Quotas",
  models: "Models",
  setups: "Agents",
} as const;
export type Page = keyof typeof PAGES;

export type Route = { view: "overview" | "nowhere" | Page } | { view: "machine"; name: string };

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
  return { view: isPage(first) ? first : "nowhere" };
}

export const machinePath = (name: string) => `/machines/${encodeURIComponent(name)}`;
