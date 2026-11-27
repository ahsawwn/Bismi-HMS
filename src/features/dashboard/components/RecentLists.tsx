import { useNavigate } from "react-router-dom";
import { format } from "date-fns";

import { Badge } from "@/shared/components/ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { formatMoney } from "@/shared/lib/utils";
import type { DashboardSummary } from "../schemas/dashboardSchema";

export function DoctorLeaderboard({ summary }: { summary: DashboardSummary }) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>Top doctors · this week</CardTitle>
        <CardDescription>Ranked by revenue from non-cancelled visits.</CardDescription>
      </CardHeader>
      <CardContent className="space-y-3">
        {summary.topDoctorsThisWeek.length === 0 ? (
          <p className="py-6 text-center text-sm text-muted-foreground">No doctor visits this week.</p>
        ) : (
          summary.topDoctorsThisWeek.map((doctor, index) => (
            <div key={doctor.doctorName} className="flex items-center gap-3 text-sm">
              <span className="flex size-6 shrink-0 items-center justify-center rounded-full bg-muted text-xs font-medium">
                {index + 1}
              </span>
              <span className="min-w-0 truncate font-medium">{doctor.doctorName}</span>
              <span className="text-xs text-muted-foreground">{doctor.visits} visits</span>
              <span className="ml-auto shrink-0 font-medium tabular-nums">
                {formatMoney(doctor.revenuePaise)}
              </span>
            </div>
          ))
        )}
      </CardContent>
    </Card>
  );
}

export function RecentVisits({ summary }: { summary: DashboardSummary }) {
  const navigate = useNavigate();

  return (
    <Card>
      <CardHeader>
        <CardTitle>Recent visits</CardTitle>
        <CardDescription>The five most recently recorded patients.</CardDescription>
      </CardHeader>
      <CardContent className="space-y-2">
        {summary.recentVisits.length === 0 ? (
          <p className="py-6 text-center text-sm text-muted-foreground">No visits recorded yet.</p>
        ) : (
          summary.recentVisits.map((visit) => (
            <button
              key={visit.id}
              type="button"
              className="flex w-full items-center gap-3 rounded-md border p-3 text-left text-sm transition-colors hover:bg-muted"
              onClick={() => navigate(`/visits/${visit.id}`)}
            >
              <span className="min-w-0 flex-1 truncate font-medium">{visit.patientName}</span>
              <span className="hidden text-xs text-muted-foreground sm:inline">
                {format(new Date(visit.createdAt), "dd MMM, h:mm a")}
              </span>
              <Badge variant={visit.status === "open" ? "default" : "secondary"} className="capitalize">
                {visit.status}
              </Badge>
              <span className="font-medium tabular-nums">{formatMoney(visit.totalPaise ?? 0)}</span>
            </button>
          ))
        )}
      </CardContent>
    </Card>
  );
}
