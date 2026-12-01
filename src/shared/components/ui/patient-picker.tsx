import { useState } from "react";
import { Search } from "lucide-react";

import { PatientCard } from "@/features/patients/components/registration/PatientCard";
import { RegisterPatientDialog } from "@/features/patients/components/registration/RegisterPatientDialog";
import type { Patient } from "@/features/patients/schemas/patientSchema";
import { Button } from "@/shared/components/ui/button";

/** Picks a patient inside another form: CNIC-first search, or register one. */
export function PatientPicker({
  value,
  onChange,
}: {
  value: Patient | null;
  onChange: (patient: Patient | null) => void;
}) {
  const [open, setOpen] = useState(false);
  return (
    <>
      {value ? (
        <PatientCard patient={value}>
          <Button type="button" size="sm" variant="outline" onClick={() => setOpen(true)}>
            Change
          </Button>
        </PatientCard>
      ) : (
        <Button
          type="button"
          variant="outline"
          className="w-full justify-start font-normal text-muted-foreground"
          onClick={() => setOpen(true)}
        >
          <Search /> Search by CNIC, phone, or name…
        </Button>
      )}
      {open && (
        <RegisterPatientDialog
          onClose={() => setOpen(false)}
          onSelect={(patient) => {
            onChange(patient);
            setOpen(false);
          }}
        />
      )}
    </>
  );
}
