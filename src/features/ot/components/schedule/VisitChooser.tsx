import { useState } from "react";

import { usePatientHistory } from "@/features/patients/hooks/usePatients";
import type { Patient } from "@/features/patients/schemas/patientSchema";
import { Label } from "@/shared/components/ui/label";
import { PatientPicker } from "@/shared/components/ui/patient-picker";
import { IdSelect } from "./IdSelect";

/** Booking from the OT page: pick the patient, then one of their open visits. */
export function VisitChooser({ visitId, onChange }: { visitId: number | null; onChange: (id: number | null) => void }) {
  const [patient, setPatient] = useState<Patient | null>(null);
  const history = usePatientHistory(patient?.id ?? 0);
  const open = (history.data?.visits ?? []).filter((visit) => visit.status === "open");

  return (
    <div className="grid gap-3 rounded-md border p-3">
      <PatientPicker value={patient} onChange={(next) => { setPatient(next); onChange(null); }} />
      {patient && history.data && open.length === 0 && (
        <p className="text-sm text-destructive">This patient has no open visit. Create a visit at the front desk first.</p>
      )}
      {open.length > 0 && (
        <div className="grid gap-1.5">
          <Label htmlFor="ot-visit">Visit</Label>
          <IdSelect id="ot-visit" value={visitId} onChange={onChange}
            options={open.map((visit) => ({
              id: visit.id,
              label: `${visit.businessDate} · ${visit.tokenLabel ?? "no token"} · ${visit.doctorName ?? "no doctor"}`,
            }))} />
        </div>
      )}
    </div>
  );
}
