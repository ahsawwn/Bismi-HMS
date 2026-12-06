import { Clock4, Scale, Timer, Users } from "lucide-react";
import type { LucideIcon } from "lucide-react";

import { Card, CardContent } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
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
      <Stat icon={Clock4} label="Shifts open now" value={String(active.length)} isLoading={isLoading} />
      <Stat icon={Users} label="Staff on duty" value={String(onDuty)} note="With a running session" isLoading={isLoading} />
      <Stat
        icon={Timer}
        label="Late openings today"
        value={String(late.length)}
        note={late.length > 0 ? `${lateMinutes} min late in total` : "Nobody opened late"}
        isLoading={isLoading}
      />
      <Stat
        icon={Scale}
        label="Cashier variance today"
        value={variances.length > 0 ? formatMoney(variance) : "None"}
        note={variances.length > 0 ? `${variances.length} ${variances.length === 1 ? "shift" : "shifts"} off at close` : "Every close balanced"}
        isLoading={isLoading}
        alert={variances.length > 0}
      />
    </div>
  );
}

function Stat({
  icon: Icon, label, value, note, isLoading, alert = false,
}: {
  icon: LucideIcon;
  label: string;
  value: string;
  note?: string;
  isLoading: boolean;
  alert?: boolean;
}) {
  return (
    <Card className="py-4">
      <CardContent className="space-y-1 px-4">
        <div className="flex items-center gap-2 text-sm text-muted-foreground">
          <Icon className="size-4" aria-hidden="true" /> {label}
        </div>
        {isLoading ? (
          <Skeleton className="h-7 w-20" />
        ) : (
          <p className={alert ? "text-2xl font-semibold tabular text-destructive" : "text-2xl font-semibold tabular"}>{value}</p>
        )}
        {note && !isLoading && <p className="text-xs text-muted-foreground">{note}</p>}
      </CardContent>
    </Card>
  );
}
