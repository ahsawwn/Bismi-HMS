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
    header: () => <div className="text-right">Opening</div>,
    cell: ({ row }) => <div className="text-right tabular-nums">{formatMoney(row.getValue("openingBalancePaise"))}</div>,
  },
  {
    accessorKey: "totalIncomePaise",
    header: () => <div className="text-right">Income</div>,
    cell: ({ row }) => <div className="text-right tabular-nums">{formatMoney(row.getValue("totalIncomePaise"))}</div>,
  },
  {
    accessorKey: "totalExpensePaise",
    header: () => <div className="text-right">Expenses</div>,
    cell: ({ row }) => <div className="text-right tabular-nums">{formatMoney(row.getValue("totalExpensePaise"))}</div>,
  },
  {
    accessorKey: "totalPayrollPaise",
    header: () => <div className="text-right">Payroll</div>,
    cell: ({ row }) => <div className="text-right tabular-nums">{formatMoney(row.getValue("totalPayrollPaise"))}</div>,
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
