export function dollars(value: number | null): string {
  const amount = value ?? 0;
  return `US$${amount.toLocaleString("en-US", {
    minimumFractionDigits: amount > 0 && amount < 10 ? 2 : 0,
    maximumFractionDigits: amount < 10 ? 2 : 0,
  })}`;
}
