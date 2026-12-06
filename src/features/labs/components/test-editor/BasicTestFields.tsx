import type { ReactNode } from "react";
import { Controller, type UseFormReturn } from "react-hook-form";

import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import type { UpdateLabTestInput } from "../../schemas/labSchema";
import { FormMessage } from "@/shared/components/ui/form";

const emptyToNull = (value: unknown) => (value === "" || value === null || value === undefined ? null : String(value));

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
        <FormMessage>
          {error}
        </FormMessage>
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
            <Input id="lab-name" className="pointer-coarse:h-11" {...register("name")} />
          </Field>
        </div>
        <Field id="lab-code" label="Code" error={formState.errors.code?.message}>
          <Input
            id="lab-code"
            placeholder="HGB"
            className="font-mono uppercase pointer-coarse:h-11"
            {...register("code", { setValueAs: emptyToNull })}
          />
        </Field>
      </div>
      <div className="grid gap-4 sm:grid-cols-3">
        <Field id="lab-category" label="Category">
          <Input
            id="lab-category"
            className="pointer-coarse:h-11"
            placeholder="Hematology"
            {...register("category", { setValueAs: emptyToNull })}
          />
        </Field>
        <Field id="lab-sample" label="Sample type">
          <Input
            id="lab-sample"
            className="pointer-coarse:h-11"
            placeholder="Blood"
            {...register("sampleType", { setValueAs: emptyToNull })}
          />
        </Field>
        <Field id="lab-unit" label="Unit">
          <Input id="lab-unit" className="pointer-coarse:h-11" placeholder="g/dL" {...register("unit", { setValueAs: emptyToNull })} />
        </Field>
      </div>
      <div className="grid gap-4 sm:grid-cols-3">
        {canSetPrice && (
          <Field label="Price">
            <Controller
              control={form.control}
              name="pricePaise"
              render={({ field }) => (
                <ControlledMoneyInput className="pointer-coarse:h-11" value={field.value ?? 0} onChange={field.onChange} />
              )}
            />
          </Field>
        )}
        <div className={canSetPrice ? "sm:col-span-2" : "sm:col-span-3"}>
          <Field id="lab-range" label="Reference range (free text)">
            <Input
              id="lab-range"
              className="pointer-coarse:h-11"
              placeholder="12-16"
              {...register("referenceRange", { setValueAs: emptyToNull })}
            />
          </Field>
        </div>
      </div>
    </div>
  );
}
