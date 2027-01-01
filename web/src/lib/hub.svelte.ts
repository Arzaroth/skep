import { ask, reason, Refused, setBaseline } from "./api.ts";
import { cellSize } from "./comb.ts";
import { readable } from "./fleet.ts";
import { deviceSymbol, looks, updateIdentity, type Identity } from "./look.ts";
import type { History, Setups, State, Usage } from "./types.ts";

const REFRESH = 5000;
const READ_SETUPS_EVERY = 60;
const READ_USAGE_EVERY = 60;

export type Past = { hours: number } & ({ history: History; lost: string | null } | { history: null; lost: string });

class Hub {
  state = $state.raw<State | null>(null);
  setups = $state.raw<Setups | null>(null);
  lost = $state<string | null>(null);
  isOut = $state(false);
  stillIn = $state(false);
  hours = $state(24);
  now = $state(Date.now() / 1000);
  histories = $state.raw<Record<string, Past>>({});
  setupsLost = $state<string | null>(null);
  usage = $state.raw<Usage | null>(null);
  usageLost = $state<string | null>(null);
  looks = $state.raw(new Map<string, Identity>());

  symbols = $derived(new Map(this.state?.machines.map(machine => [
    machine.name, deviceSymbol(machine, this.looks.get(machine.name)?.glyph ?? "tower"),
  ])));

  identify(name: string, change: Partial<Identity>) {
    const before = this.looks.get(name);
    if (!before) return;
    const look = updateIdentity(name, before, change);
    this.looks = new Map(this.looks).set(name, look);
  }

  cell = $derived(cellSize(Math.max(0, ...readable(this.state?.machines ?? []).map(({ report }) => report.ram_total))));
  pointed = $state<string | null>(null);

  #ahead = 0;
  #timer = 0;
  #setupsAt = 0;
  #comparison = 0;
  #readingSetups = false;
  savingBaseline = $state(false);
  #usageAt = 0;
  #session = 0;
  #reading = 0;

  start() {
    setInterval(() => this.#tick(), 1000);
    document.addEventListener("visibilitychange", () => document.hidden || this.refresh());
    this.refresh();
  }

  #tick() {
    this.now = Date.now() / 1000 + this.#ahead;
  }

  async refresh() {
    clearTimeout(this.#timer);
    const session = this.#session;
    const reading = ++this.#reading;
    try {
      const state = await ask<State>("/api/state");
      if (session !== this.#session || reading !== this.#reading) return;
      this.#ahead = state.now - Date.now() / 1000;
      this.#tick();
      this.looks = looks(state.machines.map(({ name }) => name), this.looks);
      this.state = state;
      this.lost = null;
      this.isOut = false;
      this.stillIn = false;
      this.#loadSetups();
    } catch (problem) {
      if (session !== this.#session || reading !== this.#reading) return;
      if (problem instanceof Refused && problem.status === 401) {
        this.#forget();
        return;
      }
      this.lost ??= reason(problem);
    }
    clearTimeout(this.#timer);
    if (!document.hidden) this.#timer = setTimeout(() => this.refresh(), REFRESH);
  }

  async #loadSetups() {
    if (this.#readingSetups || this.savingBaseline || this.now - this.#setupsAt < READ_SETUPS_EVERY) return;
    this.#readingSetups = true;
    const request = this.#comparison;
    try {
      const setups = await ask<Setups>("/api/setups");
      if (request !== this.#comparison) return;
      this.setups = setups;
      this.setupsLost = null;
      this.#setupsAt = this.now;
    } catch (problem) {
      if (request === this.#comparison) this.setupsLost = reason(problem);
    } finally {
      if (request === this.#comparison) this.#readingSetups = false;
    }
  }

  chooseBaseline(machine: string) {
    return this.saveComparison(() => setBaseline(machine));
  }

  async saveComparison(save: () => Promise<Setups>) {
    if (this.savingBaseline) return;
    const request = ++this.#comparison;
    this.#readingSetups = false;
    this.savingBaseline = true;
    try {
      const updated = await save();
      if (request !== this.#comparison) return;
      this.setups = updated;
      this.setupsLost = null;
      this.#setupsAt = this.now;
    } catch (problem) {
      if (request === this.#comparison) {
        this.#setupsAt = 0;
        this.setupsLost = `The hub couldn’t confirm the comparison change. ${reason(problem)}`;
      }
    } finally {
      if (request === this.#comparison) this.savingBaseline = false;
    }
  }

  async loadUsage() {
    if (this.now - this.#usageAt < READ_USAGE_EVERY) return;
    this.#usageAt = this.now;
    const session = this.#session;
    try {
      const usage = await ask<Usage>("/api/usage");
      if (session !== this.#session) return;
      this.usage = usage;
      this.usageLost = null;
    } catch (problem) {
      if (session !== this.#session) return;
      this.usageLost = reason(problem);
    }
  }

  async loadHistory(name: string) {
    const hours = this.hours;
    const session = this.#session;
    const kept = this.past(name);
    const step = Math.max(60, (hours * 3600) / 240);
    if (kept?.history && this.now - kept.history.end < step) return;
    const query = new URLSearchParams({ machine: name, hours: String(hours) });
    let past: Past;
    try {
      past = { hours, history: await ask<History>(`/api/history?${query}`), lost: null };
    } catch (problem) {
      past = { hours, history: kept?.history ?? null, lost: reason(problem) };
    }
    if (session === this.#session && hours === this.hours) this.histories = { ...this.histories, [name]: past };
  }

  past(name: string): Past | undefined {
    const past = this.histories[name];
    return past?.hours === this.hours ? past : undefined;
  }

  async logIn(password: string) {
    await ask("/api/login", { password });
    await this.refresh();
    if (this.state) return;
    if (!this.lost) throw new Refused("The browser did not keep the log in", 401);
    this.isOut = false;
  }

  async logOut() {
    const stillIn = await ask("/api/logout", {}).then(
      () => false,
      (problem) => !(problem instanceof Refused && problem.status === 401),
    );
    this.#forget();
    this.stillIn = stillIn;
  }

  #forget() {
    this.#session += 1;
    this.#comparison++;
    this.#readingSetups = false;
    this.savingBaseline = false;
    clearTimeout(this.#timer);
    this.isOut = true;
    this.lost = null;
    this.looks = new Map();
    this.state = null;
    this.setups = null;
    this.setupsLost = null;
    this.#setupsAt = 0;
    this.usage = null;
    this.usageLost = null;
    this.#usageAt = 0;
    this.histories = {};
  }
}

export const hub = new Hub();
