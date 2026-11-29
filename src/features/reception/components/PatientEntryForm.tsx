import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { useOnDutyDoctors } from "@/features/doctors/hooks/useDoctors";
import type { Patient } from "@/features/patients/schemas/patientSchema";
import { useActiveShift } from "@/features/shifts/hooks/useShifts";
import type { ReceptionVisitResult } from "@/features/reception/schemas/receptionSchema";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { PatientPicker } from "@/shared/components/ui/patient-picker";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useCreateReceptionVisit } from "../hooks/useReception";
import {
  newReceptionVisitInputSchema,
  type NewReceptionVisitInput,
} from "../schemas/receptionSchema";

const defaults: NewReceptionVisitInput = { patientId: 0, doctorId: 0, notes: null };

interface PatientEntryFormProps {
  onSuccess: (result: ReceptionVisitResult) => void;
  onCancel: () => void;
}

export function PatientEntryForm({ onSuccess, onCancel }: PatientEntryFormProps) {
  const [patient, setPatient] = useState<Patient | null>(null);
  const activeShift = useActiveShift();
  const doctors = useOnDutyDoctors();
  const createVisit = useCreateReceptionVisit();
  const form = useForm<NewReceptionVisitInput>({
    resolver: zodResolver(newReceptionVisitInputSchema),
    defaultValues: defaults,
  });
  const { control, formState, register, setValue } = form;

  const availableDoctors = doctors.data ?? [];
  const submitDisabled = createVisit.isPending || !activeShift.data || availableDoctors.length === 0;

  const onSubmit = form.handleSubmit((values) => {
    if (!activeShift.data) {
      toast.error("Open a shift before registering a patient");
      return;
    }
    createVisit.mutate(
      { ...values, doctorId: Number(values.doctorId) },
      {
        onSuccess: (result) => {
          toast.success(`${result.token.tokenLabel} issued for ${result.visit.patientName}`);
          onSuccess(result);
        },
        onError: (error) => toast.error(error.message),
      },
    );
  });

  return (
    <form onSubmit={onSubmit} className="space-y-4">
      <div className="space-y-1.5">
        <Label>Patient</Label>
        <PatientPicker
          value={patient}
          onChange={(selected) => {
            setPatient(selected);
            setValue("patientId", selected?.id ?? 0, { shouldValidate: true });
          }}
        />
        {formState.errors.patientId && (
          <p role="alert" className="mt-1.5 text-sm text-destructive">
            Select or register a patient first
          </p>
        )}
      </div>

      <div className="space-y-1.5">
        <Label htmlFor="reception-doctor">Doctor</Label>
        <Controller
          control={control}
          name="doctorId"
          render={({ field }) => (
            <Select
              value={field.value ? String(field.value) : ""}
              onValueChange={(value) => field.onChange(Number(value))}
            >
              <SelectTrigger id="reception-doctor" className="w-full">
                <SelectValue placeholder="Select an on-duty doctor" />
              </SelectTrigger>
              <SelectContent>
                {availableDoctors.map((doctor) => (
                  <SelectItem key={doctor.id} value={String(doctor.id)}>
                    {doctor.name}
                    {doctor.specialty ? ` · ${doctor.specialty}` : ""}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        />
        {formState.errors.doctorId && (
          <p role="alert" className="mt-1.5 text-sm text-destructive">
            Choose a doctor
          </p>
        )}
        {!doctors.isPending && availableDoctors.length === 0 && (
          <p className="text-xs text-muted-foreground">
            No doctor is on duty. Ask a doctor to switch on duty before registering patients.
          </p>
        )}
      </div>

      <div className="space-y-1.5">
        <Label htmlFor="reception-notes">Reception notes (optional)</Label>
        <Input
          id="reception-notes"
          placeholder="e.g. Walk-in, referred by clinic"
          {...register("notes", { setValueAs: (value) => (value === "" || value === null || value === undefined ? null : String(value)) })}
        />
      </div>

      <div className="flex justify-end gap-2 pt-1">
        <Button type="button" variant="outline" onClick={onCancel}>
          Cancel
        </Button>
        <Button type="submit" loading={createVisit.isPending} disabled={submitDisabled}>
          {createVisit.isPending ? "Registering…" : "Register & issue token"}
        </Button>
      </div>
    </form>
  );
}
