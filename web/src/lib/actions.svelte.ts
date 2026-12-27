import { availability } from "./fleet.ts";
import { hub } from "./hub.svelte.ts";
import type { CleanupTarget, Difference, Reserved } from "./types.ts";

type Part = Difference["parts"][number];
type Action =
  | { kind: "reserve" | "release"; reserved: Reserved | null }
  | { kind: "pause" | "resume" }
  | { kind: "cancel" | "stop"; pid: number; started: string; program: string }
  | { kind: "load" | "unload"; model: string }
  | { kind: "clean"; what: string; targets: CleanupTarget[]; choice?: string }
  | { kind: "sync"; setting: { baseline: string; agent: string; item: string; part: Part } };

export type Request = Action & { machine: string };

export const actions = $state<{ selected: Request | null }>({ selected: null });

const machines = $derived(new Map(hub.state?.machines.map((machine) => [machine.name, machine])));

export function enabled(name: string) {
  const machine = machines.get(name);
  return !hub.lost && !!machine?.report?.controls && availability(machine, hub.now) !== "unavailable";
}

export function cleanupRequest(action: Extract<Request, { kind: "clean" }>) {
  const { machine, targets, choice } = action;
  const folder = targets.length === 1 ? targets[0] : targets.find(({ path }) => path === choice);
  if (!folder) return null;
  return { machine, kind: action.kind, path: folder.path, stamp: folder.stamp };
}

export function canClean(name: string) {
  return enabled(name) && machines.get(name)?.report?.cleanup === true;
}

export function canSync(agent: string, item: string, part: Part) {
  if (![part.found, part.wanted].every((v) => v && /^[a-z0-9._+:/-]{1,100}$/i.test(v))) return false;
  return (agent === "Codex" && item === "config.toml" && ["model", "model_reasoning_effort", "model_verbosity", "personality"].includes(part.name))
    || (agent === "Claude Code" && item === "settings.json" && ["model", "effortLevel", "language"].includes(part.name))
    || (agent === "OpenCode" && item === "opencode.json" && ["model", "small_model"].includes(part.name));
}
