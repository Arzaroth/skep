import { ask, reason, Refused } from "./api.ts";
import type { History, Setups, State } from "./types.ts";

const REFRESH = 5000;
const READ_SETUPS_EVERY = 60;

class Hub {
  state = $state.raw<State | null>(null);
  setups = $state.raw<Setups | null>(null);
  lost = $state<string | null>(null);
  isOut = $state(false);
  hours = $state(24);
  now = $state(Date.now() / 1000);
  histories = $state.raw<Record<string, History & { hours: number }>>({});

  #ahead = 0;
  #timer = 0;
  #setupsAt = 0;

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
    try {
      const state = await ask<State>("/api/state");
      this.#ahead = state.now - Date.now() / 1000;
      this.#tick();
      this.state = state;
      this.lost = null;
      this.isOut = false;
      this.#loadSetups();
    } catch (problem) {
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
    if (this.now - this.#setupsAt < READ_SETUPS_EVERY) return;
    const setups = await ask<Setups>("/api/setups").catch(() => null);
    if (!setups) return;
    this.setups = setups;
    this.#setupsAt = this.now;
  }

  async loadHistory(name: string) {
    const hours = this.hours;
    const kept = this.histories[name];
    const step = Math.max(60, (hours * 3600) / 240);
    if (kept?.hours === hours && this.now - kept.end < step) return;
    const query = new URLSearchParams({ machine: name, hours: String(hours) });
    const history = await ask<History>(`/api/history?${query}`).catch(() => null);
    if (history && hours === this.hours) this.histories = { ...this.histories, [name]: { ...history, hours } };
  }

  async logIn(password: string) {
    await ask("/api/login", { password });
    await this.refresh();
  }

  async logOut() {
    await ask("/api/logout", {}).catch(() => {});
    this.#forget();
  }

  #forget() {
    clearTimeout(this.#timer);
    this.isOut = true;
    this.state = null;
    this.setups = null;
    this.#setupsAt = 0;
    this.histories = {};
  }
}

export const hub = new Hub();
