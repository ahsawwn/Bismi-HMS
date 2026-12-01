import { Controller, useFormContext } from "react-hook-form";

import { Input } from "@/shared/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Textarea } from "@/shared/components/ui/textarea";
import type { PatientFormValues } from "../../schemas/patientFormSchema";
import { BLOOD_GROUPS } from "../../schemas/patientSchema";
import { Field } from "./Field";

/** The rest of the record; not asked at registration, to keep it fast. */
export function MedicalFields() {
  const { control, register, formState } = useFormContext<PatientFormValues>();
  const { errors } = formState;
  return (
    <>
      <div className="grid gap-4 sm:grid-cols-2">
        <Field label="Alternate phone" htmlFor="patient-alt-phone" error={errors.altPhone?.message}>
          <Input id="patient-alt-phone" inputMode="tel" maxLength={20} {...register("altPhone")} />
        </Field>
        <Field label="Blood group" htmlFor="patient-blood">
          <Controller
            control={control}
            name="bloodGroup"
            render={({ field }) => (
              <Select
                value={field.value || "none"}
                onValueChange={(value) => field.onChange(value === "none" ? "" : value)}
              >
                <SelectTrigger id="patient-blood" className="w-full">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="none">Unknown</SelectItem>
                  {BLOOD_GROUPS.map((group) => (
                    <SelectItem key={group} value={group}>{group}</SelectItem>
                  ))}
                </SelectContent>
              </Select>
            )}
          />
        </Field>
        <Field label="Allergies" htmlFor="patient-allergies" error={errors.allergies?.message}>
          <Input id="patient-allergies" maxLength={500} {...register("allergies")} />
        </Field>
        <Field
          label="Chronic conditions"
          htmlFor="patient-conditions"
          error={errors.chronicConditions?.message}
        >
          <Input id="patient-conditions" maxLength={500} {...register("chronicConditions")} />
        </Field>
      </div>
      <Field label="Notes" htmlFor="patient-notes" error={errors.notes?.message}>
        <Textarea id="patient-notes" rows={2} maxLength={1000} {...register("notes")} />
      </Field>
    </>
  );
}
