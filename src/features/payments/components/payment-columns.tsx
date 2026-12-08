import type { ColumnDef } from "@tanstack/react-table";
import { format } from "date-fns";
import { Undo2 } from "lucide-react";
import { Link } from "react-router-dom";

import { parseUtcStamp } from "@/features/attendance/lib/time";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { cn, formatMoney } from "@/shared/lib/utils";
import { methodLabel } from "../lib/methods";
import type { PaymentRow } from "../schemas/paymentSchema";
import { RequirePermission } from "@/features/permissions/components/RequirePermission";

/** `onReverse` is left out for roles that may only read. */
export function paymentColumns(onReverse?: (row: PaymentRow) => void): ColumnDef<PaymentRow>[] {
  return onReverse ? [...COLUMNS, reverseColumn(onReverse)] : COLUMNS;
}

function reverseColumn(onReverse: (row: PaymentRow) => void): ColumnDef<PaymentRow> {
  return {
    id: "actions",
    header: "",
    cell: ({ row }) =>
      row.original.reversalOfPaymentId === null && !row.original.reversedAt ? (
        <RequirePermission permission="reverse_payment" action="reverse a payment">
          <Button size="sm" variant="ghost" onClick={() => onReverse(row.original)}>
            <Undo2 /> Reverse
          </Button>
        </RequirePermission>
      ) : null,
  };
}

const COLUMNS: ColumnDef<PaymentRow>[] = [
  {
    accessorKey: "receivedAt",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Date" />,
    cell: ({ row }) => (
      <div>
        <p>{row.original.businessDate}</p>
        <p className="text-xs text-muted-foreground">
          {format(parseUtcStamp(row.original.receivedAt), "dd MMM, h:mm a")}
        </p>
      </div>
    ),
  },
  {
    accessorKey: "patientName",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Patient" />,
    cell: ({ row }) => (
      <Link className="font-medium hover:underline" to={`/visits/${row.original.visitId}`}>
        {row.original.patientName}
      </Link>
    ),
  },
  { accessorKey: "chargeDescription", header: "Charge" },
  {
    accessorKey: "amountPaise",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Amount" />,
    cell: ({ row }) => (
      <span className="inline-flex items-center gap-2">
        <span
          className={cn("tabular font-medium", row.original.amountPaise < 0 && "text-destructive")}
        >
          {formatMoney(row.original.amountPaise)}
        </span>
        {row.original.reversalOfPaymentId !== null && <Badge variant="outline">Reversal</Badge>}
        {row.original.reversedAt && <Badge variant="outline">Reversed</Badge>}
      </span>
    ),
  },
  { accessorKey: "method", header: "Method", cell: ({ row }) => methodLabel(row.original.method) },
  {
    accessorKey: "reference",
    header: "Reference",
    cell: ({ row }) => row.original.reference ?? "—",
  },
  {
    accessorKey: "receivedByName",
    header: "Received by",
    cell: ({ row }) => row.original.receivedByName ?? "—",
  },
];
