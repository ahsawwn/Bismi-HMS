import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { usePatientRegistration } from "../../hooks/usePatientRegistration";
import { useCreatePatient } from "../../hooks/usePatients";
import type { Patient } from "../../schemas/patientSchema";
import { NewPatientSection } from "./NewPatientSection";
import { PatientSearch } from "./PatientSearch";

/** Finds or registers a patient without a visit (patient list, admissions). */
export function RegisterPatientDialog({
  onSelect,
  onClose,
}: {
  onSelect: (patient: Patient) => void;
  onClose: () => void;
}) {
  const registration = usePatientRegistration();
  const create = useCreatePatient();
  const { form, guard, creating } = registration;
  const close = useGuardedClose(creating && form.formState.isDirty, onClose);

  const submit = form.handleSubmit((values) =>
    create.mutate(registration.toInput(values), {
      onSuccess: (patient) => {
        toast.success(`${patient.name} registered`);
        onSelect(patient);
      },
      onError: (error) => toast.error(error.message),
    }),
  );

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && close.requestClose()}>
        <DialogContent className="sm:top-8 sm:translate-y-0" {...close.contentProps}>
          <DialogHeader>
            <DialogTitle>Find or register a patient</DialogTitle>
            <DialogDescription>
              Search first. The form opens by itself when nobody matches.
            </DialogDescription>
          </DialogHeader>
          <form
            onSubmit={(event) => {
              // React bubbles submits through portals to a form around the dialog.
              event.stopPropagation();
              void submit(event);
            }}
          >
            <DialogBody>
              <FormErrorBanner mutation={create} />
              <PatientSearch registration={registration} onSelect={onSelect} />
              {creating && <NewPatientSection registration={registration} onUse={onSelect} />}
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={close.requestClose}>
                Close
              </Button>
              {creating && (
                <Button type="submit" loading={create.isPending} disabled={guard.blocked}>
                  Create patient
                </Button>
              )}
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {close.confirm}
    </>
  );
}
