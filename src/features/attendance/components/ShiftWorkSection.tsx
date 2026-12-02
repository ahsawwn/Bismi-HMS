import { useMemo, useState } from "react";
import { startOfWeek, subDays } from "date-fns";
import { Clock4, FileDown } from "lucide-react";
import { toast } from "sonner";

import { useShiftWork } from "@/features/shifts/hooks/useShifts";
import { generateShiftHistoryReport } from "@/features/reports/api/shiftHistoryReportApi";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { Button } from "@/shared/components/ui/button";
import { DatePicker, toIsoDate } from "@/shared/components/ui/date-picker";
import { Label } from "@/shared/components/ui/label";
import { groupShiftDays, lateSummary } from "../lib/shiftDays";
import { shiftDayColumns } from "./shiftDayColumns";

/**
 * Shifts per staff member per day: times, worked hours (sum of sessions),
 * pauses and lateness. Admins see everyone and can override; others see theirs.
 */
export function ShiftWorkSection({ isAdmin }: { isAdmin: boolean }) {
  const [from, setFrom] = useState(() => toIsoDate(subDays(new Date(), 7)));
  const [to, setTo] = useState(() => toIsoDate(new Date()));
  const [printing, setPrinting] = useState(false);
  const inverted = from > to;
  const work = useShiftWork({ from, to });
  const weekStart = toIsoDate(startOfWeek(new Date(), { weekStartsOn: 1 }));
  const week = useShiftWork({ from: weekStart, to: toIsoDate(new Date()) }, isAdmin);
  const days = useMemo(() => groupShiftDays(work.data ?? []), [work.data]);
  const columns = useMemo(() => shiftDayColumns(isAdmin), [isAdmin]);
  const late = lateSummary(week.data ?? []);

  async function printReport() {
    setPrinting(true);
    try {
      await generateShiftHistoryReport({ from, to });
    } catch (error) {
      toast.error(error instanceof Error ? error.message : String(error));
    } finally {
      setPrinting(false);
    }
  }

  return (
    <section className="space-y-4" aria-labelledby="shift-work-title">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h2 id="shift-work-title" className="text-lg font-semibold">Shifts</h2>
          <p className="text-sm text-muted-foreground">
            {isAdmin && week.data
              ? late.users === 0
                ? "Nobody opened late this week."
                : `${late.users} ${late.users === 1 ? "user" : "users"} late this week, avg ${late.avgMinutes} min.`
              : "Worked time is the sum of shift sessions; pauses are not counted."}
          </p>
        </div>
        <div className="flex flex-wrap items-end gap-3">
          <div className="grid gap-1.5">
            <Label htmlFor="shift-work-from">From</Label>
            <DatePicker id="shift-work-from" value={from} maxDate="today" onChange={(v) => v && setFrom(v)} aria-invalid={inverted} />
          </div>
          <div className="grid gap-1.5">
            <Label htmlFor="shift-work-to">To</Label>
            <DatePicker id="shift-work-to" value={to} maxDate="today" onChange={(v) => v && setTo(v)} aria-invalid={inverted} />
          </div>
          {isAdmin && (
            <Button variant="outline" onClick={printReport} loading={printing} disabled={inverted}>
              <FileDown /> Shift history PDF
            </Button>
          )}
        </div>
      </div>
      {inverted ? (
        <p className="text-sm text-destructive">From must be on or before To.</p>
      ) : work.isError ? (
        <p className="text-sm text-destructive">Could not load shifts: {work.error.message}</p>
      ) : !work.isPending && days.length === 0 ? (
        <EmptyState icon={Clock4} title="No shifts in this range" description="Pick a wider range." />
      ) : (
        <DataTable
          columns={columns}
          data={days}
          isLoading={work.isPending}
          searchKey="fullName"
          searchPlaceholder="Search staff…"
        />
      )}
    </section>
  );
}
