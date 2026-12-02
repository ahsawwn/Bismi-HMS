/** Night stamps are local `YYYY-MM-DD HH:MM:SS` strings from the server. */
export function timeOf(stamp: string | null | undefined): string {
  return stamp ? stamp.slice(11, 16) : "—";
}

function toDate(stamp: string): Date {
  return new Date(stamp.replace(" ", "T"));
}

/** "in 2h 15m" from the server's `now` to `target` (both server-local). */
export function untilText(now: string, target: string): string {
  const minutes = Math.round((toDate(target).getTime() - toDate(now).getTime()) / 60_000);
  if (minutes <= 0) return "now";
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  if (hours === 0) return `in ${rest}m`;
  return rest === 0 ? `in ${hours}h` : `in ${hours}h ${rest}m`;
}

/** Whether the server's clock has passed `target`. */
export function isPast(now: string, target: string | null): boolean {
  return target !== null && toDate(now).getTime() >= toDate(target).getTime();
}

export const TONE = {
  bad: "border-destructive/50 bg-destructive/10 text-destructive",
  warn: "border-amber-500/50 bg-amber-500/10 text-amber-700 dark:text-amber-300",
  good: "border-emerald-500/50 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300",
  muted: "bg-card",
} as const;
