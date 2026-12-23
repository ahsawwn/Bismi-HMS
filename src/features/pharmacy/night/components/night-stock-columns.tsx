import type { ColumnDef } from "@tanstack/react-table";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { formatMoney } from "@/shared/lib/utils";
import type { NightBatch, NightItem } from "../schemas/nightSchema";

export function nightStockColumns(onDispense: (item: NightItem) => void, cycleOpen: boolean): ColumnDef<NightItem>[] {
  return [
    {
      accessorKey: "name",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Item" />,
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
      cell: ({ row }) => [row.original.form, row.original.strength].filter(Boolean).join(" · ") || "—",
    },
    {
      accessorKey: "reorderPar",
      header: "Par",
      cell: ({ row }) => <span className="tabular">{row.original.reorderPar}</span>,
    },
    {
      accessorKey: "receivedQty",
      header: "Received",
      cell: ({ row }) => <span className="tabular">{row.original.receivedQty}</span>,
    },
    {
      accessorKey: "onHand",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Remaining" />,
      cell: ({ row }) => (
        <span className="tabular flex items-center gap-2">
          {row.original.onHand} {row.original.unit}
          {row.original.expiredQty > 0 && <Badge variant="destructive">{row.original.expiredQty} expired</Badge>}
        </span>
      ),
    },
    {
      accessorKey: "salePricePaise",
      header: () => <div className="text-right">Sale price</div>,
      cell: ({ row }) => <div className="text-right tabular">{formatMoney(row.original.salePricePaise)}</div>,
    },
    {
      id: "actions",
      header: () => <span className="sr-only">Actions</span>,
      cell: ({ row }) => (
        <Button
          size="sm"
          variant="outline"
          disabled={!cycleOpen || row.original.onHand <= 0}
          onClick={(event) => {
            event.stopPropagation();
            onDispense(row.original);
          }}
        >
          Dispense
        </Button>
      ),
    },
  ];
}

/** The expanded row: each batch of the item, oldest expiry first. */
export function NightBatchList({
  batches,
  onDispose,
}: {
  batches: NightBatch[];
  onDispose: (batch: NightBatch) => void;
}) {
  if (batches.length === 0) return <p className="px-2 py-3 text-sm text-muted-foreground">No batches tonight.</p>;
  return (
    <table className="w-full text-sm">
      <thead className="text-left text-xs text-muted-foreground">
        <tr>
          <th className="px-2 py-1 font-medium">Batch</th>
          <th className="px-2 py-1 font-medium">Expiry</th>
          <th className="px-2 py-1 font-medium">Received</th>
          <th className="px-2 py-1 font-medium">Remaining</th>
          <th className="px-2 py-1"><span className="sr-only">Actions</span></th>
        </tr>
      </thead>
      <tbody>
        {batches.map((batch, index) => (
          <tr key={batch.id} className="border-t">
            <td className="px-2 py-1.5 font-mono">
              {batch.batchNo}
              {index === batches.findIndex((b) => !b.expired && b.qtyRemaining > 0) && (
                <Badge variant="secondary" className="ml-2">next (FEFO)</Badge>
              )}
            </td>
            <td className="tabular px-2 py-1.5">
              {formatDisplayDate(batch.expiryOn)}
              {batch.expired && <Badge variant="destructive" className="ml-2">expired</Badge>}
            </td>
            <td className="tabular px-2 py-1.5">{batch.qtyReceived}</td>
            <td className="tabular px-2 py-1.5">{batch.qtyRemaining}</td>
            <td className="px-2 py-1.5 text-right">
              {batch.expired && batch.qtyRemaining > 0 && (
                <Button size="sm" variant="destructive" onClick={() => onDispose(batch)}>Dispose</Button>
              )}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
