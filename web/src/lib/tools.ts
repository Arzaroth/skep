import type { Machine, Tool, Tools } from "./types.ts";

type Value<Name extends keyof Tools> = NonNullable<NonNullable<Tools[Name]>["value"]>;
export type Reading<V> = Tool<V> & { name: string };

export function readings<Name extends keyof Tools>(machines: Machine[], tool: Name): Reading<Value<Name>>[] {
  return machines.flatMap(({ name, report }) => {
    const reading = report?.tools?.[tool] as Tool<Value<Name>> | undefined;
    return reading?.read_at ? [{ name, ...reading }] : [];
  });
}

export function problems(tool: string, readings: Reading<unknown>[]): string[] {
  return readings.flatMap(({ name, error, value }) => {
    if (error) return [`${tool} fails on ${name}: ${error}.`];
    return value === null ? [`${tool} is not installed on ${name}.`] : [];
  });
}
