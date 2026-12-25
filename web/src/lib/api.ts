export class Refused extends Error {
  readonly status: number;

  constructor(message: string, status: number) {
    super(message);
    this.status = status;
  }
}

export async function ask<Value>(path: string, body?: unknown): Promise<Value> {
  const answer = await fetch(path, body === undefined ? {} : { method: "POST", body: JSON.stringify(body) });
  const value = await answer.json();
  if (!answer.ok) throw new Refused(value.error, answer.status);
  return value;
}

export function reason(problem: unknown): string {
  return problem instanceof Refused ? problem.message : "The hub does not answer";
}
