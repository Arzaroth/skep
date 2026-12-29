import { Asking, type Replies } from "./asking.svelte.ts";
import { currentReport, places } from "./fleet.ts";
import { hub } from "./hub.svelte.ts";
import { canFastForward, tools, preview, freshRelease, type Checkout, type Inspection } from "./inspect.ts";
import type { CleanupTarget, Difference, Machine, Place, Reserved } from "./types.ts";

type Part = Difference["parts"][number];
type Action =
  | { kind: "reserve" | "release"; reserved: Reserved | null }
  | { kind: "pause" | "resume" }
  | { kind: "cancel" | "stop"; pid: number; started: string; program: string }
  | { kind: "load" | "unload"; model: string }
  | { kind: "clean"; what: string; targets: CleanupTarget[]; choice?: string; place?: Place }
  | { kind: "update"; tool: string; version: string; stamp?: string; available?: string; checked_at?: number }
  | { kind: "sync"; setting: { baseline: string; agent: string; item: string; part: Part } };

export type Request = Action & { machine: string };

export type Update = Extract<Request, { kind: "update" }>;

export const dotfiles = $state({ revision: 0 });

export const actions = $state<{ selected: Exclude<Request, Update> | null; tasks: Operation[]; updates: Update[] }>({ selected: null, tasks: [], updates: [] });

const machines = $derived(new Map(hub.state?.machines.map((machine) => [machine.name, machine])));

export function enabled(name: string) {
  const machine = machines.get(name);
  return !hub.lost && !!machine && !!currentReport(machine, hub.now)?.controls;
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
  readonly steps: Request[];
  index = $state(0);
  queued = $state(false);
  confirmed = $state(0);
  attempted = $state(0);
  started = hub.now;
  finished = $state<number | null>(null);
  problem = $state("");
  hidden = $state(false);

  constructor(target: Request, rest: Update[] = []) {
    this.steps = [target, ...rest];
  }

  get target() {
    return this.steps[this.index]!;
  }

  get verb() {
    return verbs[this.target.kind];
  }

  get subject() {
    const target = this.target;
    if (target.kind === "clean") return cleanupRequest(target)?.path;
    if ("pid" in target) return target.program + " (PID " + target.pid + ")";
    if ("tool" in target) {
      const prefix = this.steps.length > 1 ? (this.index + 1) + " of " + this.steps.length + " · " : "";
      if (target.stamp) return target.tool + " " + target.version.slice(0, 10) + " · " + target.stamp;
      return prefix + target.tool + " " + target.version + (target.available ? " → " + target.available : "");
    }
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
    if ("tool" in target) return "tool" in other && target.tool === other.tool && target.version === other.version && target.stamp === other.stamp && target.available === other.available;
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

const key = (update: Update) => JSON.stringify([update.machine, update.tool, update.version]);
const confirmed = $derived(new Set(actions.updates.map(key)));

export function confirmedUpdate(target: Request) {
  return target.kind === "update" && confirmed.has(key(target));
}

export function inspectedUpdates(requested: Update[], replies: Replies<Inspection>) {
  const completed = new Set(requested.filter(({ machine, tool }) => {
    const reply = replies[machine];
    return !reply?.error && !!reply?.value?.tools?.[tool];
  }));
  actions.updates = actions.updates.filter((update) => !completed.has(update));
  return requested.length - completed.size;
}

export function submit(target: Request, amounts?: { minutes: number; ram?: number; vram?: number; cpus?: number }) {
  if (running(target.machine) || current(target) || confirmedUpdate(target) || !(target.kind === "clean" ? canClean(target.machine) : enabled(target.machine))) return;
  const payload = target.kind === "reserve"
    ? { ...target, ...amounts }
    : target.kind === "clean" ? cleanupRequest(target)
    : "pid" in target ? { machine: target.machine, kind: target.kind, pid: target.pid, started: target.started } : target;
  if (!payload) return;
  const task = new Operation(target);
  actions.tasks = actions.tasks.filter((old) => old.target.machine !== target.machine || !!old.problem);
  actions.tasks.push(task);
  void execute(task, payload);
  return task;
}

async function execute(task: Operation, payload: object) {
  const machine = task.target.machine;
  task.queued = false;
  for (const [index, target] of task.steps.entries()) {
    if (!actions.tasks.includes(task)) return;
    task.index = index;
    if (!enabled(machine)) {
      task.problem = "Machine unavailable. Remaining updates were skipped.";
      break;
    }
    let action = index === 0 ? payload : target;
    if (target.kind === "update" && target.tool !== "Dotfiles") {
      if (!target.available || !freshRelease(target.checked_at, hub.now)) {
        task.problem = "The release check expired. Read Versions again.";
        break;
      }
      action = { ...target, kind: "upgrade" };
    }
    task.attempted++;
    await task.request.send(action, 500, true);
    if (!actions.tasks.includes(task)) return;
    const reply = task.request.replies?.[machine];
    if (reply?.value !== true) {
      task.problem = task.request.problem ?? reply?.error ?? "No confirmation received. Check the latest report before trying again.";
      break;
    }
    task.confirmed++;
    if (target.kind === "update" && target.tool !== "Dotfiles") actions.updates.push(target);
  }
  task.finished = hub.now;
  if (task.target.kind === "update" && task.target.tool === "Dotfiles") dotfiles.revision++;
}

export function dotfilesTargets(machine: string, value: Checkout | null | undefined): Update[] {
  if (!enabled(machine) || running(machine) || !value || !canFastForward(value)) return [];
  const target: Update = { machine, kind: "update", tool: "Dotfiles", version: value.head, stamp: value.branch + " " + value.upstream };
  return current(target) ? [] : [target];
}

export function updateTargets(machine: string, value: Inspection | null | undefined): Update[] {
  if (!enabled(machine) || running(machine)) return [];
  return tools.flatMap((tool) => {
    const version = value?.tools?.[tool];
    const { available, label } = preview(value, tool, hub.now);
    if (!version || !available || label) return [];
    const target: Update = { machine, kind: "update", tool, version, available, checked_at: value?.releases?.[tool]?.checked_at };
    return current(target) || confirmedUpdate(target) ? [] : [target];
  });
}

export function updateMany(groups: Update[][]) {
  const names = new Set<string>();
  const pending: Operation[] = [];
  for (const [first, ...rest] of groups) {
    if (!first || names.has(first.machine) || !enabled(first.machine) || running(first.machine)) return false;
    names.add(first.machine);
    if ([first, ...rest].some((target) => target.machine !== first.machine || current(target) || confirmedUpdate(target))) return false;
    const task = new Operation(first, rest);
    task.queued = true;
    pending.push(task);
  }
  if (!pending.length) return false;
  actions.tasks = actions.tasks.filter((old) => !names.has(old.target.machine) || !!old.problem);
  actions.tasks.push(...pending);
  const next = pending.values();
  async function worker() {
    for (const task of next) await execute(task, task.target);
  }
  for (let i = 0; i < Math.min(4, pending.length); i++) void worker();
  return true;
}

export function forgetActions() {
  for (const task of actions.tasks) task.request.forget();
  actions.tasks = [];
  actions.updates = [];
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
