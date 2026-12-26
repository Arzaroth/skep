import { ask, reason } from "./api.ts";

export interface Session {
  agent: string;
  folder: string;
  session: string;
  resume: string;
  at: number;
  matches: number;
  shown: { who: string; text: string }[];
}
export interface Reply {
  error: string | null;
  value: { spaces: string[]; space: string | null; found: Session[]; notes: string[] } | null;
}
export type Replies = Record<string, Reply | null>;

const LOOK_AGAIN = 500;

export function phrases(text: string): string[] {
  return [...text.matchAll(/"([^"]+)"|[^\s"]+/g)].map(([word, quoted]) => (quoted ?? word).trim()).filter(Boolean);
}

export function pieces(text: string, words: string[]): { text: string; isMatch: boolean }[] {
  const known = words.flatMap((word) => word.toLowerCase().split(/\s+/));
  const isWord = (part: string) => part.toLowerCase().split(/[^\p{L}\p{N}]+/u).some((one) => one && known.some((word) => word.includes(one)));
  return text
    .split(/(\[[^[\]]+\])/)
    .filter(Boolean)
    .map((part) => {
      const inside = part.slice(1, -1);
      return part.startsWith("[") && part.endsWith("]") && isWord(inside) ? { text: inside, isMatch: true } : { text: part, isMatch: false };
    });
}

export const sessions = (replies: Replies): (Session & { machine: string })[] =>
  Object.entries(replies)
    .flatMap(([machine, reply]) => (reply?.value?.found ?? []).map((found) => ({ ...found, machine })))
    .sort((a, b) => b.at - a.at);

class Finder {
  text = $state("");
  days = $state(0);
  space = $state("");
  words = $state.raw<string[]>([]);
  replies = $state.raw<Replies | null>(null);
  problem = $state<string | null>(null);
  isAsking = $state(false);
  #turn = 0;

  async find(wait = LOOK_AGAIN) {
    const words = phrases(this.text);
    if (!words.length) return;
    const turn = ++this.#turn;
    this.problem = null;
    this.isAsking = true;
    this.replies = null;
    this.words = words;
    try {
      const search = { words, space: this.space || null, days: this.days || null };
      const { id } = await ask<{ id: string }>("/api/search", search);
      while (turn === this.#turn) {
        const { machines } = await ask<{ machines: Replies }>(`/api/search?id=${id}`);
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
    this.text = "";
    this.space = "";
    this.days = 0;
    this.words = [];
  }
}

export const finder = new Finder();
