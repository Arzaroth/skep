export type Route =
  | { view: "overview" | "quotas" | "models" | "setups" | "nowhere" }
  | { view: "machine"; name: string };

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
  if (second === undefined && (first === "quotas" || first === "models" || first === "setups")) return { view: first };
  return { view: "nowhere" };
}

export const machinePath = (name: string) => `/machines/${encodeURIComponent(name)}`;
