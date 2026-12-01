import type { ColumnDef } from "@tanstack/react-table";

import { LabOrderCard } from "@/features/labs/components/LabOrderCard";
import { usePatientLabOrders } from "@/features/labs/hooks/useLabs";
import type { LabOrder } from "@/features/labs/schemas/labSchema";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { Badge } from "@/shared/components/ui/badge";
import { dateColumn, isoDay, optionsOf, textColumn } from "./columns";

const status: ColumnDef<LabOrder> = {
  ...textColumn<LabOrder>("status", "Status", (order) => order.status.replace("_", " ")),
  cell: ({ row }) => (
    <Badge variant="outline" className="capitalize">{row.original.status.replace("_", " ")}</Badge>
  ),
};

const columns: ColumnDef<LabOrder>[] = [
  textColumn("visit", "Visit", (order) => [`#${order.visitId}`, order.tokenLabel].filter(Boolean).join(" · "), "font-medium"),
  dateColumn("orderedAt", "Ordered", (order) => isoDay(order.orderedAt)),
  textColumn("tests", "Tests", (order) => order.items.map((item) => item.testName), "line-clamp-2"),
  textColumn("doctorName", "Doctor", (order) => order.doctorName),
  status,
];

/** Orders of one visit stay together, the newest visit first. */
export function LabsTab({ patientId, fileName }: { patientId: number; fileName: string }) {
  const orders = usePatientLabOrders(patientId);
  if (orders.isError) return <p className="text-sm text-destructive">{orders.error.message}</p>;
  const rows = [...(orders.data ?? [])].sort((a, b) => b.visitId - a.visitId || b.id - a.id);
  const tests = rows.flatMap((order) => order.items.map((item) => item.testName));
  return (
    <DataTable
      columns={columns}
      data={rows}
      isLoading={orders.isPending}
      searchPlaceholder="Search lab orders…"
      facetedFilters={[{ columnId: "tests", title: "Test", options: optionsOf(tests) }]}
      renderExpanded={(order) => <LabOrderCard order={order} />}
      csv={{
        filename: `${fileName}-labs.csv`,
        header: ["Ordered", "Visit", "Status", "Tests and results"],
        row: (order) => [
          isoDay(order.orderedAt),
          String(order.visitId),
          order.status,
          order.items.map((item) => `${item.testName}: ${item.resultValue ?? "-"}`).join("; "),
        ],
      }}
    />
  );
}
