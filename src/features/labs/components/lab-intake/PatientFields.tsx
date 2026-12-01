import type { ReactNode } from "react";
import { Controller, useFormContext } from "react-hook-form";

import { formatCnic, formatMobile } from "@/features/patients/lib/identity";
import { GENDERS, WALK_IN_REASON } from "@/features/patients/schemas/patientSchema";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/components/ui/select";
import type { LabIntakeInput } from "../../schemas/labIntakeSchema";

const emptyToNull = { setValueAs: (value: unknown) => (value === "" || value === null || value === undefined ? null : String(value)) };

/** Patient identity only — no billing fields live on this form. */
export function PatientFields() {
  const {
    register,
    control,
    formState: { errors },
  } = useFormContext<LabIntakeInput>();
  const patient = errors.patient;

  return (
    <section className="space-y-4 rounded-xl border bg-card p-5 shadow-sm">
      <div className="border-b pb-3">
        <h2 className="text-lg font-semibold">Patient details</h2>
        <p className="text-sm text-muted-foreground">A known CNIC uses that patient; a known phone asks first.</p>
      </div>
      <div className="grid gap-4 md:grid-cols-2">
        <Field label="Full name" error={patient?.name?.message} required>
          <Input id="intake-name" placeholder="e.g. Ayesha Khan" {...register("patient.name")} />
        </Field>
        <Field label="Phone" error={patient?.phone?.message}>
          <Controller
            control={control}
            name="patient.phone"
            render={({ field }) => (
              <Input
                {...field}
                id="intake-phone"
                inputMode="tel"
                placeholder="0300-1234567"
                value={field.value ?? ""}
                onChange={(event) => field.onChange(formatMobile(event.target.value) || null)}
              />
            )}
          />
        </Field>
        <Field label="CNIC" error={patient?.cnic?.message}>
          <Controller
            control={control}
            name="patient.cnic"
            render={({ field }) => (
              <Input
                {...field}
                id="intake-cnic"
                inputMode="numeric"
                placeholder="12345-1234567-1"
                value={field.value ?? ""}
                onChange={(event) => field.onChange(formatCnic(event.target.value) || null)}
              />
            )}
          />
        </Field>
        <Field label="Reason if no CNIC" error={patient?.cnicReason?.message}>
          <Input
            id="intake-cnic-reason"
            placeholder={WALK_IN_REASON}
            {...register("patient.cnicReason", emptyToNull)}
          />
        </Field>
        <Field label="Age (years)" error={patient?.ageYears?.message}>
          <Input
            id="intake-age"
            type="number"
            min={0}
            max={150}
            placeholder="Optional"
            {...register("patient.ageYears", {
              setValueAs: (value) => (value === "" ? null : Number(value)),
            })}
          />
        </Field>
        <Field label="Gender" error={patient?.gender?.message}>
          <Controller
            control={control}
            name="patient.gender"
            render={({ field }) => (
              <Select value={field.value ?? undefined} onValueChange={field.onChange}>
                <SelectTrigger id="intake-gender">
                  <SelectValue placeholder="Select gender" />
                </SelectTrigger>
                <SelectContent>
                  {GENDERS.map((gender) => (
                    <SelectItem key={gender} value={gender}>
                      {gender[0].toUpperCase() + gender.slice(1)}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            )}
          />
        </Field>
      </div>
      <Field label="Address" error={patient?.address?.message}>
        <Input id="intake-address" placeholder="Optional" {...register("patient.address", emptyToNull)} />
      </Field>
    </section>
  );
}

function Field({
  label,
  error,
  required,
  children,
}: {
  label: string;
  error?: string;
  required?: boolean;
  children: ReactNode;
}) {
  return (
    <div className="space-y-1.5">
      <Label htmlFor={`intake-${label.toLowerCase().replace(/\s+/g, "-")}`}>
        {label}
        {required && <span className="ml-1 text-destructive">*</span>}
      </Label>
      {children}
      {error && <p className="text-sm text-destructive">{error}</p>}
    </div>
  );
}
