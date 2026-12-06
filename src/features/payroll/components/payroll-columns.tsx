import type { CellContext, ColumnDef } from "@tanstack/react-table";
import { format, parseISO } from "date-fns";
import { Trash2 } from "lucide-react";
import { toast } from "sonner";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { formatMoney } from "@/shared/lib/utils";
import { useDeleteSalaryPayment } from "../hooks/usePayroll";
import type { SalaryPayment } from "../schemas/payrollSchema";

function PaymentRowActions({ payment }: { payment: SalaryPayment }) {
  const deletePayment = useDeleteSalaryPayment();

  return (
    <AlertDialog>
      <AlertDialogTrigger asChild>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={`Delete payment for ${payment.staffName}`}
          onClick={(event) => event.stopPropagation()}
        >
          <Trash2 />
        </Button>
      </AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Delete this salary payment?</AlertDialogTitle>
          <AlertDialogDescription>
            {payment.staffName} · {payment.month} · {formatMoney(payment.amountPaise)}. The member
            can be paid again for that month afterwards.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction
            variant="destructive"
            disabled={deletePayment.isPending}
            onClick={() =>
              deletePayment.mutate(payment.id, {
                onSuccess: () => toast.success("Salary payment deleted"),
                onError: (error) => toast.error(error.message),
              })
            }
          >
            Delete
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

export function createPayrollColumns(canManage: boolean): ColumnDef<SalaryPayment>[] {
  return [
    {
      accessorKey: "staffName",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Staff" />,
      cell: ({ row }) => <span className="font-medium">{row.getValue<string>("staffName")}</span>,
    },
    {
      accessorKey: "paidOn",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Paid on" />,
      cell: ({ row }) => format(parseISO(row.getValue("paidOn")), "dd MMM yyyy"),
    },
    {
      accessorKey: "paymentMethod",
      header: "Method",
      cell: ({ row }) => (
        <span className="capitalize">{row.getValue<string>("paymentMethod")}</span>
      ),
    },
    {
      accessorKey: "amountPaise",
      header: ({ column }) => (
        <div className="text-right">
          <DataTableColumnHeader column={column} title="Amount" />
        </div>
      ),
      cell: ({ row }) => (
        <div className="text-right tabular-nums">
          {formatMoney(row.getValue<number>("amountPaise"))}
        </div>
      ),
    },
    {
      id: "status",
      header: "Status",
      cell: () => <StatusBadge status="paid" />,
    },
    ...(canManage
      ? [{
          id: "actions",
          header: () => <span className="sr-only">Actions</span>,
          cell: (props: CellContext<SalaryPayment, unknown>) => (
            <PaymentRowActions payment={props.row.original} />
          ),
        }]
      : []),
  ];
}
