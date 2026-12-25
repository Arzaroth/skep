export function dollars(value: number | null): string {
  const amount = value ?? 0;
  return `US$${amount.toLocaleString("en-US", { maximumFractionDigits: amount < 10 ? 2 : 0 })}`;
}
