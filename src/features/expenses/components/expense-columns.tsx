import type { ColumnDef } from "@tanstack/react-table";
import { format, parseISO } from "date-fns";
import { MoreHorizontal, Trash2 } from "lucide-react";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { Button } from "@/shared/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";
import { formatMoney } from "@/shared/lib/utils";
import { useDeleteExpense } from "../hooks/useExpenses";
import { expenseKindLabel, type Expense } from "../schemas/expenseSchema";

function ExpenseRowActions({ expense }: { expense: Expense }) {
  const deleteExpense = useDeleteExpense();
  const { canDelete } = usePermissions();

  if (!canDelete) return null;

  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={`Actions for ${expense.description}`}
          onClick={(event) => event.stopPropagation()}
        >
          <MoreHorizontal />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuItem
          variant="destructive"
          disabled={deleteExpense.isPending}
          onClick={() =>
            deleteExpense.mutate(expense.id, {
              onSuccess: () => toast.success("Expense deleted"),
              onError: (error) => toast.error(error.message),
            })
          }
        >
          <Trash2 /> Delete
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

export const expenseColumns: ColumnDef<Expense>[] = [
  {
    accessorKey: "spentOn",
    header: ({ column }) => (
      <DataTableColumnHeader column={column} title="Date" />
    ),
    cell: ({ row }) => format(parseISO(row.getValue("spentOn")), "dd MMM yyyy"),
  },
  {
    accessorKey: "shiftId",
    header: "Shift",
    cell: ({ row }) => {
      const shiftId = row.getValue<number | null>("shiftId");
      return shiftId === null ? "—" : `#${shiftId}`;
    },
  },
  {
    accessorKey: "category",
    header: ({ column }) => (
      <DataTableColumnHeader column={column} title="Category" />
    ),
    filterFn: "arrIncludesSome",
    cell: ({ row }) => (
      <span className="capitalize">{row.getValue<string>("category")}</span>
    ),
  },
  {
    accessorKey: "description",
    header: ({ column }) => (
      <DataTableColumnHeader column={column} title="Description" />
    ),
    cell: ({ row }) => (
      <span className="font-medium">{row.getValue("description")}</span>
    ),
  },
  {
    id: "person",
    accessorFn: (expense) => expense.attributedToName ?? "",
    header: "For",
    cell: ({ row }) => {
      const { attributedToName, attributedToType } = row.original;
      if (!attributedToType) return <span className="text-muted-foreground">—</span>;
      return `${attributedToName ?? "Removed"} · ${attributedToType === "doctor" ? "Doctor" : "Staff"}`;
    },
  },
  {
    accessorKey: "expenseKind",
    header: "Kind",
    filterFn: "arrIncludesSome",
    cell: ({ row }) => expenseKindLabel(row.original.expenseKind),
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
    cell: ({ row }) => <ExpenseRowActions expense={row.original} />,
  },
];
