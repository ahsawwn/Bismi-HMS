import { Controller, useFormContext } from "react-hook-form";

import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { formatCnic } from "../../lib/identity";
import { WALK_IN_REASONS, type PatientFormValues } from "../../schemas/patientFormSchema";
import { Field } from "./Field";

/** CNIC first, or a walk-in with the reason there is none. */
export function CnicFields() {
  const { control, register, setValue, watch, formState } = useFormContext<PatientFormValues>();
  const { errors } = formState;
  const noCnic = watch("noCnic");
  const typed = watch("cnic").replace(/\D/g, "").length;

  return (
    <div className="space-y-2">
      <Field label="CNIC" htmlFor="patient-cnic" required={!noCnic} error={errors.cnic?.message}>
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
              disabled={noCnic}
              aria-invalid={Boolean(errors.cnic)}
              onChange={(event) => field.onChange(formatCnic(event.target.value))}
            />
          )}
        />
        {!noCnic && !errors.cnic && typed > 0 && typed < 13 && (
          <p className="text-xs text-muted-foreground">{typed} of 13 digits</p>
        )}
      </Field>
      <div className="flex items-center gap-2">
        <Controller
          control={control}
          name="noCnic"
          render={({ field }) => (
            <Checkbox
              id="patient-no-cnic"
              checked={field.value}
              onCheckedChange={(checked) => {
                field.onChange(checked === true);
                setValue("cnic", "", { shouldDirty: true });
                setValue("cnicReason", "");
              }}
            />
          )}
        />
        <Label htmlFor="patient-no-cnic">No CNIC (walk-in)</Label>
      </div>
      {noCnic && (
        <Field label="Reason" htmlFor="patient-cnic-reason" required error={errors.cnicReason?.message}>
          <Input
            id="patient-cnic-reason"
            maxLength={200}
            placeholder="Why is there no CNIC?"
            aria-invalid={Boolean(errors.cnicReason)}
            {...register("cnicReason")}
          />
          <div className="flex flex-wrap gap-1.5">
            {WALK_IN_REASONS.map((reason) => (
              <Button
                key={reason}
                type="button"
                size="sm"
                variant="outline"
                className="h-7 px-2 text-xs"
                onClick={() =>
                  setValue("cnicReason", reason, { shouldDirty: true, shouldValidate: true })
                }
              >
                {reason}
              </Button>
            ))}
          </div>
        </Field>
      )}
    </div>
  );
}
