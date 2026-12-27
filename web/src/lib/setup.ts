export interface Invitation { code: string; until: number }

export type Platform = "linux" | "mac";

export function setupCommand(origin: string, code: string, platform: Platform, reports: boolean,
  actions: boolean, cleanup: boolean, packages: boolean) {
  if (!/^https?:\/\/[\w.:[\]-]+$/.test(origin) || !/^[a-f0-9]{64}$/.test(code)) return "";
  const access = reports ? "report" : "trusted";
  const options = reports ? packages ? "packages" : "none" : !actions ? "none" : cleanup ? "cleanup" : "actions";
  return `printf '%s\\n' '${code}' | bash -c "$(curl -qfsS '${origin}/setup.sh')" -- '${origin}' ${platform} ${access} ${options}`;
}
