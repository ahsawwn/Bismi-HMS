import { Controller, useFormContext } from "react-hook-form";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { formatCnic } from "../../lib/identity";
import type { PatientFormValues } from "../../schemas/patientFormSchema";
import type { Patient } from "../../schemas/patientSchema";
import { Field } from "./Field";

/** Read-only identity; `onChange` is the admin's way in, with a reason. */
export function EditCnicFields({
  patient,
  editable,
  onChange,
}: {
  patient: Patient;
  editable: boolean;
  onChange?: () => void;
}) {
  const { control, register, watch, formState } = useFormContext<PatientFormValues>();
  const { errors } = formState;
  const cnic = watch("cnic");
  const changing = editable && patient.cnic !== null;

  return (
    <div className="grid gap-4 sm:grid-cols-2">
      <Field label="CNIC" htmlFor="patient-cnic" error={errors.cnic?.message}>
        <div className="flex items-center gap-2">
          <Controller
            control={control}
            name="cnic"
            render={({ field }) => (
              <Input
                {...field}
                id="patient-cnic"
                inputMode="numeric"
                autoComplete="off"
                className="tabular"
                placeholder="12345-1234567-1"
                readOnly={!editable}
                aria-readonly={!editable}
                aria-invalid={Boolean(errors.cnic)}
                onChange={(event) => field.onChange(formatCnic(event.target.value))}
              />
            )}
          />
          {!editable && onChange && (
            <Button type="button" size="sm" variant="outline" onClick={onChange}>
              Change
            </Button>
          )}
        </div>
        {!editable && !onChange && (
          <p className="text-xs text-muted-foreground">Only an admin can change a CNIC.</p>
        )}
      </Field>
      {changing && (
        <Field
          label="Reason for changing the CNIC"
          htmlFor="patient-cnic-change"
          required
          error={errors.cnicChangeReason?.message}
        >
          <Input id="patient-cnic-change" maxLength={300} {...register("cnicChangeReason")} />
        </Field>
      )}
      {editable && !cnic && (
        <Field
          label="Reason if no CNIC"
          htmlFor="patient-cnic-reason"
          error={errors.cnicReason?.message}
        >
          <Input id="patient-cnic-reason" maxLength={200} {...register("cnicReason")} />
        </Field>
      )}
    </div>
  );
}
