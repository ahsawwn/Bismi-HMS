import { format } from "date-fns";
import { Activity, BellRing } from "lucide-react";

import { useCreateTask } from "@/features/tasks/hooks/useTasks";
import { emptyTaskForm } from "@/features/tasks/schemas/taskForms";
import { parseUtc } from "@/features/nursing/schemas/nursingSchema";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useVisitVitals } from "../hooks/useVisitVitals";
import type { VisitVitals } from "../schemas/opdVitalsSchema";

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
  const callNurse = useCreateTask();
  if (vitals.isPending) return <Skeleton className="h-12 w-full" />;
  const latest = vitals.data?.[0];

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
    <div className="flex flex-wrap items-start gap-3 rounded-md border p-3 text-sm">
      <Activity className="mt-0.5 size-4 text-muted-foreground" aria-hidden />
      <div className="min-w-0 flex-1 space-y-0.5">
        {latest ? (
          <>
            <p className="tabular font-medium">{readings(latest).join(" · ")}</p>
            <p className="text-xs text-muted-foreground">
              Recorded by {latest.recordedByName} at {format(parseUtc(latest.recordedAt), "h:mm a")}
            </p>
          </>
        ) : (
          <p className="text-muted-foreground">
            {vitals.isError ? vitals.error.message : "No vitals recorded yet — you can call the nurse."}
          </p>
        )}
      </div>
      <Button type="button" size="sm" variant="outline" disabled={callNurse.isPending} onClick={sendTask}>
        <BellRing aria-hidden />
        Call Nurse for Vitals
      </Button>
    </div>
  );
}
