import { useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { FormProvider, useForm } from "react-hook-form";
import { toast } from "sonner";

import { hasCapability } from "@/features/auth/lib/permissions";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useIdentityGuard } from "../hooks/useIdentityGuard";
import { useUpdatePatient } from "../hooks/usePatients";
import {
  editPatientFormSchema,
  fieldsFromForm,
  formFromPatient,
  type PatientFormValues,
} from "../schemas/patientFormSchema";
import type { Patient } from "../schemas/patientSchema";
import { EditCnicFields } from "./registration/EditCnicFields";
import { IdentityNotice } from "./registration/IdentityNotice";
import { MedicalFields } from "./registration/MedicalFields";
import { PersonFields } from "./registration/PersonFields";

/** The registration form on an existing patient. Renames are audited. */
export function EditPatientDialog({
  patient,
  onOpenChange,
}: {
  patient: Patient;
  onOpenChange: () => void;
}) {
  const { user } = useAuth();
  const isAdmin = hasCapability(user, "admin");
  // An empty CNIC may be filled in by the desk; changing one is an admin act.
  const [changingCnic, setChangingCnic] = useState(patient.cnic === null);
  const updatePatient = useUpdatePatient();
  const form = useForm<PatientFormValues>({
    resolver: zodResolver(editPatientFormSchema(patient)),
    defaultValues: formFromPatient(patient),
  });
  const cnic = form.watch("cnic");
  const phone = form.watch("phone");
  // Only what changed is checked, so an already shared phone asks nothing.
  const guard = useIdentityGuard(
    cnic === (patient.cnic ?? "") ? "" : cnic,
    phone === (patient.phone ?? "") ? "" : phone,
    patient.id,
  );
  const close = useGuardedClose(form.formState.isDirty, onOpenChange);

  const onSubmit = form.handleSubmit((values) =>
    updatePatient.mutate(
      {
        id: patient.id,
        input: {
          ...fieldsFromForm(values, false),
          allowSharedPhone: guard.allowSharedPhone,
          cnicChangeReason: values.cnicChangeReason.trim() || null,
        },
      },
      {
        onSuccess: () => {
          toast.success("Patient updated");
          onOpenChange();
        },
        onError: (error) => toast.error(error.message),
      },
    ),
  );

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && close.requestClose()}>
        <DialogContent {...close.contentProps}>
          <DialogHeader>
            <DialogTitle>Edit patient</DialogTitle>
            <DialogDescription>
              #{patient.id}. Changing the name or CNIC is recorded in the audit log.
            </DialogDescription>
          </DialogHeader>
          <FormProvider {...form}>
            <form onSubmit={onSubmit} noValidate>
              <DialogBody>
                <FormErrorBanner mutation={updatePatient} />
                <EditCnicFields
                  patient={patient}
                  editable={changingCnic}
                  onChange={isAdmin ? () => setChangingCnic(true) : undefined}
                />
                <PersonFields isNew={false} />
                <MedicalFields />
                <IdentityNotice guard={guard} />
              </DialogBody>
              <DialogFooter>
                <Button type="button" variant="outline" onClick={close.requestClose}>
                  Cancel
                </Button>
                <Button type="submit" loading={updatePatient.isPending} disabled={guard.blocked}>
                  Save changes
                </Button>
              </DialogFooter>
            </form>
          </FormProvider>
        </DialogContent>
      </Dialog>
      {close.confirm}
    </>
  );
}
