export class Refused extends Error {
  readonly status: number;

  constructor(message: string, status: number) {
    super(message);
    this.status = status;
  }
}

export async function ask<Value>(path: string, body?: unknown, headers?: HeadersInit): Promise<Value> {
  const answer = await fetch(path, body === undefined ? {} : { method: "POST", headers, body: JSON.stringify(body) });
  const value = await answer.json().catch(() => null);
  if (!answer.ok) throw new Refused(value?.error ?? `The hub answers with error ${answer.status}`, answer.status);
  if (value === null) throw new Refused("The hub sent an answer that cannot be read", answer.status);
  return value;
}

export function reason(problem: unknown): string {
  return problem instanceof Refused ? problem.message : "The hub does not answer";
}
