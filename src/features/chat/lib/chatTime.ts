import type { ChatMessage } from "../schemas/chatSchema";

/** SQLite UTC `YYYY-MM-DD HH:MM:SS` → Date. */
export function parseStamp(stamp: string): Date {
  return new Date(`${stamp.replace(" ", "T")}Z`);
}

export const EDIT_WINDOW_MS = 15 * 60_000;
export const DELETE_WINDOW_MS = 60_000;
const RUN_WINDOW_MS = 5 * 60_000;

export function canEdit(message: ChatMessage, userId: number | undefined, now = Date.now()): boolean {
  return message.senderId === userId && !message.deletedAt && now - parseStamp(message.createdAt).getTime() <= EDIT_WINDOW_MS;
}

export function canDelete(message: ChatMessage, userId: number | undefined, now = Date.now()): boolean {
  return message.senderId === userId && !message.deletedAt && now - parseStamp(message.createdAt).getTime() <= DELETE_WINDOW_MS;
}

function dayKey(date: Date): string {
  return `${date.getFullYear()}-${date.getMonth()}-${date.getDate()}`;
}

/** "Today", "Yesterday", else the local date ("Mon, 7 Dec 2026"). */
export function dayLabel(date: Date, now = new Date()): string {
  const yesterday = new Date(now);
  yesterday.setDate(now.getDate() - 1);
  if (dayKey(date) === dayKey(now)) return "Today";
  if (dayKey(date) === dayKey(yesterday)) return "Yesterday";
  return date.toLocaleDateString(undefined, { weekday: "short", day: "numeric", month: "short", year: "numeric" });
}

export function timeLabel(stamp: string): string {
  return parseStamp(stamp).toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" });
}

export interface ThreadRow {
  message: ChatMessage;
  /** Set on the first message of a day. */
  day: string | null;
  /** First of a run by one sender within 5 minutes: show name + time. */
  showHeader: boolean;
}

/** Day separators and sender runs (same sender, same day, ≤5 min apart). */
export function threadRows(messages: readonly ChatMessage[], now = new Date()): ThreadRow[] {
  return messages.map((message, index) => {
    const at = parseStamp(message.createdAt);
    const previous = index > 0 ? messages[index - 1] : null;
    const previousAt = previous ? parseStamp(previous.createdAt) : null;
    const newDay = !previousAt || dayKey(previousAt) !== dayKey(at);
    const sameRun =
      !newDay && previous?.senderId === message.senderId && at.getTime() - (previousAt?.getTime() ?? 0) <= RUN_WINDOW_MS;
    return { message, day: newDay ? dayLabel(at, now) : null, showHeader: !sameRun };
  });
}

export function railTime(stamp: string, now = new Date()): string {
  const date = parseStamp(stamp);
  const label = dayLabel(date, now);
  return label === "Today" ? timeLabel(stamp) : label === "Yesterday" ? label : date.toLocaleDateString(undefined, { day: "numeric", month: "short" });
}
