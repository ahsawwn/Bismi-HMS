import { useMemo } from "react";
import { History } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { DatePicker } from "@/shared/components/ui/date-picker";
import { Label } from "@/shared/components/ui/label";
import { useShiftsRange } from "../../hooks/useShiftOversight";
import { personName, roleName } from "./ActiveShiftsSection";
import { recentShiftColumns, recentShiftsCsv } from "./recentShiftColumns";

const options = (values: string[]) =>
  [...new Set(values)].sort().map((value) => ({ label: value, value }));

/** Shift history over a business-date range (default today), filterable and exportable. */
export function RecentShiftsSection({
  from, to, onFrom, onTo,
}: {
  from: string;
  to: string;
  onFrom: (value: string) => void;
  onTo: (value: string) => void;
}) {
  const inverted = from > to;
  const shifts = useShiftsRange({ fromDate: from, toDate: to });
  const rows = useMemo(() => shifts.data ?? [], [shifts.data]);
  const filters = useMemo(
    () => [
      { columnId: "name", title: "User", options: options(rows.map(personName)) },
      { columnId: "role", title: "Role", options: options(rows.map((row) => roleName(row.role))) },
    ],
    [rows],
  );

  return (
    <section className="space-y-3" aria-labelledby="recent-shifts-title">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <h2 id="recent-shifts-title" className="text-lg font-semibold">Recent shifts</h2>
        <div className="flex flex-wrap items-end gap-3">
          <div className="grid gap-1.5">
            <Label htmlFor="shifts-from">From</Label>
            <DatePicker id="shifts-from" value={from} maxDate="today" onChange={(v) => v && onFrom(v)} aria-invalid={inverted} />
          </div>
          <div className="grid gap-1.5">
            <Label htmlFor="shifts-to">To</Label>
            <DatePicker id="shifts-to" value={to} maxDate="today" onChange={(v) => v && onTo(v)} aria-invalid={inverted} />
          </div>
        </div>
      </div>
      {inverted ? (
        <p className="text-sm text-destructive">From must be on or before To.</p>
      ) : shifts.isError ? (
        <p className="text-sm text-destructive">Could not load shifts: {shifts.error.message}</p>
      ) : !shifts.isPending && rows.length === 0 ? (
        <EmptyState icon={History} title="No shifts in this range" description="Pick a wider range." />
      ) : (
        <DataTable
          columns={recentShiftColumns}
          data={rows}
          isLoading={shifts.isPending}
          searchKey="name"
          searchPlaceholder="Search staff…"
          facetedFilters={filters}
          csv={{ filename: `shifts-${from}-to-${to}.csv`, ...recentShiftsCsv }}
        />
      )}
    </section>
  );
}
