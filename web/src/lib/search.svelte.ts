import { Asking, LOOK_AGAIN, type Replies } from "./asking.svelte.ts";

export interface Session {
  agent: string;
  folder: string;
  session: string;
  resume: string;
  at: number;
  matches: number;
  shown: { who: string; text: string }[];
}
export interface Found {
  spaces: string[];
  space: string | null;
  found: Session[];
  notes: string[];
}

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

export const sessions = (replies: Replies<Found>): (Session & { machine: string })[] =>
  Object.entries(replies)
    .flatMap(([machine, reply]) => (reply?.value?.found ?? []).map((found) => ({ ...found, machine })))
    .sort((a, b) => b.at - a.at);

class Finder extends Asking<Found> {
  text = $state("");
  days = $state(0);
  space = $state("");
  words = $state.raw<string[]>([]);

  async find(wait = LOOK_AGAIN) {
    const words = phrases(this.text);
    if (!words.length) return;
    this.words = words;
    await this.send({ search: { words, space: this.space || null, days: this.days || null } }, wait);
  }

  override forget() {
    super.forget();
    this.text = "";
    this.space = "";
    this.days = 0;
    this.words = [];
  }
}

export const finder = new Finder();
