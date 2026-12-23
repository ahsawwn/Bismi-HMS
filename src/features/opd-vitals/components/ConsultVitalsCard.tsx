import { useState } from "react";
import { format } from "date-fns";
import { Activity, BellRing, Stethoscope } from "lucide-react";

import { useCreateTask } from "@/features/tasks/hooks/useTasks";
import { emptyTaskForm } from "@/features/tasks/schemas/taskForms";
import { parseUtc } from "@/features/nursing/schemas/nursingSchema";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";
import { useVisitVitals, useVitalsThresholds } from "../hooks/useVisitVitals";
import { vitalsBadges } from "../lib/vitalsBadges";
import type { VisitVitals } from "../schemas/opdVitalsSchema";
import { RecordVitalsDialog } from "./RecordVitalsDialog";

function trim(value: number): string {
  return Number.isInteger(value) ? String(value) : value.toFixed(1);
}

function readings(v: VisitVitals): string[] {
  return [
    v.bpSystolic != null && v.bpDiastolic != null ? `BP ${v.bpSystolic}/${v.bpDiastolic}` : null,
    v.pulseBpm != null ? `Pulse ${v.pulseBpm}` : null,
    v.temperatureC != null ? `Temp ${trim((v.temperatureC * 9) / 5 + 32)} °F` : null,
    v.spo2 != null ? `SpO₂ ${v.spo2}%` : null,
    v.respiratoryRate != null ? `RR ${v.respiratoryRate}` : null,
    v.bloodSugarMgdl != null ? `BSR ${v.bloodSugarMgdl} mg/dL` : null,
    v.weightKg != null ? `Wt ${trim(v.weightKg)} kg` : null,
    v.heightCm != null ? `Ht ${trim(v.heightCm)} cm` : null,
    v.painScore != null ? `Pain ${v.painScore}/10` : null,
  ].filter((part): part is string => part !== null);
}

/** Read-only vitals a nurse took for this visit, plus a one-tap task to all nurses. */
export function ConsultVitalsCard({
  visitId,
  patientName,
  tokenLabel,
}: {
  visitId: number;
  patientName: string;
  tokenLabel?: string | null;
}) {
  const vitals = useVisitVitals(visitId);
  const thresholds = useVitalsThresholds();
  const callNurse = useCreateTask();
  const [recording, setRecording] = useState(false);
  if (vitals.isPending) return <Skeleton className="h-12 w-full" />;
  const latest = vitals.data?.[0];
  const badges = latest && thresholds.data ? vitalsBadges(latest, thresholds.data) : [];
  const critical = badges.some((badge) => badge.critical);
  const abnormal = badges.length > 0;

  const sendTask = () =>
    callNurse.mutate({
      ...emptyTaskForm,
      title: `Vitals needed · ${patientName} · ${tokenLabel ?? `Visit #${visitId}`}`,
      targetType: "role",
      targetRole: "nurse",
      targetVisitId: visitId,
      expiresInMinutes: 120,
    });

  return (
    <>
      <div
        className={cn(
          "flex flex-wrap items-start gap-3 rounded-xl border p-4 text-sm",
          critical && "border-red-400 bg-red-50 dark:border-red-900 dark:bg-red-950/30",
          !critical && abnormal && "border-amber-400 bg-amber-50 dark:border-amber-900 dark:bg-amber-950/30",
        )}
      >
        <Activity className="mt-0.5 size-4 text-muted-foreground" aria-hidden />
        <div className="min-w-0 flex-1 space-y-1">
          {latest ? (
            <>
              <ul className="flex flex-wrap gap-2">
                {readings(latest).map((reading) => (
                  <li key={reading} className="tabular rounded-md border bg-card px-2.5 py-1 font-medium">{reading}</li>
                ))}
              </ul>
              {badges.length > 0 && (
                <div className="flex flex-wrap gap-1">
                  {badges.map((badge) => (
                    <Badge
                      key={badge.label}
                      variant="outline"
                      className={
                        badge.critical
                          ? "border-red-400 text-red-700 dark:border-red-800 dark:text-red-400"
                          : "border-amber-400 text-amber-700 dark:border-amber-800 dark:text-amber-400"
                      }
                    >
                      {badge.label}
                    </Badge>
                  ))}
                </div>
              )}
              <p className="text-xs text-muted-foreground">
                Recorded by {latest.recordedByName} at {format(parseUtc(latest.recordedAt), "h:mm a")}
              </p>
            </>
          ) : (
            <p className="text-amber-700 dark:text-amber-400">
              {vitals.isError
                ? vitals.error.message
                : "No vitals recorded for this visit — ask the nurse or record them yourself."}
            </p>
          )}
        </div>
        <div className="flex flex-wrap gap-2">
          <Button type="button" size="sm" variant="outline" disabled={callNurse.isPending} onClick={sendTask}>
            <BellRing aria-hidden />
            {latest ? "Request vitals" : "Call Nurse for Vitals"}
          </Button>
          <Button type="button" size="sm" variant="outline" onClick={() => setRecording(true)}>
            <Stethoscope aria-hidden />
            {latest ? "Edit" : "Record vitals"}
          </Button>
        </div>
      </div>
      <RecordVitalsDialog visitId={visitId} open={recording} onOpenChange={setRecording} />
    </>
  );
}
