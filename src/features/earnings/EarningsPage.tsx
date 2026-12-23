import { useState } from "react";
import { Banknote, HandCoins, UsersRound } from "lucide-react";
import { format } from "date-fns";
import { useSearchParams } from "react-router-dom";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { StatCard } from "@/shared/components/layout/StatCard";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { DatePicker } from "@/shared/components/ui/date-picker";
import { formatMoney } from "@/shared/lib/utils";
import { earningsColumns, earningsCsv } from "./components/earnings-columns";
import { EarningsVisitsTable } from "./components/EarningsVisitsTable";
import { useDayEarnings } from "./hooks/useEarnings";

/** Admin end-of-day earnings: who earned what share on one business day. */
export default function EarningsPage() {
  const [params, setParams] = useSearchParams();
  const [date, setDate] = useState(params.get("date") ?? format(new Date(), "yyyy-MM-dd"));
  const day = useDayEarnings(date);
  const rows = day.data?.rows ?? [];
  const sharing = rows.filter((row) => row.totalSharePaise > 0).length;

  return (
    <PageContainer max="full">
      <PageHeader
        title="Earnings"
        description="Doctor and staff shares accrue on what was billed on the day of the visit. Base salaries are monthly and shown for reference."
        action={
          <DatePicker
            className="w-44"
            value={date}
            maxDate="today"
            onChange={(value) => {
              if (!value) return;
              setDate(value);
              setParams({ date: value }, { replace: true });
            }}
          />
        }
      />
        <div className="grid gap-4 sm:grid-cols-3">
          <StatCard icon={HandCoins} loading={day.isPending} label="Total shares for the day" value={formatMoney(day.data?.totalSharePaise ?? 0)}
            hint="Accrued on billed charges; paid out per your payroll." />
          <StatCard icon={UsersRound} loading={day.isPending} label="People earning a share" value={String(sharing)} hint={`${rows.length} listed`} />
          <StatCard icon={Banknote} loading={day.isPending} label="Monthly base salaries listed"
            value={formatMoney(rows.reduce((sum, row) => sum + row.baseSalaryMonthlyPaise, 0))}
            hint="Monthly, not part of today's total." />
        </div>
      {day.isError ? (
        <p className="text-sm text-destructive">{day.error.message}</p>
      ) : (
        <DataTable
          columns={earningsColumns}
          data={rows}
          isLoading={day.isPending}
          searchKey="name"
          searchPlaceholder="Search doctors and staff…"
          renderExpanded={(row) => <EarningsVisitsTable row={row} />}
          csv={earningsCsv(date)}
        />
      )}
    </PageContainer>
  );
}
