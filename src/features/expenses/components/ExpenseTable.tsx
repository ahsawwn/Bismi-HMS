import { AlertCircle, CalendarDays, ListChecks, Receipt } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import type { FacetedFilterConfig } from "@/shared/components/data-table/DataTableFacetedFilter";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { StatCard } from "@/shared/components/layout/StatCard";
import { toIsoDate } from "@/shared/components/ui/date-picker";
import { formatMoney } from "@/shared/lib/utils";
import { EXPENSE_CATEGORIES, EXPENSE_KINDS, expenseKindLabel, type Expense } from "../schemas/expenseSchema";
import { useExpenses } from "../hooks/useExpenses";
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

const sum = (rows: Expense[]) => rows.reduce((total, expense) => total + expense.amountPaise, 0);
const entries = (count: number) => `${count} ${count === 1 ? "entry" : "entries"}`;

export function ExpenseTable() {
  const expenses = useExpenses();
  const rows = expenses.data ?? [];
  const today = toIsoDate(new Date());
  const todays = rows.filter((expense) => expense.spentOn === today);
  const months = rows.filter((expense) => expense.spentOn.startsWith(today.slice(0, 7)));

  return (
    <div className="space-y-4">
      <div className="grid gap-4 sm:grid-cols-3">
        <StatCard icon={Receipt} label="Spent today" value={formatMoney(sum(todays))} hint={entries(todays.length)} loading={expenses.isPending} />
        <StatCard icon={CalendarDays} label="Spent this month" value={formatMoney(sum(months))} hint={entries(months.length)} loading={expenses.isPending} />
        <StatCard icon={ListChecks} label="All listed expenses" value={formatMoney(sum(rows))} hint={entries(rows.length)} loading={expenses.isPending} />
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
          data={rows}
          isLoading={expenses.isPending}
          searchKey="description"
          searchPlaceholder="Search descriptions…"
          facetedFilters={[categoryFilter, kindFilter]}
        />
      )}
    </div>
  );
}
