import type { ColumnDef } from "@tanstack/react-table";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Badge } from "@/shared/components/ui/badge";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { formatMoney } from "@/shared/lib/utils";
import { timeOf } from "../lib/night-format";
import type { NightCycle } from "../schemas/nightSchema";

const money = (key: keyof NightCycle, title: string): ColumnDef<NightCycle> => ({
  accessorKey: key,
  header: title,
  cell: ({ row }) => <span className="tabular">{formatMoney(row.original[key] as number)}</span>,
});

export const cycleColumns: ColumnDef<NightCycle>[] = [
  {
    accessorKey: "businessDate",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Night of" />,
    cell: ({ row }) => <span className="tabular">{formatDisplayDate(row.original.businessDate)}</span>,
  },
  {
    id: "opened",
    header: "Opened",
    cell: ({ row }) => (
      <span className="tabular">
        {timeOf(row.original.openedAt)} {row.original.openedForced && <Badge variant="outline">forced</Badge>}
      </span>
    ),
  },
  {
    id: "closed",
    header: "Closed",
    cell: ({ row }) => (
      <span className="tabular">
        {timeOf(row.original.closedAt)} {row.original.closedForced && <Badge variant="outline">forced</Badge>}
      </span>
    ),
  },
  {
    accessorKey: "restockedItems",
    header: "Items",
    cell: ({ row }) => <span className="tabular">{row.original.restockedItems}</span>,
  },
  money("totalDispensedPaise", "Dispensed"),
  money("totalReturnedPaise", "Returned"),
  money("totalDiscardedPaise", "Discarded"),
  {
    accessorKey: "gapQty",
    header: "Gap",
    cell: ({ row }) =>
      row.original.gapQty === 0
        ? <span className="tabular text-muted-foreground">0</span>
        : <Badge variant="destructive" className="tabular">{row.original.gapQty} missing</Badge>,
  },
  {
    accessorKey: "status",
    header: "Status",
    cell: ({ row }) => (
      <StatusBadge status={row.original.status === "open" ? "active" : "inactive"} label={row.original.status} />
    ),
  },
];
