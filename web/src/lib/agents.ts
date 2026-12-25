import type { Difference, Setups } from "./types.ts";

export interface Cell {
  state: "same" | "differs" | "missing" | "extra" | "absent" | "unreadable";
  differences: Difference[];
}
export interface Row {
  agent: string;
  cells: Map<string, Cell>;
}

function cell(agent: string, agents: string[], differences: Difference[]): Cell {
  const own = differences.filter((difference) => difference.agent === agent);
  const whole = own.find((difference) => !difference.item);
  if (whole?.what === "missing" || whole?.what === "extra" || whole?.what === "unreadable")
    return { state: whole.what, differences: own };
  if (own.length) return { state: "differs", differences: own };
  return { state: agents.includes(agent) ? "same" : "absent", differences: [] };
}

export function rows({ baseline_agents, machines }: Setups): Row[] {
  const names = new Set([...baseline_agents, ...Object.values(machines).flatMap(({ agents }) => agents)]);
  return [...names].sort().map((agent) => ({
    agent,
    cells: new Map(
      Object.entries(machines).map(([name, { agents, differences }]) => [name, cell(agent, agents, differences)]),
    ),
  }));
}
