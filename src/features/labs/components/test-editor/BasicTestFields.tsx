import type { ReactNode } from "react";
import { Controller, type UseFormReturn } from "react-hook-form";

import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import type { UpdateLabTestInput } from "../../schemas/labSchema";

const emptyToNull = (value: unknown) => (value === "" ? null : String(value));

function Field({
  id,
  label,
  error,
  children,
}: {
  id?: string;
  label: string;
  error?: string;
  children: ReactNode;
}) {
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      {children}
      {error && (
        <p role="alert" className="mt-1.5 text-sm text-destructive">
          {error}
        </p>
      )}
    </div>
  );
}

export function BasicTestFields({
  form,
  canSetPrice,
}: {
  form: UseFormReturn<UpdateLabTestInput>;
  canSetPrice: boolean;
}) {
  const { register, formState } = form;
  return (
    <div className="space-y-4">
      <div className="grid gap-4 sm:grid-cols-3">
        <div className="sm:col-span-2">
          <Field id="lab-name" label="Name" error={formState.errors.name?.message}>
            <Input id="lab-name" {...register("name")} />
          </Field>
        </div>
        <Field id="lab-code" label="Code" error={formState.errors.code?.message}>
          <Input
            id="lab-code"
            placeholder="HGB"
            className="font-mono uppercase"
            {...register("code", { setValueAs: emptyToNull })}
          />
        </Field>
      </div>
      <div className="grid gap-4 sm:grid-cols-3">
        <Field id="lab-category" label="Category">
          <Input
            id="lab-category"
            placeholder="Hematology"
            {...register("category", { setValueAs: emptyToNull })}
          />
        </Field>
        <Field id="lab-sample" label="Sample type">
          <Input
            id="lab-sample"
            placeholder="Blood"
            {...register("sampleType", { setValueAs: emptyToNull })}
          />
        </Field>
        <Field id="lab-unit" label="Unit">
          <Input id="lab-unit" placeholder="g/dL" {...register("unit", { setValueAs: emptyToNull })} />
        </Field>
      </div>
      <div className="grid gap-4 sm:grid-cols-3">
        {canSetPrice && (
          <Field label="Price">
            <Controller
              control={form.control}
              name="pricePaise"
              render={({ field }) => (
                <ControlledMoneyInput value={field.value ?? 0} onChange={field.onChange} />
              )}
            />
          </Field>
        )}
        <div className={canSetPrice ? "sm:col-span-2" : "sm:col-span-3"}>
          <Field id="lab-range" label="Reference range (free text)">
            <Input
              id="lab-range"
              placeholder="12-16"
              {...register("referenceRange", { setValueAs: emptyToNull })}
            />
          </Field>
        </div>
      </div>
    </div>
  );
}
