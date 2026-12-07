import { useState } from "react";
import { Plus, Scissors } from "lucide-react";
import { Link } from "react-router-dom";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { useOtSettings, useSurgeries } from "../hooks/useOt";
import { useOtAccess } from "../hooks/useOtAccess";
import { drName, timeRange } from "../lib/ot";
import { ScheduleSurgeryDialog } from "./ScheduleSurgeryDialog";
import { SurgeryStatusBadge } from "./SurgeryStatusBadge";

/** Visit detail "Surgery": this visit's surgeries and, for an open visit, booking one. */
export function VisitSurgeryCard({ visitId, open }: { visitId: number; open: boolean }) {
  const access = useOtAccess();
  const settings = useOtSettings();
  const surgeries = useSurgeries({ visitId });
  const [booking, setBooking] = useState(false);
  const list = surgeries.data ?? [];
  const canBook = access.canSchedule && open && settings.data?.enabled !== false;
  if (list.length === 0 && !canBook) return null;

  return (
    <Card>
      <CardHeader className="flex flex-row items-center justify-between gap-2 space-y-0">
        <CardTitle className="flex items-center gap-2 text-base"><Scissors className="size-4" /> Surgery</CardTitle>
        {canBook && <Button size="sm" variant="outline" onClick={() => setBooking(true)}><Plus /> Schedule surgery</Button>}
      </CardHeader>
      <CardContent>
        {surgeries.isError && <p className="text-sm text-destructive">{surgeries.error.message}</p>}
        {list.length === 0 ? (
          <p className="text-sm text-muted-foreground">No surgery booked on this visit.</p>
        ) : (
          <ul className="space-y-2">
            {list.map((surgery) => (
              <li key={surgery.id} className="flex flex-wrap items-center justify-between gap-2 text-sm">
                <Link to={`/ot/surgery/${surgery.id}`} className="hover:underline">
                  {surgery.procedureName} · {surgery.scheduledDate} {timeRange(surgery)} · {surgery.otRoomName} · {drName(surgery.primarySurgeonName)}
                </Link>
                <SurgeryStatusBadge surgery={surgery} />
              </li>
            ))}
          </ul>
        )}
      </CardContent>
      {booking && <ScheduleSurgeryDialog visitId={visitId} onClose={() => setBooking(false)} />}
    </Card>
  );
}
