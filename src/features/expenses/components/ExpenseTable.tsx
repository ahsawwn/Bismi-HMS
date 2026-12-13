import { AlertCircle } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import type { FacetedFilterConfig } from "@/shared/components/data-table/DataTableFacetedFilter";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { EXPENSE_CATEGORIES, EXPENSE_KINDS, expenseKindLabel } from "../schemas/expenseSchema";
import { useExpenses } from "../hooks/useExpenses";
import { AddExpenseDialog } from "./AddExpenseDialog";
import { expenseColumns } from "./expense-columns";

const categoryFilter: FacetedFilterConfig = {
  columnId: "category",
  title: "Category",
  options: EXPENSE_CATEGORIES.map((category) => ({
    label: category.charAt(0).toUpperCase() + category.slice(1),
    value: category,
  })),
};

const kindFilter: FacetedFilterConfig = {
  columnId: "expenseKind",
  title: "Kind",
  options: EXPENSE_KINDS.map((kind) => ({ label: expenseKindLabel(kind), value: kind })),
};

export function ExpenseTable() {
  const expenses = useExpenses();

  return (
    <div className="space-y-4">
      <div className="flex justify-end">
        <AddExpenseDialog />
      </div>

      {expenses.isError ? (
        <EmptyState
          icon={AlertCircle}
          title="Could not load expenses"
          description={expenses.error.message}
        />
      ) : (
        <DataTable
          columns={expenseColumns}
          data={expenses.data ?? []}
          isLoading={expenses.isPending}
          searchKey="description"
          searchPlaceholder="Search descriptions…"
          facetedFilters={[categoryFilter, kindFilter]}
        />
      )}
    </div>
  );
}
