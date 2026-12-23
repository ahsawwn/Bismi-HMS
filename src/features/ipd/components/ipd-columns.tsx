import type { ColumnDef } from "@tanstack/react-table";
import { format } from "date-fns";
import { Activity, ArrowLeftRight, LogOut, Pencil } from "lucide-react";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Button } from "@/shared/components/ui/button";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { formatMoney } from "@/shared/lib/utils";
import type { Admission, Bed, Ward } from "../schemas/ipdSchema";

export function wardColumns(onEdit: (ward: Ward) => void, canManage: boolean): ColumnDef<Ward>[] {
  return [
    { accessorKey: "name", header: "Ward" },
    {
      accessorKey: "wardType",
      header: "Type",
      cell: ({ row }) => <span className="capitalize">{row.getValue<string>("wardType").replace("_", " ")}</span>,
    },
    { accessorKey: "floor", header: "Floor", cell: ({ row }) => row.getValue<string | null>("floor") ?? "—" },
    {
      accessorKey: "active",
      header: "Status",
      cell: ({ row }) => (
        <StatusBadge status={row.getValue<boolean>("active") ? "active" : "inactive"} />
      ),
    },
    ...(canManage
      ? [{
          id: "actions",
          header: "Actions",
          cell: ({ row }: { row: { original: Ward } }) => (
            <Button variant="ghost" size="icon-sm" aria-label={`Edit ${row.original.name}`} onClick={() => onEdit(row.original)}>
              <Pencil />
            </Button>
          ),
        } satisfies ColumnDef<Ward>]
      : []),
  ];
}

const bedVariant = {
  available: "active",
  occupied: "pending",
  maintenance: "inactive",
} as const;

export function bedColumns(
  onEdit: (bed: Bed) => void,
  canManage: boolean,
  canViewBilling: boolean,
): ColumnDef<Bed>[] {
  return [
    { accessorKey: "bedNumber", header: "Bed" },
    { accessorKey: "wardName", header: "Ward" },
    {
      accessorKey: "status",
      header: "Status",
      cell: ({ row }) => <StatusBadge status={bedVariant[row.getValue<keyof typeof bedVariant>("status")]} />,
    },
    ...(canViewBilling
      ? [{
          accessorKey: "dailyRatePaise",
          header: () => <div className="text-right">Daily rate</div>,
          cell: ({ row }) => {
            const rate = row.getValue<number | undefined>("dailyRatePaise");
            return rate === undefined ? null : <div className="text-right tabular-nums">{formatMoney(rate)}</div>;
          },
        } satisfies ColumnDef<Bed>]
      : []),
    ...(canManage
      ? [{
          id: "actions",
          header: "Actions",
          cell: ({ row }: { row: { original: Bed } }) => (
            <Button variant="ghost" size="icon-sm" aria-label={`Edit bed ${row.original.bedNumber}`} onClick={() => onEdit(row.original)}>
              <Pencil />
            </Button>
          ),
        } satisfies ColumnDef<Bed>]
      : []),
  ];
}

const admissionVariant = {
  admitted: "active",
  discharged: "inactive",
  transferred: "inactive",
} as const;

export function admissionColumns(
  canManage: boolean,
  onDischarge: (admission: Admission) => void,
  onTransfer: (admission: Admission) => void,
  canViewBilling: boolean,
  onOpenRecord: (admission: Admission) => void,
): ColumnDef<Admission>[] {
  return [
    {
      accessorKey: "patientName",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Patient" />,
    },
    {
      id: "bed",
      header: "Location",
      accessorFn: (row) => `${row.wardName} ${row.bedNumber}`,
      cell: ({ row }) => (
        <span className="text-sm">
          {row.original.wardName} · <span className="font-medium">{row.original.bedNumber}</span>
        </span>
      ),
    },
    {
      accessorKey: "doctorName",
      header: "Doctor",
      cell: ({ row }) => row.getValue<string | null>("doctorName") ?? "—",
    },
    {
      accessorKey: "admittedOn",
      header: "Admitted",
      cell: ({ row }) => format(new Date(row.getValue<string>("admittedOn")), "dd MMM yyyy"),
    },
    {
      accessorKey: "status",
      header: "Status",
      cell: ({ row }) => (
        <StatusBadge status={admissionVariant[row.getValue<keyof typeof admissionVariant>("status")]} />
      ),
    },
    ...(canViewBilling
      ? [{
          accessorKey: "dailyRatePaise",
          header: () => <div className="text-right">Daily rate</div>,
          cell: ({ row }) => {
            const rate = row.getValue<number | undefined>("dailyRatePaise");
            return rate === undefined ? null : <div className="text-right tabular-nums">{formatMoney(rate)}</div>;
          },
        } satisfies ColumnDef<Admission>]
      : []),
    ...(canManage
      ? [{
          id: "actions",
          header: "Actions",
          cell: ({ row }: { row: { original: Admission } }) => (
            <div className="flex justify-end gap-1">
              <RecordButton admission={row.original} onOpen={onOpenRecord} />
              {row.original.status === "admitted" && (
                <>
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    aria-label={`Transfer ${row.original.patientName}`}
                    title="Transfer bed"
                    onClick={() => onTransfer(row.original)}
                  >
                    <ArrowLeftRight />
                  </Button>
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    aria-label={`Discharge ${row.original.patientName}`}
                    title="Discharge"
                    onClick={() => onDischarge(row.original)}
                  >
                    <LogOut />
                  </Button>
                </>
              )}
            </div>
          ),
        } satisfies ColumnDef<Admission>]
      : [{
          id: "record",
          header: "",
          cell: ({ row }: { row: { original: Admission } }) => (
            <div className="flex justify-end"><RecordButton admission={row.original} onOpen={onOpenRecord} /></div>
          ),
        } satisfies ColumnDef<Admission>]),
  ];
}

/** Opens the read-only nursing record (vitals, nursing notes) for the stay. */
function RecordButton({ admission, onOpen }: { admission: Admission; onOpen: (admission: Admission) => void }) {
  return (
    <Button
      variant="ghost"
      size="icon-sm"
      aria-label={`Nursing record for ${admission.patientName}`}
      title="Vitals and nursing notes"
      onClick={() => onOpen(admission)}
    >
      <Activity />
    </Button>
  );
}
