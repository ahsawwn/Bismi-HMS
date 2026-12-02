import type { ShiftWorkRow } from "@/features/shifts/schemas/shiftSchema";

/** One staff member's shifts on one business date (attendance "Shifts" table). */
export interface ShiftDay {
  key: string;
  businessDate: string;
  userId: number | null;
  fullName: string;
  shifts: ShiftWorkRow[];
  workedMinutes: number;
  lateMinutes: number;
  pauseCount: number;
  sessionCount: number;
}

export function groupShiftDays(rows: ShiftWorkRow[]): ShiftDay[] {
  const days = new Map<string, ShiftDay>();
  for (const row of rows) {
    const key = `${row.businessDate}:${row.userId ?? row.username ?? "?"}`;
    const day = days.get(key) ?? {
      key,
      businessDate: row.businessDate,
      userId: row.userId,
      fullName: row.fullName ?? row.username ?? "Unknown",
      shifts: [],
      workedMinutes: 0,
      lateMinutes: 0,
      pauseCount: 0,
      sessionCount: 0,
    };
    day.shifts.push(row);
    day.workedMinutes += row.workedMinutes;
    day.lateMinutes += row.lateMinutes;
    day.pauseCount += row.pauseCount;
    day.sessionCount += row.sessionCount;
    days.set(key, day);
  }
  return [...days.values()];
}

/** "3 users late this week, avg 12 min" over the late openings in `rows`. */
export function lateSummary(rows: ShiftWorkRow[]): { users: number; avgMinutes: number } {
  const late = rows.filter((row) => row.lateMinutes > 0);
  const users = new Set(late.map((row) => row.userId ?? row.username)).size;
  const total = late.reduce((sum, row) => sum + row.lateMinutes, 0);
  return { users, avgMinutes: late.length ? Math.round(total / late.length) : 0 };
}
