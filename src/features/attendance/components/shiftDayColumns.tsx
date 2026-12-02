import type { ColumnDef } from "@tanstack/react-table";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { Badge } from "@/shared/components/ui/badge";
import type { ShiftWorkRow } from "@/features/shifts/schemas/shiftSchema";
import { formatClock, formatWorked } from "../lib/time";
import type { ShiftDay } from "../lib/shiftDays";
import { AdminShiftActions } from "./AdminShiftActions";

function ShiftLine({ shift, isAdmin }: { shift: ShiftWorkRow; isAdmin: boolean }) {
  const running = shift.status === "open" || shift.status === "paused";
  return (
    <div className="flex flex-wrap items-center gap-2">
      <span className="tabular whitespace-nowrap">
        {formatClock(shift.openedAt)}–{shift.closedAt ? formatClock(shift.closedAt) : "now"}
      </span>
      <span className="text-muted-foreground capitalize">{shift.shiftType}</span>
      {shift.status !== "closed" && (
        <Badge variant={shift.status === "open" ? "default" : "outline"} className="capitalize">
          {shift.status === "abandoned" ? "auto-closed" : shift.status}
        </Badge>
      )}
      {shift.closeReason === "forced" && <Badge variant="outline">closed by admin</Badge>}
      {isAdmin && running && <AdminShiftActions shift={shift} />}
    </div>
  );
}

export function shiftDayColumns(isAdmin: boolean): ColumnDef<ShiftDay>[] {
  return [
    {
      accessorKey: "businessDate",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Date" />,
      cell: ({ row }) => (
        <span className="tabular whitespace-nowrap">{formatDisplayDate(row.original.businessDate)}</span>
      ),
    },
    {
      accessorKey: "fullName",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Staff" />,
      cell: ({ row }) => <span className="font-medium">{row.original.fullName}</span>,
    },
    {
      id: "shifts",
      header: "Shifts",
      cell: ({ row }) => (
        <div className="space-y-1">
          {row.original.shifts.map((shift) => (
            <ShiftLine key={shift.shiftId} shift={shift} isAdmin={isAdmin} />
          ))}
        </div>
      ),
    },
    {
      accessorKey: "workedMinutes",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Worked" />,
      cell: ({ row }) => <span className="tabular">{formatWorked(row.original.workedMinutes)}</span>,
    },
    {
      accessorKey: "pauseCount",
      header: "Sessions",
      cell: ({ row }) => (
        <span className="tabular" title={`${row.original.sessionCount} sessions`}>
          {row.original.pauseCount} {row.original.pauseCount === 1 ? "pause" : "pauses"}
        </span>
      ),
    },
    {
      accessorKey: "lateMinutes",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Late" />,
      cell: ({ row }) => (
        <span className="tabular">{row.original.lateMinutes > 0 ? `${row.original.lateMinutes} min` : "—"}</span>
      ),
    },
  ];
}
