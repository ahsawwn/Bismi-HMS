import type { ColumnDef } from "@tanstack/react-table";
import { format, parseISO } from "date-fns";
import { Trash2 } from "lucide-react";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { formatMoney } from "@/shared/lib/utils";
import { useDeleteIncome } from "../hooks/useIncome";
import type { Income } from "../schemas/incomeSchema";

function IncomeRowActions({ income }: { income: Income }) {
  const deleteIncome = useDeleteIncome();
  const { canDelete } = usePermissions();

  if (!canDelete) return null;

  return (
    <AlertDialog>
      <AlertDialogTrigger asChild>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={`Delete ${income.description}`}
          onClick={(event) => event.stopPropagation()}
        >
          <Trash2 />
        </Button>
      </AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Delete this income entry?</AlertDialogTitle>
          <AlertDialogDescription>
            {income.source} · {income.description} · {formatMoney(income.amountPaise)}.
            This cannot be undone.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction
            variant="destructive"
            disabled={deleteIncome.isPending}
            onClick={() =>
              deleteIncome.mutate(income.id, {
                onSuccess: () => toast.success("Income entry deleted"),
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

export const incomeColumns: ColumnDef<Income>[] = [
  {
    accessorKey: "receivedOn",
    header: ({ column }) => (
      <DataTableColumnHeader column={column} title="Date" />
    ),
    cell: ({ row }) => format(parseISO(row.getValue("receivedOn")), "dd MMM yyyy"),
  },
  {
    accessorKey: "source",
    header: ({ column }) => (
      <DataTableColumnHeader column={column} title="Source" />
    ),
    filterFn: "arrIncludesSome",
    cell: ({ row }) => (
      <span className="font-medium capitalize">{row.getValue<string>("source")}</span>
    ),
  },
  {
    accessorKey: "description",
    header: ({ column }) => (
      <DataTableColumnHeader column={column} title="Description" />
    ),
    cell: ({ row }) => <span>{row.getValue("description")}</span>,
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
    id: "actions",
    header: () => <span className="sr-only">Actions</span>,
    cell: ({ row }) => <IncomeRowActions income={row.original} />,
  },
];
