import { useMemo, useState } from "react";
import { History } from "lucide-react";
import { subDays } from "date-fns";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { DatePicker, toIsoDate } from "@/shared/components/ui/date-picker";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { ACTION_FILTER, ActivitySource, activityColumns, activityCsv } from "./components/activity-columns";
import { useTrolleyActivity } from "./hooks/useTrolley";

/** Every restock, use and disposal, filterable and exportable. */
export default function TrolleyActivityPage() {
  const [from, setFrom] = useState<string | null>(toIsoDate(subDays(new Date(), 30)));
  const [to, setTo] = useState<string | null>(null);
  const [patient, setPatient] = useState("");
  const activity = useTrolleyActivity(from, to);
  const rows = useMemo(() => {
    const needle = patient.trim().toLowerCase();
    const all = activity.data ?? [];
    return needle ? all.filter((row) => row.patientName?.toLowerCase().includes(needle)) : all;
  }, [activity.data, patient]);

  return (
    <PageContainer max="wide">
      <PageHeader title="Trolley activity" description="Restocks from the main pharmacy, use on patients, and disposals." />
      <div className="flex flex-wrap items-end gap-4">
        <div className="grid gap-1.5">
          <Label htmlFor="activity-from">From</Label>
          <DatePicker id="activity-from" value={from} onChange={setFrom} maxDate="today" clearable />
        </div>
        <div className="grid gap-1.5">
          <Label htmlFor="activity-to">To</Label>
          <DatePicker id="activity-to" value={to} onChange={setTo} maxDate="today" clearable placeholder="Today" />
        </div>
        <div className="grid gap-1.5">
          <Label htmlFor="activity-patient">Patient</Label>
          <Input id="activity-patient" value={patient} onChange={(e) => setPatient(e.target.value)}
            placeholder="Search patient…" className="w-56" />
        </div>
      </div>
      {activity.isError ? (
        <p className="text-sm text-destructive">{activity.error.message}</p>
      ) : !activity.isPending && activity.data?.length === 0 ? (
        <EmptyState icon={History} title="No trolley activity" description="Nothing was restocked or used in this period." />
      ) : (
        <DataTable
          columns={activityColumns}
          data={rows}
          isLoading={activity.isPending}
          searchKey="itemName"
          searchPlaceholder="Search item…"
          facetedFilters={[ACTION_FILTER]}
          csv={activityCsv}
          renderExpanded={(row) => <ActivitySource row={row} />}
        />
      )}
    </PageContainer>
  );
}
