import { useState } from "react";
import { subDays } from "date-fns";
import { CalendarRange, Download } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { Button } from "@/shared/components/ui/button";
import { DatePicker, toIsoDate } from "@/shared/components/ui/date-picker";
import { Label } from "@/shared/components/ui/label";
import { downloadCsv } from "@/shared/lib/csv";
import { useAttendanceHistory } from "../hooks/useAttendance";
import { attendanceCsv } from "../lib/csv";
import { historyColumns } from "./historyColumns";

const OTP_FILTER = {
  columnId: "otp",
  title: "Shift close OTP",
  options: [
    { label: "Used", value: "yes" },
    { label: "Not used", value: "no" },
  ],
};

/** Admin-only attendance history over a business-date range, with CSV export. */
export function AttendanceHistory() {
  const [from, setFrom] = useState(() => toIsoDate(subDays(new Date(), 7)));
  const [to, setTo] = useState(() => toIsoDate(new Date()));
  const inverted = from > to;
  const history = useAttendanceHistory({ from, to });
  const rows = history.data ?? [];

  function exportCsv() {
    if (rows.length === 0) {
      toast.info("Nothing to export for this range");
      return;
    }
    downloadCsv(`attendance-${from}-to-${to}.csv`, attendanceCsv(rows));
    toast.success(`Exported ${rows.length} record${rows.length === 1 ? "" : "s"}`);
  }

  return (
    <section className="space-y-4" aria-labelledby="attendance-history-title">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h2 id="attendance-history-title" className="text-lg font-semibold">
            History
          </h2>
          <p className="text-sm text-muted-foreground">Check-ins and check-outs by business date.</p>
        </div>
        <div className="flex flex-wrap items-end gap-3">
          <div className="grid gap-1.5">
            <Label htmlFor="attendance-from">From</Label>
            <DatePicker
              id="attendance-from"
              value={from}
              maxDate="today"
              onChange={(value) => value && setFrom(value)}
              aria-invalid={inverted}
            />
          </div>
          <div className="grid gap-1.5">
            <Label htmlFor="attendance-to">To</Label>
            <DatePicker
              id="attendance-to"
              value={to}
              maxDate="today"
              onChange={(value) => value && setTo(value)}
              aria-invalid={inverted}
            />
          </div>
          <Button variant="outline" onClick={exportCsv} disabled={history.isPending || inverted}>
            <Download /> Export CSV
          </Button>
        </div>
      </div>
      {inverted ? (
        <p className="text-sm text-destructive">From must be on or before To.</p>
      ) : history.isError ? (
        <p className="text-sm text-destructive">Could not load history: {history.error.message}</p>
      ) : !history.isPending && rows.length === 0 ? (
        <EmptyState
          icon={CalendarRange}
          title="No attendance in this range"
          description="Pick a wider range, or check that staff are checking in."
        />
      ) : (
        <DataTable
          columns={historyColumns}
          data={rows}
          isLoading={history.isPending}
          searchKey="fullName"
          searchPlaceholder="Search staff…"
          facetedFilters={[OTP_FILTER]}
        />
      )}
    </section>
  );
}
