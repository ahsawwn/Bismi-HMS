import type { ColumnDef } from "@tanstack/react-table";

import { formatClock, formatWorked } from "@/features/attendance/lib/time";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Badge } from "@/shared/components/ui/badge";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { formatMoney } from "@/shared/lib/utils";
import type { ShiftHistoryRow } from "../../schemas/oversightSchema";
import { personName, roleName } from "./ActiveShiftsSection";

const inList = (row: { getValue: (id: string) => unknown }, id: string, value: string[]) =>
  value.includes(String(row.getValue(id)));

export const recentShiftColumns: ColumnDef<ShiftHistoryRow>[] = [
  {
    id: "name",
    accessorFn: personName,
    header: ({ column }) => <DataTableColumnHeader column={column} title="User" />,
    filterFn: inList,
  },
  { id: "role", accessorFn: (row) => roleName(row.role), header: "Role", filterFn: inList },
  {
    accessorKey: "businessDate",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Date" />,
    cell: ({ row }) => formatDisplayDate(row.original.businessDate),
  },
  { id: "opened", header: "Opened", cell: ({ row }) => <span className="tabular">{formatClock(row.original.openedAt)}</span> },
  {
    id: "closed",
    header: "Closed",
    cell: ({ row }) => (
      <div className="flex items-center gap-2">
        <span className="tabular">{row.original.closedAt ? formatClock(row.original.closedAt) : "—"}</span>
        {row.original.closeReason === "forced" && <Badge variant="outline">by admin</Badge>}
        {row.original.status === "abandoned" && <Badge variant="outline">auto</Badge>}
        {(row.original.status === "open" || row.original.status === "paused") && (
          <Badge variant={row.original.status === "open" ? "default" : "outline"} className="capitalize">
            {row.original.status}
          </Badge>
        )}
      </div>
    ),
  },
  {
    accessorKey: "workedMinutes",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Worked" />,
    cell: ({ row }) => <span className="tabular">{formatWorked(row.original.workedMinutes)}</span>,
  },
  {
    accessorKey: "lateMinutes",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Late" />,
    cell: ({ row }) => <span className="tabular">{row.original.lateMinutes > 0 ? `${row.original.lateMinutes} min` : "—"}</span>,
  },
  { accessorKey: "sessionCount", header: "Sessions", cell: ({ row }) => <span className="tabular">{row.original.sessionCount}</span> },
  {
    accessorKey: "variancePaise",
    header: "Variance",
    cell: ({ row }) => {
      const variance = row.original.variancePaise;
      if (variance === null) return <span className="text-muted-foreground">—</span>;
      return <span className={variance === 0 ? "tabular" : "tabular text-destructive"}>{formatMoney(variance)}</span>;
    },
  },
];

export const recentShiftsCsv = {
  header: ["User", "Role", "Date", "Opened", "Closed", "Worked minutes", "Late minutes", "Sessions", "Variance (PKR)"],
  row: (row: ShiftHistoryRow) => [
    personName(row),
    roleName(row.role),
    row.businessDate,
    formatClock(row.openedAt),
    row.closedAt ? formatClock(row.closedAt) : "",
    String(row.workedMinutes),
    String(row.lateMinutes),
    String(row.sessionCount),
    row.variancePaise === null ? "" : (row.variancePaise / 100).toFixed(2),
  ],
};
