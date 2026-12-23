import type { ColumnDef } from "@tanstack/react-table";
import { format, parseISO } from "date-fns";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { PatientCnic } from "@/shared/components/ui/copy-text";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { formatMoney } from "@/shared/lib/utils";
import type { Invoice } from "../schemas/invoiceSchema";

export function invoiceColumns(onOpen: (invoice: Invoice) => void): ColumnDef<Invoice>[] {
  return [
    {
      accessorKey: "invoiceNumber",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Invoice" />,
      cell: ({ row }) => (
        <Button
          size="sm"
          variant="link"
          className="h-auto p-0 font-medium"
          onClick={() => onOpen(row.original)}
        >
          {row.getValue("invoiceNumber")}
        </Button>
      ),
    },
    {
      accessorKey: "patientName",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Patient" />,
      cell: ({ row }) => (
        <div>
          <p>{row.original.patientName}</p>
          <PatientCnic cnic={row.original.patientCnic} />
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
      cell: ({ row }) => (
        <Badge variant={row.getValue<string>("status") === "completed" ? "default" : "outline"}>
          {row.getValue<string>("status")}
        </Badge>
      ),
    },
    {
      accessorKey: "totalPaise",
      header: () => <div className="text-right">Total</div>,
      cell: ({ row }) => (
        <div className="text-right font-medium tabular-nums">{formatMoney(row.getValue<number>("totalPaise"))}</div>
      ),
    },
    {
      accessorKey: "invoiceGeneratedAt",
      header: "Issued",
      cell: ({ row }) => format(parseISO(row.getValue<string>("invoiceGeneratedAt")), "dd MMM yyyy"),
    },
  ];
}
