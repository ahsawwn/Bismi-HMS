import { format } from "date-fns";

/** SQLite `datetime('now')` stamps are UTC without a zone marker. */
export function parseUtcStamp(stamp: string): Date {
  return new Date(`${stamp.replace(" ", "T")}Z`);
}

/** "09:14" in the viewer's local time. */
export function formatClock(stamp: string | null): string {
  return stamp ? format(parseUtcStamp(stamp), "HH:mm") : "—";
}

/** "7h 05m"; null while still on duty. */
export function formatWorked(minutes: number | null): string {
  if (minutes === null) return "—";
  const hours = Math.floor(minutes / 60);
  const rest = String(minutes % 60).padStart(2, "0");
  return `${hours}h ${rest}m`;
}
