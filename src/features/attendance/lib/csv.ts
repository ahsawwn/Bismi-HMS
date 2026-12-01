import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { toCsv } from "@/shared/lib/csv";
import type { AttendanceRecord } from "../schemas/attendanceSchema";
import { formatClock, formatWorked } from "./time";

export function attendanceCsv(rows: AttendanceRecord[]): string {
  const header = ["Date", "User", "Role", "Check-in", "Check-out", "Worked", "Shift close OTP used"];
  const lines = rows.map((row) => [
    formatDisplayDate(row.businessDate),
    row.fullName,
    row.roleLabel,
    formatClock(row.checkInAt),
    formatClock(row.checkOutAt),
    formatWorked(row.workedMinutes),
    row.shiftCloseOtpUsed ? "Yes" : "No",
  ]);
  return toCsv([header, ...lines]);
}
