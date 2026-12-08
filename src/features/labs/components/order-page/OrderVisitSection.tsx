import { useEffect, useState } from "react";
import { FlaskConical } from "lucide-react";

import { usePatientOpenVisit } from "@/features/patients/hooks/usePatients";
import type { Patient } from "@/features/patients/schemas/patientSchema";
import { useVisit } from "@/features/visits/hooks/useVisits";
import { Button } from "@/shared/components/ui/button";
import { PatientPicker } from "@/shared/components/ui/patient-picker";
import { Skeleton } from "@/shared/components/ui/skeleton";

/**
 * Who the tests are for: a visit passed in the URL, or a patient picked here.
 * A picked patient's open visit is used at once; without one the desk can
 * create a walk-in lab visit (no doctor, no token).
 */
export function OrderVisitSection({
  visitId,
  onVisit,
  onCreateWalkIn,
  creating,
}: {
  visitId: number | null;
  onVisit: (id: number | null) => void;
  onCreateWalkIn: (patientId: number) => void;
  creating: boolean;
}) {
  const [patient, setPatient] = useState<Patient | null>(null);
  const visit = useVisit(visitId ?? 0);
  const open = usePatientOpenVisit(visitId ? null : (patient?.id ?? null));

  useEffect(() => {
    if (!visitId && open.data) onVisit(open.data.visitId);
  }, [visitId, open.data, onVisit]);

  if (visitId) {
    if (visit.isPending) return <Skeleton className="h-16" />;
    if (visit.isError) return <p className="text-sm text-destructive">{visit.error.message}</p>;
    const v = visit.data;
    return (
      <div className="flex flex-wrap items-center gap-3 rounded-xl border bg-card p-4 shadow-sm">
        <FlaskConical className="size-5 text-muted-foreground" />
        <div className="min-w-0 flex-1">
          <p className="font-semibold">{v.patientName}</p>
          <p className="text-sm text-muted-foreground">
            Visit #{v.id} · {v.status}
            {v.doctorName ? ` · ${v.doctorName}` : " · walk-in lab"}
          </p>
        </div>
        <Button
          type="button"
          size="sm"
          variant="outline"
          onClick={() => {
            setPatient(null);
            onVisit(null);
          }}
        >
          Change patient
        </Button>
        {v.status !== "open" && (
          <p className="w-full text-sm text-destructive">This visit is {v.status}; tests can only be added to an open visit.</p>
        )}
      </div>
    );
  }

  return (
    <div className="space-y-3 rounded-xl border bg-card p-4 shadow-sm">
      <PatientPicker value={patient} onChange={setPatient} />
      {patient && open.isPending && <Skeleton className="h-9 w-56" />}
      {patient && open.isSuccess && open.data === null && (
        <div className="flex flex-wrap items-center gap-3 rounded-md bg-muted p-3 text-sm">
          <span className="flex-1">{patient.name} has no open visit today.</span>
          <Button type="button" size="sm" disabled={creating} onClick={() => onCreateWalkIn(patient.id)}>
            {creating ? "Creating…" : "Create walk-in lab visit"}
          </Button>
        </div>
      )}
    </div>
  );
}
