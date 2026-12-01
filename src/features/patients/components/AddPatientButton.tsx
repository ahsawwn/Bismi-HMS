import { useState } from "react";
import { Plus } from "lucide-react";
import { useNavigate } from "react-router-dom";

import { hasCapability } from "@/features/auth/lib/permissions";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Button } from "@/shared/components/ui/button";
import { RegisterPatientDialog } from "./registration/RegisterPatientDialog";

/** Registers from the patient list and opens the record; desk only. */
export function AddPatientButton() {
  const [open, setOpen] = useState(false);
  const navigate = useNavigate();
  const { user } = useAuth();
  if (!hasCapability(user, "desk")) return null;
  return (
    <>
      <Button size="sm" onClick={() => setOpen(true)}>
        <Plus /> New patient
      </Button>
      {open && (
        <RegisterPatientDialog
          onClose={() => setOpen(false)}
          onSelect={(patient) => {
            setOpen(false);
            navigate(`/patients/${patient.id}`);
          }}
        />
      )}
    </>
  );
}
