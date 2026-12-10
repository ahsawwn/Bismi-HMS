import type { ColumnDef } from "@tanstack/react-table";
import { format, parseISO } from "date-fns";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { PatientCnic } from "@/shared/components/ui/copy-text";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { ShareReferralButton } from "@/features/referrals/components/ShareReferralButton";
import type { LabOrderSummary } from "../schemas/labSchema";

const statusVariant: Record<string, "default" | "secondary" | "outline"> = {
  ordered: "outline",
  in_progress: "secondary",
  completed: "default",
  cancelled: "outline",
};

/** `canShare`: lab and desk roles may open the referral WhatsApp link. */
export function labOrderColumns(
  onOpen: (id: number) => void,
  canShare = false,
): ColumnDef<LabOrderSummary>[] {
  return [
  {
    accessorKey: "id",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Order" />,
    cell: ({ row }) => <span className="font-medium">#{row.getValue("id")}</span>,
  },
  {
    accessorKey: "patientName",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Patient" />,
    cell: ({ row }) => (
      <div className="flex flex-col items-start">
        <Button
          size="sm"
          variant="link"
          className="h-auto p-0"
          onClick={() => onOpen(row.original.id)}
        >
          {row.getValue<string | null>("patientName") ?? "Unknown patient"}
        </Button>
        <PatientCnic cnic={row.original.patientCnic} />
      </div>
    ),
  },
  {
    accessorKey: "status",
    header: "Status",
    cell: ({ row }) => (
      <Badge variant={statusVariant[row.getValue<string>("status")] ?? "outline"} className="capitalize">
        {row.getValue<string>("status").replace("_", " ")}
      </Badge>
    ),
  },
  {
    accessorKey: "testCount",
    header: "Tests",
    cell: ({ row }) => row.getValue<number>("testCount"),
  },
  {
    id: "referral",
    header: "Referral",
    cell: ({ row }) =>
      row.original.isReferral ? (
        <div className="flex items-center gap-2">
          <Badge variant="secondary">IDC</Badge>
          {canShare && <ShareReferralButton labOrderId={row.original.id} />}
        </div>
      ) : null,
  },
  {
    accessorKey: "orderedAt",
    header: "Ordered",
    cell: ({ row }) => format(parseISO(row.getValue<string>("orderedAt")), "dd MMM, h:mm a"),
  },
  ];
}
