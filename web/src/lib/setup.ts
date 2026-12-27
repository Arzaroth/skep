export interface Invitation { code: string; until: number }

export type Platform = "linux" | "mac";

export function reachableHub(origin: string) {
  const host = new URL(origin).hostname;
  return !/^(?:127\.|0\.0\.0\.0$|\[::1?\]$|(?:.*\.)?localhost\.?$)/i.test(host);
}

export function setupCommand(origin: string, code: string, platform: Platform, reports: boolean,
  actions: boolean, cleanup: boolean, packages: boolean) {
  if (!/^https:\/\/[\w.:[\]-]+$/.test(origin) || !reachableHub(origin) || !/^[a-f0-9]{64}$/.test(code)) return "";
  const access = reports ? "report" : "trusted";
  let options = "none";
  if (reports && packages) options = "packages";
  if (!reports && actions) options = cleanup ? "cleanup" : "actions";
  return `printf '%s\\n' '${code}' | bash -c 'installer=$(curl -qfsS "$1/setup.sh") && exec bash -c "$installer" -- "$@"' -- '${origin}' ${platform} ${access} ${options}`;
}
