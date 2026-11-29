import type { ColumnDef } from "@tanstack/react-table";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { formatClock, formatWorked } from "../lib/time";
import type { AttendanceRecord } from "../schemas/attendanceSchema";

export const historyColumns: ColumnDef<AttendanceRecord>[] = [
  {
    accessorKey: "businessDate",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Date" />,
    cell: ({ row }) => (
      <span className="tabular whitespace-nowrap">{formatDisplayDate(row.original.businessDate)}</span>
    ),
  },
  {
    accessorKey: "fullName",
    header: ({ column }) => <DataTableColumnHeader column={column} title="User" />,
    cell: ({ row }) => (
      <div className="min-w-0">
        <p className="truncate font-medium">{row.original.fullName}</p>
        <p className="truncate text-xs text-muted-foreground">{row.original.roleLabel}</p>
      </div>
    ),
  },
  {
    id: "checkIn",
    header: "Check-in",
    cell: ({ row }) => <span className="tabular">{formatClock(row.original.checkInAt)}</span>,
  },
  {
    id: "checkOut",
    header: "Check-out",
    cell: ({ row }) => <span className="tabular">{formatClock(row.original.checkOutAt)}</span>,
  },
  {
    accessorKey: "workedMinutes",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Worked" />,
    cell: ({ row }) => <span className="tabular">{formatWorked(row.original.workedMinutes)}</span>,
  },
  {
    id: "otp",
    accessorFn: (row) => (row.shiftCloseOtpUsed ? "yes" : "no"),
    header: "Shift close OTP",
    filterFn: (row, id, value: string[]) => value.includes(row.getValue(id)),
    cell: ({ row }) =>
      row.original.shiftCloseOtpUsed ? (
        <StatusBadge status="active" label="Yes" />
      ) : (
        <StatusBadge status="inactive" label="No" />
      ),
  },
];
