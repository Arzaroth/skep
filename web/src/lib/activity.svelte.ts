import { ask, reason } from "./api.ts";
import { Asking, type Replies } from "./asking.svelte.ts";

export type Kind = "job" | "killed" | "missed" | "alert" | "setup" | "skep";
export interface Event {
  at: number;
  machine: string;
  kind: Kind;
  title: string;
  project: string;
  detail: string;
}
export interface Activity {
  now: number;
  events: Event[];
  left_out: number;
}
export interface Entry {
  at: number;
  from: string;
  text: string;
  is_bad: boolean;
}
export interface Log {
  entries: Entry[];
  notes: string[];
}

const READ_EVERY = 30;

export function byDay<Row extends { at: number }>(rows: Row[], now: number): [string, Row[]][] {
  const day = (at: number) => new Date(at * 1000).toDateString();
  const name = (at: number) => {
    if (day(at) === day(now)) return "Today";
    const before = new Date(now * 1000);
    before.setDate(before.getDate() - 1);
    if (day(at) === before.toDateString()) return "Yesterday";
    return new Date(at * 1000).toLocaleDateString("en-GB", { weekday: "long", day: "numeric", month: "long" });
  };
  return [...Map.groupBy(rows, ({ at }) => name(at))];
}

export const lines = (replies: Replies<Log>): (Entry & { machine: string })[] =>
  Object.entries(replies)
    .flatMap(([machine, reply]) => (reply?.value?.entries ?? []).map((entry) => ({ ...entry, machine })))
    .sort((a, b) => b.at - a.at);

class Past {
  days = $state(1);
  activity = $state.raw<Activity | null>(null);
  lost = $state<string | null>(null);
  log = new Asking<Log>();
  #turn = 0;
  #read = { at: 0, days: 0 };

  async load(now: number) {
    const days = this.days;
    if (days === this.#read.days && now - this.#read.at < READ_EVERY) return;
    if (days !== this.#read.days) this.activity = null;
    this.#read = { at: now, days };
    const turn = ++this.#turn;
    try {
      const activity = await ask<Activity>(`/api/activity?days=${days}`);
      if (turn !== this.#turn) return;
      this.activity = activity;
      this.lost = null;
    } catch (problem) {
      if (turn === this.#turn) this.lost = reason(problem);
    }
  }

  readLogs() {
    return this.log.send({ log: { most: 100 } });
  }

  forget() {
    this.#turn++;
    this.#read = { at: 0, days: 0 };
    this.activity = null;
    this.lost = null;
    this.days = 1;
    this.log.forget();
  }
}

export const past = new Past();
