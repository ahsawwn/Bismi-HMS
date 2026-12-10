import { useState } from "react";
import { format } from "date-fns";
import { useSearchParams } from "react-router-dom";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { DatePicker } from "@/shared/components/ui/date-picker";
import { formatMoney } from "@/shared/lib/utils";
import { earningsColumns, earningsCsv } from "./components/earnings-columns";
import { EarningsVisitsTable } from "./components/EarningsVisitsTable";
import { useDayEarnings } from "./hooks/useEarnings";

function Stat({ label, value, hint }: { label: string; value: string; hint?: string }) {
  return (
    <Card>
      <CardHeader className="pb-2">
        <CardTitle className="text-sm font-medium text-muted-foreground">{label}</CardTitle>
      </CardHeader>
      <CardContent>
        <p className="text-2xl font-semibold tabular">{value}</p>
        {hint && <p className="mt-1 text-xs text-muted-foreground">{hint}</p>}
      </CardContent>
    </Card>
  );
}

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
          <Stat label="Total shares for the day" value={formatMoney(day.data?.totalSharePaise ?? 0)}
            hint="Accrued on billed charges; paid out per your payroll." />
          <Stat label="People earning a share" value={String(sharing)} hint={`${rows.length} listed`} />
          <Stat label="Monthly base salaries listed"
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
