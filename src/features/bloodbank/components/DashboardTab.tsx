import { ClipboardList, Droplet, Droplets, PackageCheck, PackageMinus, Siren } from "lucide-react";

import { StatCard } from "@/shared/components/layout/StatCard";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";
import { useBloodDashboard } from "../hooks/useBloodBank";
import { componentLabel, expiryText, expiryTone } from "../lib/bloodbank";
import { StockMatrix } from "./StockMatrix";

export function DashboardTab({ onOpenTab }: { onOpenTab: (tab: string) => void }) {
  const dashboard = useBloodDashboard();
  if (dashboard.isPending) return (
    <div className="space-y-6">
      <Skeleton className="h-24 w-full rounded-xl" />
      <Skeleton className="h-96 w-full rounded-xl" />
    </div>
  );
  if (dashboard.isError) {
    return <EmptyState icon={Droplet} title="Could not load the blood bank" description={dashboard.error.message} />;
  }
  const data = dashboard.data;
  const warning = data.settings.expiryWarningDays;

  return (
    <div className="space-y-6">
      <div className="grid gap-4 sm:grid-cols-3 xl:grid-cols-5">
        <StatCard icon={ClipboardList} label="Active requests" value={data.activeRequests} onClick={() => onOpenTab("requests")} />
        <StatCard icon={Siren} label="Urgent / emergency" value={data.urgentRequests}
          valueClassName={data.urgentRequests > 0 ? "text-destructive" : undefined} onClick={() => onOpenTab("requests")} />
        <StatCard icon={PackageCheck} label="Received today" value={data.receivedToday} onClick={() => onOpenTab("inventory")} />
        <StatCard icon={PackageMinus} label="Issued today" value={data.issuedToday} />
        <StatCard icon={Droplets} label="Transfused today" value={data.transfusedToday} onClick={() => onOpenTab("transfusions")} />
      </div>
      <Card>
        <CardHeader>
          <CardTitle>Stock on hand</CardTitle>
          <CardDescription>
            Available units. Amber is below {data.settings.lowStockThreshold}, red is none.
            {data.lowStock.length > 0 && ` Low red cells: ${data.lowStock.map((row) => `${row.bloodGroup} (${row.available})`).join(", ")}.`}
          </CardDescription>
        </CardHeader>
        <CardContent>
          <StockMatrix cells={data.inventory} threshold={data.settings.lowStockThreshold} lowRedCells={data.lowStock} />
        </CardContent>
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
