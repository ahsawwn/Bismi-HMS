import { Droplet } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";
import { useBloodDashboard } from "../hooks/useBloodBank";
import { componentLabel, expiryText, expiryTone } from "../lib/bloodbank";
import { StockMatrix } from "./StockMatrix";

function Stat({ label, value, tone, onClick }: { label: string; value: number; tone?: string; onClick?: () => void }) {
  return (
    <button type="button" onClick={onClick} disabled={!onClick}
      className="rounded-lg border bg-card p-4 text-left enabled:hover:bg-muted/50">
      <p className="text-sm text-muted-foreground">{label}</p>
      <p className={cn("tabular text-2xl font-semibold", tone)}>{value}</p>
    </button>
  );
}

export function DashboardTab({ onOpenTab }: { onOpenTab: (tab: string) => void }) {
  const dashboard = useBloodDashboard();
  if (dashboard.isPending) return <Skeleton className="h-96 w-full" />;
  if (dashboard.isError) {
    return <EmptyState icon={Droplet} title="Could not load the blood bank" description={dashboard.error.message} />;
  }
  const data = dashboard.data;
  const warning = data.settings.expiryWarningDays;

  return (
    <div className="space-y-4">
      <div className="grid gap-3 sm:grid-cols-3 lg:grid-cols-5">
        <Stat label="Active requests" value={data.activeRequests} onClick={() => onOpenTab("requests")} />
        <Stat label="Urgent / emergency" value={data.urgentRequests}
          tone={data.urgentRequests > 0 ? "text-destructive" : undefined} onClick={() => onOpenTab("requests")} />
        <Stat label="Received today" value={data.receivedToday} onClick={() => onOpenTab("inventory")} />
        <Stat label="Issued today" value={data.issuedToday} />
        <Stat label="Transfused today" value={data.transfusedToday} onClick={() => onOpenTab("transfusions")} />
      </div>
      <Card>
        <CardHeader>
          <CardTitle>Stock on hand</CardTitle>
          <CardDescription>
            Available units. Amber is below {data.settings.lowStockThreshold}, red is none.
            {data.lowStock.length > 0 && ` Low red cells: ${data.lowStock.map((row) => `${row.bloodGroup} (${row.available})`).join(", ")}.`}
          </CardDescription>
        </CardHeader>
        <CardContent><StockMatrix cells={data.inventory} threshold={data.settings.lowStockThreshold} /></CardContent>
      </Card>
      <Card>
        <CardHeader>
          <CardTitle>Expiring in the next {warning} days</CardTitle>
          <CardDescription>Use these first, or arrange a return to the supplying bank.</CardDescription>
        </CardHeader>
        <CardContent>
          {data.expiring.length === 0 ? (
            <p className="text-sm text-muted-foreground">Nothing expires in the warning window.</p>
          ) : (
            <ul className="divide-y text-sm">
              {data.expiring.map((unit) => (
                <li key={unit.id} className="flex flex-wrap items-center justify-between gap-2 py-2">
                  <span className="font-medium">Bag {unit.bagNumber}</span>
                  <span>{unit.bloodGroup} · {componentLabel(unit.component)} · {unit.status}</span>
                  <span className={cn("tabular", expiryTone(unit.daysToExpiry, warning))}>
                    {formatDisplayDate(unit.expiryOn)} ({expiryText(unit.daysToExpiry)})
                  </span>
                </li>
              ))}
            </ul>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
