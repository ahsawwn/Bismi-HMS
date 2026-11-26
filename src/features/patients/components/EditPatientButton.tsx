import { useState } from "react";
import { Pencil } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import type { Patient } from "../schemas/patientSchema";
import { EditPatientDialog } from "./EditPatientDialog";

export function EditPatientButton({ patient }: { patient: Patient }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button size="sm" variant="outline" onClick={() => setOpen(true)}>
        <Pencil /> Edit profile
      </Button>
      {open && <EditPatientDialog patient={patient} onOpenChange={() => setOpen(false)} />}
    </>
  );
}
