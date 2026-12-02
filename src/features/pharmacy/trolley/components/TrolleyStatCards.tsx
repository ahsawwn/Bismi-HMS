import { Card, CardContent } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import type { TrolleyStatus } from "../schemas/trolleySchema";

function Stat({ label, value, hint, tone }: { label: string; value: number; hint?: string; tone?: string }) {
  return (
    <Card>
      <CardContent>
        <p className="text-sm text-muted-foreground">{label}</p>
        <p className={`tabular text-2xl font-semibold ${tone ?? ""}`}>{value}</p>
        {hint && <p className="text-xs text-muted-foreground">{hint}</p>}
      </CardContent>
    </Card>
  );
}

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
      <Stat label="Items on trolley" value={status.itemCount} />
      <Stat
        label="Low stock (below minimum)"
        value={status.lowCount}
        hint={status.emptyCount > 0 ? `${status.emptyCount} with none usable` : undefined}
        tone={status.lowCount > 0 ? "text-destructive" : undefined}
      />
      <Stat
        label={`Expiring within ${status.warningDays} days`}
        value={status.expiringCount}
        hint={status.expiredCount > 0 ? `${status.expiredCount} expired batch(es) to dispose` : undefined}
        tone={status.expiredCount > 0 ? "text-destructive" : undefined}
      />
    </div>
  );
}
