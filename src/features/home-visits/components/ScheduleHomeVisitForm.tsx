import { useEffect, useState, type FormEvent } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { NewPatientSection } from "@/features/patients/components/registration/NewPatientSection";
import { PatientCard } from "@/features/patients/components/registration/PatientCard";
import { PatientSearch } from "@/features/patients/components/registration/PatientSearch";
import { usePatientRegistration } from "@/features/patients/hooks/usePatientRegistration";
import type { Patient } from "@/features/patients/schemas/patientSchema";
import { useActiveShift } from "@/features/shifts/hooks/useShifts";
import { Button } from "@/shared/components/ui/button";
import { DialogBody, DialogFooter } from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { useHomeVisitDefaults, useScheduleHomeVisit } from "../hooks/useHomeVisits";
import { homeVisitFormSchema, type HomeVisitFormValues, type ScheduleHomeVisitResult } from "../schemas/homeVisitSchema";
import { HomeVisitFields } from "./HomeVisitFields";

interface ScheduleHomeVisitFormProps {
  onSuccess: (result: ScheduleHomeVisitResult) => void;
  onDirtyChange: (dirty: boolean) => void;
  onCancel: () => void;
}

/** One screen: find or create the patient, then the home-visit fields. */
export function ScheduleHomeVisitForm({ onSuccess, onDirtyChange, onCancel }: ScheduleHomeVisitFormProps) {
  const [patient, setPatient] = useState<Patient | null>(null);
  const registration = usePatientRegistration();
  const activeShift = useActiveShift();
  const defaults = useHomeVisitDefaults();
  const schedule = useScheduleHomeVisit();
  const form = useForm<HomeVisitFormValues>({
    resolver: zodResolver(homeVisitFormSchema),
    defaultValues: {
      doctorId: null,
      nurseStaffId: null,
      address: "",
      scheduledDate: tomorrowIso(),
      scheduledTime: "10:00",
      chargePaise: 0,
      notes: null,
    },
  });

  // Pre-fill the charge from Settings → Hospital once it loads, but only
  // while the field is still untouched — never overwrite what reception typed.
  useEffect(() => {
    if (defaults.data && !form.formState.dirtyFields.chargePaise) {
      form.setValue("chargePaise", defaults.data.defaultChargePaise);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [defaults.data]);

  const creating = !patient && registration.creating;
  const dirty = creating && registration.form.formState.isDirty;
  useEffect(() => onDirtyChange(dirty), [dirty, onDirtyChange]);
  const disabled = schedule.isPending || !activeShift.data || (creating && registration.guard.blocked);

  const save = (visit: HomeVisitFormValues, newPatient: ReturnType<typeof registration.toInput> | null) =>
    schedule.mutate(
      {
        patientId: patient?.id ?? null,
        newPatient,
        doctorId: visit.doctorId,
        nurseStaffId: visit.nurseStaffId,
        address: visit.address.trim(),
        scheduledAt: `${visit.scheduledDate} ${visit.scheduledTime}:00`,
        chargePaise: visit.chargePaise,
        notes: visit.notes,
      },
      {
        onSuccess: (result) => {
          toast.success(`Home visit scheduled for ${result.patientName}`);
          onSuccess(result);
        },
        onError: (error) => toast.error(error.message),
      },
    );

  async function onSubmit(event: FormEvent) {
    event.preventDefault();
    if (patient) {
      await form.handleSubmit((visit) => save(visit, null))();
    } else if (creating) {
      const visitOk = await form.trigger();
      await registration.form.handleSubmit((values) => {
        if (visitOk) save(form.getValues(), registration.toInput(values));
      })();
    } else {
      toast.error("Search for a patient or create a new one first");
    }
  }

  return (
    <form onSubmit={(event) => void onSubmit(event)} noValidate>
      <DialogBody>
        <FormErrorBanner mutation={schedule} />
        {patient ? (
          <PatientCard patient={patient}>
            <Button type="button" size="sm" variant="outline" onClick={() => setPatient(null)}>
              Change
            </Button>
          </PatientCard>
        ) : (
          <PatientSearch registration={registration} onSelect={setPatient} />
        )}
        {creating && <NewPatientSection registration={registration} onUse={setPatient} />}
        <HomeVisitFields form={form} />
      </DialogBody>
      <DialogFooter>
        <Button type="button" variant="outline" onClick={onCancel}>
          Cancel
        </Button>
        <Button type="submit" loading={schedule.isPending} disabled={disabled}>
          Schedule home visit
        </Button>
      </DialogFooter>
    </form>
  );
}

function tomorrowIso(): string {
  const date = new Date();
  date.setDate(date.getDate() + 1);
  return date.toISOString().slice(0, 10);
}
