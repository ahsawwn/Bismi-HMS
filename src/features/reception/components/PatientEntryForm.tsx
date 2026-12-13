import { useEffect, useState, type FormEvent } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { useOnDutyDoctors } from "@/features/doctors/hooks/useDoctors";
import { NewPatientSection } from "@/features/patients/components/registration/NewPatientSection";
import { PatientCard } from "@/features/patients/components/registration/PatientCard";
import { PatientSearch } from "@/features/patients/components/registration/PatientSearch";
import { usePatientRegistration } from "@/features/patients/hooks/usePatientRegistration";
import { usePatientOpenVisit } from "@/features/patients/hooks/usePatients";
import type { Patient } from "@/features/patients/schemas/patientSchema";
import { useActiveShift } from "@/features/shifts/hooks/useShifts";
import { Button } from "@/shared/components/ui/button";
import { DialogBody, DialogFooter } from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { useCreateReceptionVisit } from "../hooks/useReception";
import {
  visitFormSchema,
  type ReceptionVisitResult,
  type VisitFormValues,
} from "../schemas/receptionSchema";
import { OpenVisitNotice } from "./OpenVisitNotice";
import { VisitFields } from "./VisitFields";

interface PatientEntryFormProps {
  /** Already chosen, e.g. from the patient's own page. */
  patient?: Patient;
  onSuccess: (result: ReceptionVisitResult) => void;
  /** The create form holds typing that closing would lose. */
  onDirtyChange: (dirty: boolean) => void;
  onCancel: () => void;
  /** Closes without asking, when the desk goes to another page. */
  onLeave: () => void;
}

/** One screen: find or create the patient, choose the doctor, issue the token. */
export function PatientEntryForm({
  patient: preset, onSuccess, onDirtyChange, onCancel, onLeave,
}: PatientEntryFormProps) {
  const [patient, setPatient] = useState<Patient | null>(preset ?? null);
  // The patient the desk confirmed a second visit for; picking another asks again.
  const [confirmedFor, setConfirmedFor] = useState<number | null>(null);
  const registration = usePatientRegistration();
  const activeShift = useActiveShift();
  const doctors = useOnDutyDoctors();
  const openVisit = usePatientOpenVisit(patient?.id ?? null);
  const createVisit = useCreateReceptionVisit();
  const visitForm = useForm<VisitFormValues>({
    resolver: zodResolver(visitFormSchema),
    defaultValues: { doctorId: 0, notes: null, homeVisit: false, homeVisitNurseStaffId: null },
  });

  const creating = !patient && registration.creating;
  const dirty = creating && registration.form.formState.isDirty;
  useEffect(() => onDirtyChange(dirty), [dirty, onDirtyChange]);
  const confirmed = patient !== null && confirmedFor === patient.id;
  const mustAnswer = patient !== null && Boolean(openVisit.data) && !confirmed;
  const disabled =
    createVisit.isPending ||
    !activeShift.data ||
    (doctors.data ?? []).length === 0 ||
    mustAnswer ||
    (creating && registration.guard.blocked);

  const save = (visit: VisitFormValues, newPatient: ReturnType<typeof registration.toInput> | null) =>
    createVisit.mutate(
      { ...visit, patientId: patient?.id ?? null, newPatient, allowSecondVisit: confirmed },
      {
        onSuccess: (result) => {
          toast.success(`${result.token.tokenLabel} issued for ${result.visit.patientName}`);
          onSuccess(result);
        },
        onError: (error) => {
          toast.error(error.message);
          // Someone else opened the visit meanwhile: show the question.
          void openVisit.refetch();
        },
      },
    );

  async function onSubmit(event: FormEvent) {
    event.preventDefault();
    if (patient) {
      await visitForm.handleSubmit((visit) => save(visit, null))();
    } else if (creating) {
      // Both halves show their errors at once.
      const doctorOk = await visitForm.trigger();
      await registration.form.handleSubmit((values) => {
        if (doctorOk) save(visitForm.getValues(), registration.toInput(values));
      })();
    } else {
      toast.error("Search for a patient or create a new one first");
    }
  }

  return (
    <form onSubmit={(event) => void onSubmit(event)} noValidate>
      <DialogBody>
        <FormErrorBanner mutation={createVisit} />
        {patient ? (
          <PatientCard patient={patient}>
            <Button type="button" size="sm" variant="outline" onClick={() => setPatient(null)}>
              Change
            </Button>
          </PatientCard>
        ) : (
          <PatientSearch registration={registration} onSelect={setPatient} />
        )}
        {patient && openVisit.data && (
          <OpenVisitNotice
            visit={openVisit.data}
            confirmed={confirmed}
            onCreateAnother={() => setConfirmedFor(patient.id)}
            onLeave={onLeave}
          />
        )}
        {creating && <NewPatientSection registration={registration} onUse={setPatient} />}
        <VisitFields form={visitForm} />
      </DialogBody>
      <DialogFooter>
        <Button type="button" variant="outline" onClick={onCancel}>
          Cancel
        </Button>
        <Button type="submit" loading={createVisit.isPending} disabled={disabled}>
          {creating ? "Create & Register Visit" : "Register & issue token"}
        </Button>
      </DialogFooter>
    </form>
  );
}
