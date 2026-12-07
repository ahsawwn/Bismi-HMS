import { Fragment, type ReactNode } from "react";
import { Controller, type UseFormReturn } from "react-hook-form";

import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import type { SaveConsultationInput } from "../schemas/consultationSchema";
import { FollowUpField } from "./FollowUpField";
import { FormMessage } from "@/shared/components/ui/form";

const emptyToNull = (value: unknown) =>
  value === "" || value === null || value === undefined ? null : String(value);

const TEXT_FIELDS = [
  { name: "chiefComplaints", label: "Chief complaints (doctor)", hint: "In the patient's words, as told to you." },
  { name: "examinationNotes", label: "Examination notes" },
  { name: "diagnosis", label: "Diagnosis" },
  { name: "advice", label: "Advice" },
] as const;

export function ConsultationFields({
  form,
  disabled,
  beforeDiagnosis,
}: {
  form: UseFormReturn<SaveConsultationInput>;
  disabled: boolean;
  /** Specialty block (Obstetric / Gynec) placed between examination and diagnosis. */
  beforeDiagnosis?: ReactNode;
}) {
  return (
    <fieldset className="space-y-4" disabled={disabled}>
      {TEXT_FIELDS.map((field) => (
        <Fragment key={field.name}>
        {field.name === "diagnosis" && beforeDiagnosis}
        <div className="flex flex-col gap-1.5">
          <Label htmlFor={`consultation-${field.name}`}>{field.label}</Label>
          {"hint" in field && <p className="text-xs text-muted-foreground">{field.hint}</p>}
          <Textarea
            id={`consultation-${field.name}`}
            rows={2}
            {...form.register(field.name, { setValueAs: emptyToNull })}
          />
          {form.formState.errors[field.name] && (
            <FormMessage>
              {form.formState.errors[field.name]?.message}
            </FormMessage>
          )}
        </div>
        </Fragment>
      ))}
      <Controller
        control={form.control}
        name="followUpOn"
        render={({ field, fieldState }) => (
          <FollowUpField
            id="consultation-follow-up"
            value={field.value}
            onChange={(value) => field.onChange(value)}
            disabled={disabled}
            error={fieldState.error?.message}
          />
        )}
      />
    </fieldset>
  );
}
