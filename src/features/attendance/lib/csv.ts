import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import type { AttendanceRecord } from "../schemas/attendanceSchema";
import { formatClock, formatWorked } from "./time";

/** RFC 4180 quoting; a leading =,+,-,@ is prefixed so Excel never runs it. */
function cell(value: string): string {
  const safe = /^[=+\-@]/.test(value) ? `'${value}` : value;
  return /[",\r\n]/.test(safe) ? `"${safe.replace(/"/g, '""')}"` : safe;
}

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
  // BOM so Excel opens UTF-8 names correctly.
  return `﻿${[header, ...lines].map((line) => line.map(cell).join(",")).join("\r\n")}\r\n`;
}

export function downloadCsv(filename: string, content: string): void {
  const url = URL.createObjectURL(new Blob([content], { type: "text/csv;charset=utf-8" }));
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 30_000);
}
