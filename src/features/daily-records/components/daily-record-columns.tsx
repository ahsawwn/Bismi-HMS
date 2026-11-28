import type { ColumnDef } from "@tanstack/react-table";
import { format, parseISO } from "date-fns";
import { ArrowUpRight } from "lucide-react";
import { Link } from "react-router-dom";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Button } from "@/shared/components/ui/button";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { formatMoney } from "@/shared/lib/utils";
import type { DailyRecord } from "../schemas/dailyRecordSchema";

export const dailyRecordColumns: ColumnDef<DailyRecord>[] = [
  {
    accessorKey: "businessDate",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Date" />,
    cell: ({ row }) => (
      <span className="font-medium">
        {format(parseISO(row.getValue("businessDate")), "dd MMM yyyy")}
      </span>
    ),
  },
  {
    accessorKey: "openingBalancePaise",
    header: "Opening",
    cell: ({ row }) => <span className="tabular-nums">{formatMoney(row.getValue("openingBalancePaise"))}</span>,
  },
  {
    accessorKey: "totalIncomePaise",
    header: "Income",
    cell: ({ row }) => <span className="tabular-nums">{formatMoney(row.getValue("totalIncomePaise"))}</span>,
  },
  {
    accessorKey: "totalExpensePaise",
    header: "Expenses",
    cell: ({ row }) => <span className="tabular-nums">{formatMoney(row.getValue("totalExpensePaise"))}</span>,
  },
  {
    accessorKey: "totalPayrollPaise",
    header: "Payroll",
    cell: ({ row }) => <span className="tabular-nums">{formatMoney(row.getValue("totalPayrollPaise"))}</span>,
  },
  {
    accessorKey: "closingBalancePaise",
    header: ({ column }) => (
      <div className="text-right">
        <DataTableColumnHeader column={column} title="Closing" />
      </div>
    ),
    cell: ({ row }) => (
      <div className="text-right font-medium tabular-nums">
        {formatMoney(row.getValue("closingBalancePaise"))}
      </div>
    ),
  },
  {
    accessorKey: "status",
    header: "Status",
    filterFn: "arrIncludesSome",
    cell: ({ row }) => (
      <StatusBadge status={row.getValue<"draft" | "finalized">("status")} />
    ),
  },
  {
    id: "actions",
    header: () => <span className="sr-only">Actions</span>,
    cell: ({ row }) => (
      <Button asChild variant="ghost" size="icon-sm" aria-label={`Open ${row.original.businessDate}`}>
        <Link
          to={`/daily-records/${row.original.businessDate}`}
          aria-label={`Open ${row.original.businessDate}`}
        >
          <ArrowUpRight />
        </Link>
      </Button>
    ),
  },
];
