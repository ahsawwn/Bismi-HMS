import { FormProvider } from "react-hook-form";

import { Button } from "@/shared/components/ui/button";
import type { PatientRegistration } from "../../hooks/usePatientRegistration";
import type { Patient } from "../../schemas/patientSchema";
import { CnicFields } from "./CnicFields";
import { IdentityNotice } from "./IdentityNotice";
import { PersonFields } from "./PersonFields";

/** The create form under the search box; its submit button belongs to the parent. */
export function NewPatientSection({
  registration,
  onUse,
}: {
  registration: PatientRegistration;
  onUse: (patient: Patient) => void;
}) {
  return (
    <FormProvider {...registration.form}>
      <section className="space-y-4 rounded-lg border p-4" aria-label="Create new patient">
        <div className="flex items-center justify-between gap-2">
          <h3 className="text-sm font-semibold">Create new patient</h3>
          <Button type="button" size="sm" variant="ghost" onClick={registration.stopCreating}>
            Cancel
          </Button>
        </div>
        <CnicFields />
        <PersonFields isNew />
        <IdentityNotice guard={registration.guard} onUse={onUse} />
      </section>
    </FormProvider>
  );
}
