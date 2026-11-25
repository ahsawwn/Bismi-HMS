import { AlertTriangle } from "lucide-react";

import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import type { DashboardSummary } from "../schemas/dashboardSchema";

export function DashboardAlerts({ alerts }: { alerts: DashboardSummary["alerts"] }) {
  if (alerts.length === 0) return null;

  return (
    <div className="space-y-2">
      {alerts.map((alert) => (
        <Alert key={alert} variant="warning">
          <AlertTriangle className="size-4" aria-hidden="true" />
          <AlertTitle>Needs attention</AlertTitle>
          <AlertDescription>{alert}</AlertDescription>
        </Alert>
      ))}
    </div>
  );
}
