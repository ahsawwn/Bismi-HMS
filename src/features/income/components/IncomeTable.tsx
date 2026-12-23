import { useState } from "react";
import { AlertCircle, HandCoins } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import type { FacetedFilterConfig } from "@/shared/components/data-table/DataTableFacetedFilter";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { StatCard } from "@/shared/components/layout/StatCard";
import { Label } from "@/shared/components/ui/label";
import { useIncomes } from "../hooks/useIncome";
import { INCOME_SOURCES } from "../schemas/incomeSchema";
import { incomeColumns } from "./income-columns";
import { DatePicker } from "@/shared/components/ui/date-picker";
import { formatMoney } from "@/shared/lib/utils";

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
            <DatePicker id="income-from" value={from || null} onChange={(value) => setFrom(value ?? "")} clearable className="w-40" />
          </div>
          <div className="space-y-1">
            <Label htmlFor="income-to">To</Label>
            <DatePicker id="income-to" value={to || null} onChange={(value) => setTo(value ?? "")} clearable className="w-40" />
          </div>
        </div>
      </div>
      <div className="grid gap-4 sm:grid-cols-3">
        <StatCard
          icon={HandCoins}
          label={from || to ? "Income in this range" : "All listed income"}
          value={formatMoney(rows.reduce((total, income) => total + income.amountPaise, 0))}
          hint={`${rows.length} ${rows.length === 1 ? "entry" : "entries"}`}
          loading={incomes.isPending}
        />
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
