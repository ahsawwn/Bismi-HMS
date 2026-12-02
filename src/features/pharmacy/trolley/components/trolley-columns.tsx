import type { ColumnDef } from "@tanstack/react-table";
import { MoreHorizontal } from "lucide-react";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Button } from "@/shared/components/ui/button";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import {
  DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { STOCK_BADGE, stockLevel } from "../lib/trolley-status";
import type { TrolleyItem } from "../schemas/trolleySchema";

export interface TrolleyRowActions {
  onBatches: (item: TrolleyItem) => void;
  onRestock: (item: TrolleyItem) => void;
  onEdit: (item: TrolleyItem) => void;
}

export function trolleyColumns(actions: TrolleyRowActions): ColumnDef<TrolleyItem>[] {
  return [
    {
      accessorKey: "name",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Name" />,
      cell: ({ row }) => (
        <div>
          <p className="font-medium">{row.original.name}</p>
          {row.original.genericName && <p className="text-xs text-muted-foreground">{row.original.genericName}</p>}
        </div>
      ),
    },
    {
      id: "formStrength",
      header: "Form / strength",
      cell: ({ row }) => {
        const { form, strength } = row.original;
        if (!form && !strength) return "—";
        return (
          <span>
            {form && <span className="capitalize">{form}</span>}
            {form && strength && " · "}
            {strength}
          </span>
        );
      },
    },
    {
      accessorKey: "usableQty",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Current stock" />,
      cell: ({ row }) => (
        <div className="tabular">
          <span className="font-medium">{row.original.usableQty}</span> {row.original.unit}
          {row.original.expiredQty > 0 && (
            <p className="text-xs text-destructive">+{row.original.expiredQty} expired</p>
          )}
          {row.original.lowestExpiry && (
            <p className="text-xs text-muted-foreground">Next expiry {formatDisplayDate(row.original.lowestExpiry)}</p>
          )}
        </div>
      ),
    },
    {
      id: "par",
      header: "Min / par",
      cell: ({ row }) => <span className="tabular">{row.original.minQty} / {row.original.maxQty}</span>,
    },
    {
      id: "status",
      accessorFn: (item) => (item.active ? stockLevel(item) : "inactive"),
      header: "Status",
      cell: ({ row }) => {
        if (!row.original.active) return <StatusBadge status="inactive" label="Off list" />;
        const badge = STOCK_BADGE[stockLevel(row.original)];
        return <StatusBadge status={badge.status} label={badge.label} />;
      },
      filterFn: (row, id, value: string[]) => value.includes(row.getValue(id)),
    },
    {
      id: "actions",
      cell: ({ row }) => (
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button variant="ghost" size="icon" aria-label={`Actions for ${row.original.name}`}>
              <MoreHorizontal />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem onSelect={() => actions.onBatches(row.original)}>View batches</DropdownMenuItem>
            <DropdownMenuItem disabled={!row.original.active} onSelect={() => actions.onRestock(row.original)}>
              Restock
            </DropdownMenuItem>
            <DropdownMenuItem onSelect={() => actions.onEdit(row.original)}>Edit item</DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      ),
    },
  ];
}
