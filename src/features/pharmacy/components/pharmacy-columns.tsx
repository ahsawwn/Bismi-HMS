import type { ColumnDef } from "@tanstack/react-table";
import { format, parseISO } from "date-fns";
import { MoreHorizontal } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { formatMoney } from "@/shared/lib/utils";
import type { PharmacyItem, PharmacyMovement } from "../schemas/pharmacySchema";

export function pharmacyItemColumns(
  canManage: boolean,
  onEdit: (item: PharmacyItem) => void
): ColumnDef<PharmacyItem>[] {
  return [
    {
      accessorKey: "name",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Item" />,
      cell: ({ row }) => (
        <div>
          <p className="font-medium">{row.getValue("name")}</p>
          {row.original.strength && (
            <p className="text-xs text-muted-foreground">
              {[row.original.form, row.original.strength].filter(Boolean).join(" · ")}
            </p>
          )}
        </div>
      ),
    },
    {
      accessorKey: "stockQty",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Stock" />,
      cell: ({ row }) => {
        const item = row.original;
        const low = item.stockQty <= item.reorderLevel;
        return (
          <div className="flex items-center gap-2">
            <span className={low ? "font-medium tabular-nums text-destructive" : "tabular-nums"}>
              {item.stockQty} {item.unit}
            </span>
            {low && <Badge variant="destructive">Low</Badge>}
          </div>
        );
      },
    },
    {
      accessorKey: "salePricePaise",
      header: () => <div className="text-right">Sale price</div>,
      cell: ({ row }) => <div className="text-right tabular-nums">{formatMoney(row.getValue<number>("salePricePaise"))}</div>,
    },
    {
      accessorKey: "active",
      header: "Status",
      cell: ({ row }) => (
        <Badge variant={row.getValue<boolean>("active") ? "default" : "outline"}>
          {row.getValue<boolean>("active") ? "Active" : "Inactive"}
        </Badge>
      ),
    },
    ...(canManage
      ? [
          {
            id: "actions",
            header: "",
            cell: ({ row }: { row: { original: PharmacyItem } }) => (
              <DropdownMenu>
                <DropdownMenuTrigger asChild>
                  <Button size="icon-sm" variant="ghost" aria-label="Item actions">
                    <MoreHorizontal />
                  </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end">
                  <DropdownMenuItem onClick={() => onEdit(row.original)}>Edit item</DropdownMenuItem>
                </DropdownMenuContent>
              </DropdownMenu>
            ),
          } as ColumnDef<PharmacyItem>,
        ]
      : []),
  ];
}

export const pharmacyMovementColumns: ColumnDef<PharmacyMovement>[] = [
  {
    accessorKey: "createdAt",
    header: "When",
    cell: ({ row }) => format(parseISO(row.getValue<string>("createdAt")), "dd MMM, h:mm a"),
  },
  {
    accessorKey: "itemName",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Item" />,
    cell: ({ row }) => <span className="font-medium">{row.getValue("itemName")}</span>,
  },
  {
    accessorKey: "kind",
    header: "Type",
    cell: ({ row }) => (
      <Badge variant="outline" className="capitalize">
        {row.getValue<string>("kind")}
      </Badge>
    ),
  },
  {
    accessorKey: "qtyChange",
    header: "Qty",
    cell: ({ row }) => (
      <span className={row.getValue<number>("qtyChange") > 0 ? "text-emerald-600" : "text-destructive"}>
        {row.getValue<number>("qtyChange") > 0 ? "+" : ""}
        {row.getValue<number>("qtyChange")}
      </span>
    ),
  },
  {
    accessorKey: "totalPaise",
    header: () => <div className="text-right">Amount</div>,
    cell: ({ row }) => <div className="text-right tabular-nums">{formatMoney(row.getValue<number>("totalPaise"))}</div>,
  },
  {
    accessorKey: "reason",
    header: "Note",
    cell: ({ row }) => row.getValue<string | null>("reason") ?? "—",
  },
];
