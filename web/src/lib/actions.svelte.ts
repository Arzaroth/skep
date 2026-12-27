import { Asking } from "./asking.svelte.ts";
import { availability, places } from "./fleet.ts";
import { hub } from "./hub.svelte.ts";
import type { CleanupTarget, Difference, Machine, Place, Reserved } from "./types.ts";

type Part = Difference["parts"][number];
type Action =
  | { kind: "reserve" | "release"; reserved: Reserved | null }
  | { kind: "pause" | "resume" }
  | { kind: "cancel" | "stop"; pid: number; started: string; program: string }
  | { kind: "load" | "unload"; model: string }
  | { kind: "clean"; what: string; targets: CleanupTarget[]; choice?: string; place?: Place }
  | { kind: "update"; tool: string; version: string }
  | { kind: "sync"; setting: { baseline: string; agent: string; item: string; part: Part } };

export type Request = Action & { machine: string };

export const actions = $state<{ selected: Request | null; tasks: Operation[] }>({ selected: null, tasks: [] });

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

const verbs = {
  update: "Updating", clean: "Deleting", reserve: "Reserving", release: "Releasing", pause: "Pausing", resume: "Resuming",
  cancel: "Cancelling", stop: "Stopping", load: "Loading", unload: "Unloading", sync: "Applying",
};

export class Operation {
  request = new Asking<boolean>();
  target: Request;
  started = hub.now;
  finished = $state<number | null>(null);
  problem = $state("");
  hidden = $state(false);

  constructor(target: Request) {
    this.target = target;
  }

  get verb() {
    return verbs[this.target.kind];
  }

  get subject() {
    const target = this.target;
    if (target.kind === "clean") return cleanupRequest(target)?.path;
    if ("pid" in target) return target.program + " (PID " + target.pid + ")";
    if ("tool" in target) return target.tool + " " + target.version;
    if ("model" in target) return target.model;
    if ("setting" in target) return target.setting.agent + " · " + target.setting.part.name;
    return target.kind === "pause" || target.kind === "resume" ? "Remote worker" : "Reservation";
  }

  matches(other: Request) {
    const target = this.target;
    if (target.machine !== other.machine || target.kind !== other.kind) return false;
    if (target.kind === "clean") {
      const chosen = cleanupRequest(target);
      return other.kind === "clean" && other.targets.some((t) => t.path === chosen?.path && t.stamp === chosen.stamp);
    }
    if ("pid" in target) return "pid" in other && target.pid === other.pid && target.started === other.started;
    if ("tool" in target) return "tool" in other && target.tool === other.tool && target.version === other.version;
    if ("model" in target) return "model" in other && target.model === other.model;
    if ("setting" in target) {
      if (!("setting" in other)) return false;
      const a = target.setting, b = other.setting;
      return a.agent === b.agent && a.item === b.item && a.baseline === b.baseline &&
        a.part.name === b.part.name && a.part.found === b.part.found && a.part.wanted === b.part.wanted;
    }
    if ("reserved" in target) return "reserved" in other && target.reserved?.until === other.reserved?.until;
    return true;
  }
}

export function running(machine: string) {
  return actions.tasks.find((task) => task.target.machine === machine && task.finished === null);
}

export function current(target: Request) {
  return actions.tasks.find((task) => !task.problem && task.matches(target));
}

export function submit(target: Request, amounts?: { minutes: number; ram?: number; vram?: number; cpus?: number }) {
  if (running(target.machine) || current(target) || !(target.kind === "clean" ? canClean(target.machine) : enabled(target.machine))) return;
  const payload = target.kind === "reserve"
    ? { ...target, ...amounts }
    : target.kind === "clean" ? cleanupRequest(target)
    : "pid" in target ? { machine: target.machine, kind: target.kind, pid: target.pid, started: target.started } : target;
  if (!payload) return;
  const task = new Operation(target);
  actions.tasks = actions.tasks.filter((old) => old.target.machine !== target.machine || !!old.problem);
  actions.tasks.push(task);
  void task.request.send(payload, 500, true).then(() => {
    if (!actions.tasks.includes(task)) return;
    const reply = task.request.replies?.[target.machine];
    if (reply?.value !== true) {
      task.problem = task.request.problem ?? reply?.error ?? "No confirmation received. Check the latest report before trying again.";
    }
    task.finished = hub.now;
  });
  return task;
}

export function forgetActions() {
  for (const task of actions.tasks) task.request.forget();
  actions.tasks = [];
  actions.selected = null;
}

export function withPendingCleanup(machines: Machine[]) {
  const rows = places(machines);
  for (const { target, finished } of actions.tasks) {
    if (finished !== null || target.kind !== "clean" || !target.place || !machines.some((m) => m.name === target.machine)) continue;
    const row = { ...target.place, machine: target.machine };
    const index = rows.findIndex((p) => p.machine === row.machine && p.what === row.what && p.folder === row.folder);
    if (index < 0) rows.push(row);
    else rows[index] = row;
  }
  return rows.sort((a, b) => b.size - a.size);
}
