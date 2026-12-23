import { Clock4, Scale, Timer, Users } from "lucide-react";

import { StatCard } from "@/shared/components/layout/StatCard";
import { formatMoney } from "@/shared/lib/utils";
import type { ActiveShiftRow, ShiftHistoryRow } from "../../schemas/oversightSchema";

/** Open shifts, staff on duty, late openings and cash variance today. */
export function ShiftSummaryCards({
  active, today, isLoading,
}: {
  active: ActiveShiftRow[];
  today: ShiftHistoryRow[];
  isLoading: boolean;
}) {
  const onDuty = new Set(active.filter((row) => row.status === "open").map((row) => row.userId)).size;
  const late = today.filter((row) => row.lateMinutes > 0);
  const lateMinutes = late.reduce((sum, row) => sum + row.lateMinutes, 0);
  const variances = today.filter((row) => row.variancePaise !== null && row.variancePaise !== 0);
  const variance = variances.reduce((sum, row) => sum + (row.variancePaise ?? 0), 0);

  return (
    <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
      <StatCard icon={Clock4} label="Shifts open now" value={String(active.length)} loading={isLoading} />
      <StatCard icon={Users} label="Staff on duty" value={String(onDuty)} hint="With a running session" loading={isLoading} />
      <StatCard
        icon={Timer}
        label="Late openings today"
        value={String(late.length)}
        hint={late.length > 0 ? `${lateMinutes} min late in total` : "Nobody opened late"}
        loading={isLoading}
      />
      <StatCard
        icon={Scale}
        label="Cashier variance today"
        value={variances.length > 0 ? formatMoney(variance) : "None"}
        hint={variances.length > 0 ? `${variances.length} ${variances.length === 1 ? "shift" : "shifts"} off at close` : "Every close balanced"}
        loading={isLoading}
        valueClassName={variances.length > 0 ? "text-destructive" : undefined}
      />
    </div>
  );
}
