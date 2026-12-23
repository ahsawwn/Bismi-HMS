import { AlertTriangle, Scissors } from "lucide-react";
import { Link } from "react-router-dom";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useOtDashboard } from "../hooks/useOt";
import type { Surgery } from "../schemas/otSchema";
import { SurgeryCard } from "./SurgeryCard";

function byRoom(surgeries: Surgery[]) {
  const rooms = new Map<string, Surgery[]>();
  for (const surgery of surgeries) rooms.set(surgery.otRoomName, [...(rooms.get(surgery.otRoomName) ?? []), surgery]);
  return [...rooms.entries()];
}

/** Today's theatre board, grouped by OT room, with the alerts that need action. */
export function OtDashboardTab() {
  const dashboard = useOtDashboard();
  if (dashboard.isPending) return (
    <div className="grid gap-4 lg:grid-cols-2">
      <Skeleton className="h-64 rounded-xl" />
      <Skeleton className="h-64 rounded-xl" />
    </div>
  );
  if (dashboard.isError) return <p className="text-sm text-destructive">{dashboard.error.message}</p>;
  const { surgeries, alerts } = dashboard.data;

  return (
    <div className="space-y-4">
      {alerts.length > 0 && (
        <Alert variant="destructive">
          <AlertTriangle />
          <AlertTitle>Needs attention</AlertTitle>
          <AlertDescription>
            <ul className="list-disc space-y-0.5 pl-4">
              {alerts.map((alert) => (
                <li key={`${alert.kind}-${alert.surgeryId}`}>
                  <Link className="underline" to={`/ot/surgery/${alert.surgeryId}`}>{alert.message}</Link>
                </li>
              ))}
            </ul>
          </AlertDescription>
        </Alert>
      )}
      {surgeries.length === 0 ? (
        <EmptyState icon={Scissors} title="No surgeries today" description="Scheduled surgeries for today appear here, grouped by OT room." />
      ) : (
        <div className="grid gap-4 lg:grid-cols-2 2xl:grid-cols-3">
          {byRoom(surgeries).map(([room, list]) => (
            <Card key={room}>
              <CardHeader><CardTitle>{room}</CardTitle></CardHeader>
              <CardContent className="space-y-3">
                {list.map((surgery) => <SurgeryCard key={surgery.id} surgery={surgery} />)}
              </CardContent>
            </Card>
          ))}
        </div>
      )}
    </div>
  );
}
