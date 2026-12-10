import { Controller, type UseFormReturn } from "react-hook-form";

import { useOnDutyDoctors } from "@/features/doctors/hooks/useDoctors";
import { Field } from "@/features/patients/components/registration/Field";
import { ToggleRow } from "@/features/earnings/components/CompensationSection";
import { Input } from "@/shared/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import type { VisitFormValues } from "../schemas/receptionSchema";

const emptyToNull = {
  setValueAs: (value: unknown) =>
    value === "" || value === null || value === undefined ? null : String(value),
};

/** On-duty doctor and reception notes. */
export function VisitFields({ form }: { form: UseFormReturn<VisitFormValues> }) {
  const doctors = useOnDutyDoctors();
  const available = doctors.data ?? [];
  const doctorId = form.watch("doctorId");
  const takesHomeVisits = available.some((doctor) => doctor.id === doctorId && doctor.homeVisitEnabled);
  return (
    <div className="grid gap-4 sm:grid-cols-2">
      <Field
        label="Doctor"
        htmlFor="reception-doctor"
        required
        error={form.formState.errors.doctorId && "Choose a doctor"}
      >
        <Controller
          control={form.control}
          name="doctorId"
          render={({ field }) => (
            <Select
              value={field.value ? String(field.value) : ""}
              onValueChange={(value) => {
                field.onChange(Number(value));
                form.setValue("homeVisit", false);
              }}
            >
              <SelectTrigger id="reception-doctor" className="w-full">
                <SelectValue placeholder="Select an on-duty doctor" />
              </SelectTrigger>
              <SelectContent>
                {available.map((doctor) => (
                  <SelectItem key={doctor.id} value={String(doctor.id)}>
                    {doctor.name}
                    {doctor.specialty ? ` · ${doctor.specialty}` : ""}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        />
        {!doctors.isPending && available.length === 0 && (
          <p className="text-xs text-muted-foreground">
            No doctor is on duty. Ask a doctor to switch on duty before registering patients.
          </p>
        )}
      </Field>
      <Field label="Reception notes (optional)" htmlFor="reception-notes">
        <Input
          id="reception-notes"
          maxLength={500}
          placeholder="e.g. Walk-in, referred by clinic"
          {...form.register("notes", emptyToNull)}
        />
      </Field>
      {takesHomeVisits && (
        <div className="sm:col-span-2">
          <Controller
            control={form.control}
            name="homeVisit"
            render={({ field }) => (
              <ToggleRow id="reception-home-visit" checked={field.value} onChange={field.onChange} label="Home visit"
                hint="The doctor visits the patient at home; the fee counts as home-visit earnings." />
            )}
          />
        </div>
      )}
    </div>
  );
}
