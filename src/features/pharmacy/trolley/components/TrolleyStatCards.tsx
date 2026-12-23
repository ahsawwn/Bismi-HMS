import { AlertTriangle, CalendarClock, Siren } from "lucide-react";

import { StatCard } from "@/shared/components/layout/StatCard";
import { Skeleton } from "@/shared/components/ui/skeleton";
import type { TrolleyStatus } from "../schemas/trolleySchema";

export function TrolleyStatCards({ status }: { status: TrolleyStatus | undefined }) {
  if (!status) {
    return (
      <div className="grid gap-4 sm:grid-cols-3">
        {[0, 1, 2].map((i) => <Skeleton key={i} className="h-24" />)}
      </div>
    );
  }
  return (
    <div className="grid gap-4 sm:grid-cols-3">
      <StatCard icon={Siren} label="Items on trolley" value={status.itemCount} />
      <StatCard
        icon={AlertTriangle}
        label="Low stock (below minimum)"
        value={status.lowCount}
        hint={status.emptyCount > 0 ? `${status.emptyCount} with none usable` : undefined}
        valueClassName={status.lowCount > 0 ? "text-destructive" : undefined}
      />
      <StatCard
        icon={CalendarClock}
        label={`Expiring within ${status.warningDays} days`}
        value={status.expiringCount}
        hint={status.expiredCount > 0 ? `${status.expiredCount} expired batch(es) to dispose` : undefined}
        valueClassName={status.expiredCount > 0 ? "text-destructive" : undefined}
      />
    </div>
  );
}
