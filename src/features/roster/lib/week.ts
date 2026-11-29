import { addDays, differenceInCalendarDays, format, parseISO, startOfWeek } from "date-fns";

import type { ShiftType } from "../schemas/rosterSchema";

export const toIso = (date: Date) => format(date, "yyyy-MM-dd");

/** Weeks start on Monday. */
export function weekStart(date: Date): Date {
  return startOfWeek(date, { weekStartsOn: 1 });
}

export function weekDays(start: Date): string[] {
  return Array.from({ length: 7 }, (_, i) => toIso(addDays(start, i)));
}

/** Inclusive day count between two ISO dates (0 when reversed). */
export function dayCount(from: string, to: string): number {
  if (!from || !to) return 0;
  return Math.max(0, differenceInCalendarDays(parseISO(to), parseISO(from)) + 1);
}

export const SHIFT_LABEL: Record<ShiftType, string> = {
  morning: "Morning",
  evening: "Evening",
  night: "Night",
  off: "Off",
};

/** Suggested hours when a shift type is picked. */
export const SHIFT_DEFAULT_TIMES: Record<ShiftType, [string, string] | null> = {
  morning: ["08:00", "14:00"],
  evening: ["14:00", "20:00"],
  night: ["20:00", "08:00"],
  off: null,
};
