import { useState } from "react";
import { AlertCircle } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import type { FacetedFilterConfig } from "@/shared/components/data-table/DataTableFacetedFilter";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { useIncomes } from "../hooks/useIncome";
import { INCOME_SOURCES } from "../schemas/incomeSchema";
import { AddIncomeDialog } from "./AddIncomeDialog";
import { incomeColumns } from "./income-columns";

const sourceFilter: FacetedFilterConfig = {
  columnId: "source",
  title: "Source",
  options: INCOME_SOURCES.map((source) => ({
    label: source.replace(/\b\w/g, (letter) => letter.toUpperCase()),
    value: source,
  })),
};

export function IncomeTable() {
  const incomes = useIncomes();
  const [from, setFrom] = useState("");
  const [to, setTo] = useState("");

  const rows = (incomes.data ?? []).filter((income) => {
    if (from && income.receivedOn < from) return false;
    if (to && income.receivedOn > to) return false;
    return true;
  });

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div className="flex flex-wrap items-end gap-3">
          <div className="space-y-1">
            <Label htmlFor="income-from">From</Label>
            <Input
              id="income-from"
              type="date"
              value={from}
              onChange={(event) => setFrom(event.target.value)}
              className="w-40"
            />
          </div>
          <div className="space-y-1">
            <Label htmlFor="income-to">To</Label>
            <Input
              id="income-to"
              type="date"
              value={to}
              onChange={(event) => setTo(event.target.value)}
              className="w-40"
            />
          </div>
        </div>
        <AddIncomeDialog />
      </div>

      {incomes.isError ? (
        <EmptyState
          icon={AlertCircle}
          title="Could not load income"
          description={incomes.error.message}
        />
      ) : (
        <DataTable
          columns={incomeColumns}
          data={rows}
          isLoading={incomes.isPending}
          searchKey="source"
          searchPlaceholder="Search income…"
          facetedFilters={[sourceFilter]}
        />
      )}
    </div>
  );
}
