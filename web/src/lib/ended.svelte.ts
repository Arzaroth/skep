import { ask, reason } from "./api.ts";
import type { Ended } from "./types.ts";

export interface Ending {
  at: number;
  machine: string;
  run: Ended | null;
}
export interface Endings {
  jobs: Ending[];
  next: number | null;
}

// The newest page over what was read before. Without an overlap jobs may lie between the two, so reading starts again.
export function renew(known: Endings | null, page: Endings): Endings {
  const from = page.jobs.at(-1)?.at;
  if (!known || page.next === null || from === undefined || (known.jobs[0]?.at ?? 0) < from) return page;
  const older = known.jobs.filter(({ at }) => at < from);
  return older.length ? { jobs: [...page.jobs, ...older], next: known.next } : page;
}

export class EndedJobs {
  list = $state.raw<Endings | null>(null);
  lost = $state<string | null>(null);
  isReading = $state(false);
  #turn = 0;
  #query = "";

  async open(machine: string, killed: boolean) {
    const query = new URLSearchParams({ ...(machine && { machine }), ...(killed && { killed: "1" }) }).toString();
    if (query !== this.#query) this.list = null;
    this.#query = query;
    await this.#read(null);
  }

  async more() {
    const next = this.list?.next;
    if (next && !this.isReading) await this.#read(next);
  }

  async #read(before: number | null) {
    const turn = ++this.#turn;
    this.isReading = true;
    try {
      const query = new URLSearchParams(this.#query);
      if (before) query.set("before", String(before));
      const page = await ask<Endings>(`/api/ended?${query}`);
      if (turn !== this.#turn) return;
      this.list = before ? { jobs: [...(this.list?.jobs ?? []), ...page.jobs], next: page.next } : renew(this.list, page);
      this.lost = null;
    } catch (problem) {
      if (turn === this.#turn) this.lost = reason(problem);
    }
    if (turn === this.#turn) this.isReading = false;
  }

  close() {
    this.#turn++;
  }
}
