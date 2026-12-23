import type { ColumnDef } from "@tanstack/react-table";
import { format } from "date-fns";

import { Badge } from "@/shared/components/ui/badge";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { formatMoney } from "@/shared/lib/utils";
import type { Visit, VisitStatus } from "../schemas/visitSchema";

const statusVariant: Record<VisitStatus, "default" | "secondary" | "outline"> = {
  open: "default",
  completed: "secondary",
  cancelled: "outline",
};

const billingColumns: ColumnDef<Visit>[] = [
  {
    accessorKey: "invoiceNumber",
    header: "Invoice",
    cell: ({ row }) => row.getValue<string | null>("invoiceNumber") ?? "—",
  },
  {
    accessorKey: "totalPaise",
    header: () => <div className="text-right">Total</div>,
    cell: ({ row }) => <div className="text-right font-medium tabular-nums">{formatMoney(row.getValue<number | undefined>("totalPaise") ?? 0)}</div>,
  },
];

export function createVisitColumns(canViewBilling: boolean): ColumnDef<Visit>[] {
  return [
    {
      accessorKey: "patientName",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Patient" />,
      cell: ({ row }) => (
        <div>
          <p className="font-medium">{row.getValue("patientName")}</p>
          {row.original.patientPhone && (
            <p className="text-xs text-muted-foreground">{row.original.patientPhone}</p>
          )}
        </div>
      ),
    },
    {
      accessorKey: "doctorName",
      header: "Doctor",
      cell: ({ row }) => row.getValue<string | null>("doctorName") ?? "—",
    },
    {
      accessorKey: "status",
      header: "Status",
      cell: ({ row }) => {
        const status = row.getValue<VisitStatus>("status");
        return <Badge variant={statusVariant[status]} className="capitalize">{status}</Badge>;
      },
    },
    ...(canViewBilling ? billingColumns : []),
    {
      accessorKey: "createdAt",
      header: "Created",
      cell: ({ row }) => format(new Date(row.getValue<string>("createdAt")), "dd MMM, h:mm a"),
    },
  ];
}
