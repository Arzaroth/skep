import { ask, reason } from "./api.ts";

export interface Reply<Value> {
  error: string | null;
  value: Value | null;
}
export type Replies<Value> = Record<string, Reply<Value> | null>;

export const LOOK_AGAIN = 500;

export class Asking<Value> {
  replies = $state.raw<Replies<Value> | null>(null);
  problem = $state<string | null>(null);
  isAsking = $state(false);
  #turn = 0;

  waiting = $derived(Object.keys(this.replies ?? {}).filter((name) => this.replies?.[name] === null));

  async send(question: object, wait = LOOK_AGAIN, action = false) {
    const turn = ++this.#turn;
    this.problem = null;
    this.replies = null;
    this.isAsking = true;
    try {
      const { id } = await ask<{ id: string }>(
        action ? "/api/action" : "/api/ask", question, action ? { "X-Skep-Action": "control" } : undefined,
      );
      while (turn === this.#turn) {
        const { machines } = await ask<{ machines: Replies<Value> }>(`/api/ask?id=${id}`);
        if (turn !== this.#turn) return;
        this.replies = machines;
        if (Object.values(machines).every((reply) => reply !== null)) break;
        await new Promise((resolve) => setTimeout(resolve, wait));
      }
    } catch (problem) {
      if (turn === this.#turn) this.problem = reason(problem);
    }
    if (turn === this.#turn) this.isAsking = false;
  }

  forget() {
    this.#turn++;
    this.replies = null;
    this.problem = null;
    this.isAsking = false;
  }
}
