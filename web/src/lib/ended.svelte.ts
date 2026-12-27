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

// A report holds the jobs of a day, so a machine that was away can still add some that old.
const MAY_CHANGE = 25 * 3600;

export class EndedJobs {
  list = $state.raw<Endings | null>(null);
  lost = $state<string | null>(null);
  isReading = $state(false);
  #turn = 0;
  #query = "";
  #isStale = false;

  async open(machine: string, killed: boolean) {
    const query = new URLSearchParams({ ...(machine && { machine }), ...(killed && { killed: "1" }) }).toString();
    if (query === this.#query && this.isReading) {
      this.#isStale = true;
      return;
    }
    if (query !== this.#query) this.list = null;
    this.#query = query;
    await this.#renew();
  }

  async more() {
    const next = this.list?.next;
    if (next && !this.isReading) await this.#read({ before: next }, (page) => ({ jobs: [...(this.list?.jobs ?? []), ...page.jobs], next: page.next }));
  }

  again = () => this.#renew();

  #renew() {
    this.#isStale = false;
    const jobs = this.list?.jobs ?? [];
    const last = jobs.at(-1);
    return this.#read(last && jobs[0] ? { since: Math.max(last.at, jobs[0].at - MAY_CHANGE) } : {}, (page) => renew(this.list, page));
  }

  async #read(range: Record<string, number>, join: (page: Endings) => Endings) {
    const turn = ++this.#turn;
    this.isReading = true;
    try {
      const query = new URLSearchParams(this.#query);
      for (const [name, at] of Object.entries(range)) query.set(name, String(at));
      const page = await ask<Endings>(`/api/ended?${query}`);
      if (turn !== this.#turn) return;
      this.list = join(page);
      this.lost = null;
    } catch (problem) {
      if (turn === this.#turn) this.lost = reason(problem);
    }
    if (turn !== this.#turn) return;
    this.isReading = false;
    if (this.#isStale) await this.#renew();
  }

  close() {
    this.#turn++;
  }
}
