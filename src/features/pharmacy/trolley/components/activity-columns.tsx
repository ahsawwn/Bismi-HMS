import type { ColumnDef } from "@tanstack/react-table";

import type { CsvExport } from "@/shared/components/data-table/DataTableCsvButton";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Badge } from "@/shared/components/ui/badge";
import type { TrolleyActivity } from "../schemas/trolleySchema";

export const ACTION_LABEL: Record<TrolleyActivity["action"], string> = {
  restock: "Restock",
  consume: "Used",
  dispose: "Disposed",
};

export const ACTION_FILTER = {
  columnId: "action",
  title: "Action",
  options: Object.entries(ACTION_LABEL).map(([value, label]) => ({ value, label })),
};

export const activityColumns: ColumnDef<TrolleyActivity>[] = [
  {
    accessorKey: "at",
    header: ({ column }) => <DataTableColumnHeader column={column} title="When" />,
    cell: ({ row }) => <span className="tabular whitespace-nowrap">{row.original.at}</span>,
  },
  {
    accessorKey: "action",
    header: "Action",
    cell: ({ row }) => (
      <Badge variant={row.original.action === "restock" ? "secondary" : "outline"}>
        {ACTION_LABEL[row.original.action]}
      </Badge>
    ),
    filterFn: (row, id, value: string[]) => value.includes(row.getValue(id)),
  },
  {
    accessorKey: "itemName",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Item" />,
    cell: ({ row }) => (
      <div>
        <p className="font-medium">{row.original.itemName}</p>
        <p className="text-xs text-muted-foreground">Batch {row.original.batchNo}</p>
      </div>
    ),
  },
  {
    accessorKey: "qty",
    header: "Qty",
    cell: ({ row }) => (
      <span className="tabular">{row.original.action === "restock" ? "+" : "−"}{row.original.qty}</span>
    ),
  },
  {
    accessorKey: "patientName",
    header: "Patient",
    cell: ({ row }) =>
      row.original.patientName ? (
        <span>
          {row.original.patientName}
          {row.original.visitId && <span className="text-xs text-muted-foreground"> · visit #{row.original.visitId}</span>}
        </span>
      ) : (
        "—"
      ),
  },
  {
    accessorKey: "reason",
    header: "Reason",
    cell: ({ row }) => <span className="capitalize">{row.original.reason?.replace("-", " ") ?? "—"}</span>,
  },
  { accessorKey: "userName", header: "By", cell: ({ row }) => row.original.userName ?? "—" },
];

/** Where the stock came from: the main-pharmacy item and its batch. */
export function ActivitySource({ row }: { row: TrolleyActivity }) {
  return (
    <div className="space-y-1 text-sm">
      <p>
        <span className="text-muted-foreground">From main pharmacy: </span>
        {row.sourcePharmacyItemName ?? "unknown"}
        {row.sourcePharmacyBatchNo ? `, batch ${row.sourcePharmacyBatchNo}` : ", no batch recorded"}
      </p>
      <p className="text-muted-foreground">Trolley batch {row.batchNo}, expires {row.expiryOn}</p>
      {row.notes && <p>Notes: {row.notes}</p>}
    </div>
  );
}

export const activityCsv: CsvExport<TrolleyActivity> = {
  filename: "trolley-activity.csv",
  header: ["When", "Action", "Item", "Batch", "Expiry", "Qty", "Patient", "Visit", "Reason", "By",
    "Pharmacy item", "Pharmacy batch", "Notes"],
  row: (a) => [a.at, ACTION_LABEL[a.action], a.itemName, a.batchNo, a.expiryOn, String(a.qty),
    a.patientName ?? "", a.visitId ? String(a.visitId) : "", a.reason ?? "", a.userName ?? "",
    a.sourcePharmacyItemName ?? "", a.sourcePharmacyBatchNo ?? "", a.notes ?? ""],
};
