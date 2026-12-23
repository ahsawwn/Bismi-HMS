import { useState } from "react";
import type { ColumnDef } from "@tanstack/react-table";
import { Copy, Plus } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { formatMoney } from "@/shared/lib/utils";
import { useNightItems } from "../hooks/useNight";
import type { NightItem } from "../schemas/nightSchema";
import { ImportFromMainDialog } from "./ImportFromMainDialog";
import { NightItemDialog } from "./NightItemDialog";

const columns: ColumnDef<NightItem>[] = [
  {
    accessorKey: "name",
    header: "Item",
    cell: ({ row }) => (
      <div>
        <p className="font-medium">{row.original.name}</p>
        <p className="text-xs text-muted-foreground">
          {[row.original.genericName, row.original.form, row.original.strength].filter(Boolean).join(" · ")}
        </p>
      </div>
    ),
  },
  {
    id: "main",
    header: "From main item",
    cell: ({ row }) => (
      <span className="text-sm">
        {row.original.pharmacyItemName}
        <span className="tabular block text-xs text-muted-foreground">
          {row.original.mainStockQty} in stock · batch {row.original.mainBatchNo ?? "—"} · exp {row.original.mainExpiryOn ?? "—"}
        </span>
      </span>
    ),
  },
  {
    id: "par",
    header: "Par / max",
    cell: ({ row }) => <span className="tabular">{row.original.reorderPar} / {row.original.maxPar}</span>,
  },
  {
    accessorKey: "salePricePaise",
    header: () => <div className="text-right">Sale price</div>,
    cell: ({ row }) => <div className="text-right tabular">{formatMoney(row.original.salePricePaise)}</div>,
  },
  {
    accessorKey: "active",
    header: "Status",
    cell: ({ row }) => <StatusBadge status={row.original.active ? "active" : "inactive"} />,
  },
];

/** CRUD of the night list (pharmacy and admin). Items are deactivated, never deleted. */
export function NightItemsCard() {
  const items = useNightItems();
  const [editing, setEditing] = useState<NightItem | null | undefined>(undefined);
  const [importing, setImporting] = useState(false);

  return (
    <Card>
      <CardHeader className="flex flex-row flex-wrap items-start justify-between gap-4">
        <div className="space-y-1.5">
          <CardTitle>Night items</CardTitle>
          <CardDescription>
            Each item restocks from one main-pharmacy item up to its par every night. The main item needs a batch
            number and expiry, or it is skipped.
          </CardDescription>
        </div>
        <div className="flex gap-2">
          <Button type="button" size="sm" variant="outline" onClick={() => setImporting(true)}>
            <Copy /> Copy from main pharmacy
          </Button>
          <Button type="button" size="sm" onClick={() => setEditing(null)}><Plus /> Add item</Button>
        </div>
      </CardHeader>
      <CardContent>
        <DataTable
          columns={columns}
          data={items.data ?? []}
          isLoading={items.isPending}
          searchKey="name"
          searchPlaceholder="Search night items…"
          onRowClick={setEditing}
        />
        {items.isError && <p className="text-sm text-destructive">{items.error.message}</p>}
      </CardContent>
      {editing !== undefined && <NightItemDialog item={editing} onClose={() => setEditing(undefined)} />}
      {importing && <ImportFromMainDialog onClose={() => setImporting(false)} />}
    </Card>
  );
}
