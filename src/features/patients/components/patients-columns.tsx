import type { ColumnDef } from "@tanstack/react-table";
import { format, parseISO } from "date-fns";
import { Pencil } from "lucide-react";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Button } from "@/shared/components/ui/button";
import { formatMoney } from "@/shared/lib/utils";
import type { PatientSummary } from "../schemas/patientSchema";

const billingColumns: ColumnDef<PatientSummary>[] = [
  {
    accessorKey: "totalBilledPaise",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Total billed" />,
    cell: ({ row }) => (
      <div className="text-right tabular-nums">
        {formatMoney(row.original.totalBilledPaise)}
      </div>
    ),
  },
];

export function createPatientColumns(
  onEdit: (patient: PatientSummary["patient"]) => void,
  canViewBilling: boolean
): ColumnDef<PatientSummary>[] {
  return [
    {
      accessorKey: "patient.name",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Name" />,
      cell: ({ row }) => (
        <div className="font-medium">{row.original.patient.name}</div>
      ),
    },
    {
      accessorKey: "patient.phone",
      header: "Phone",
      cell: ({ row }) => row.original.patient.phone ?? "—",
    },
    {
      accessorKey: "patient.gender",
      header: "Gender",
      cell: ({ row }) => row.original.patient.gender ?? "—",
    },
    {
      accessorKey: "patient.ageYears",
      header: "Age",
      cell: ({ row }) => row.original.patient.ageYears ?? "—",
    },
    {
      accessorKey: "lastVisitAt",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Last visit" />,
      cell: ({ row }) =>
        row.original.lastVisitAt
          ? format(parseISO(row.original.lastVisitAt), "dd MMM yyyy")
          : "—",
    },
    ...(canViewBilling ? billingColumns : []),
    {
      id: "actions",
      header: () => <span className="sr-only">Actions</span>,
      cell: ({ row }) => (
        <div className="text-right">
          <Button
            type="button"
            variant="ghost"
            size="icon-sm"
            aria-label={`Edit ${row.original.patient.name}`}
            onClick={(event) => {
              event.stopPropagation();
              onEdit(row.original.patient);
            }}
          >
            <Pencil />
          </Button>
        </div>
      ),
    },
  ];
}
