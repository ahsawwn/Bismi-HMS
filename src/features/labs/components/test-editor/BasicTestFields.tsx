import type { ReactNode } from "react";
import { Controller, type UseFormReturn } from "react-hook-form";
import { Lock } from "lucide-react";

import { FormMessage } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/shared/components/ui/tooltip";
import { LAB_CATEGORIES, SAMPLE_TYPES, canonicalCategory } from "../../lib/lab-catalog";
import type { UpdateLabTestInput } from "../../schemas/labSchema";
import { ChoiceSelect } from "./ChoiceSelect";

const emptyToNull = (value: unknown) => (value === "" || value === null || value === undefined ? null : String(value));

function Field({ id, label, error, hint, children }: {
  id?: string; label: string; error?: string; hint?: ReactNode; children: ReactNode;
}) {
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id} className="flex items-center gap-1.5">{label}{hint}</Label>
      {children}
      {error && <FormMessage>{error}</FormMessage>}
    </div>
  );
}

/** Left column of the test editor. `codeLock` explains why the code is frozen. */
export function BasicTestFields({
  form,
  canSetPrice,
  codeLock,
}: {
  form: UseFormReturn<UpdateLabTestInput>;
  canSetPrice: boolean;
  codeLock?: string | null;
}) {
  const { register, formState, control } = form;
  const lockHint = codeLock ? (
    <Tooltip>
      <TooltipTrigger asChild>
        <Lock className="size-3.5 text-muted-foreground" aria-label="Code locked" />
      </TooltipTrigger>
      <TooltipContent className="max-w-64">{codeLock}</TooltipContent>
    </Tooltip>
  ) : null;
  return (
    <div className="space-y-4">
      <Field id="lab-name" label="Name" error={formState.errors.name?.message}>
        <Input id="lab-name" placeholder="Serum Ferritin" className="pointer-coarse:h-11" {...register("name")} />
      </Field>
      <div className="grid gap-4 sm:grid-cols-2">
        <Field id="lab-code" label="Code" error={formState.errors.code?.message} hint={lockHint}>
          <Input
            id="lab-code"
            placeholder="FERR"
            disabled={Boolean(codeLock)}
            title={codeLock ?? undefined}
            className="font-mono uppercase pointer-coarse:h-11"
            {...register("code", {
              setValueAs: (v) => emptyToNull(typeof v === "string" ? v.toUpperCase() : v),
            })}
          />
        </Field>
        <Field id="lab-category" label="Category">
          <Controller
            control={control}
            name="category"
            render={({ field }) => (
              <ChoiceSelect
                id="lab-category"
                value={canonicalCategory(field.value) ?? field.value}
                options={LAB_CATEGORIES}
                onChange={field.onChange}
                placeholder="No category"
              />
            )}
          />
        </Field>
      </div>
      <div className="grid gap-4 sm:grid-cols-2">
        <Field id="lab-sample" label="Sample type">
          <Controller
            control={control}
            name="sampleType"
            render={({ field }) => (
              <ChoiceSelect id="lab-sample" value={field.value} options={SAMPLE_TYPES} onChange={field.onChange} placeholder="Not set" />
            )}
          />
        </Field>
        <Field id="lab-unit" label="Unit">
          <Input id="lab-unit" className="pointer-coarse:h-11" placeholder="ng/mL" {...register("unit", { setValueAs: emptyToNull })} />
        </Field>
      </div>
      <div className="grid gap-4 sm:grid-cols-2">
        {canSetPrice && (
          <Field label="Price">
            <Controller
              control={control}
              name="pricePaise"
              render={({ field }) => (
                <ControlledMoneyInput className="pointer-coarse:h-11" value={field.value ?? 0} onChange={field.onChange} />
              )}
            />
          </Field>
        )}
        <Field id="lab-range" label="Reference (free text)">
          <Input
            id="lab-range"
            className="pointer-coarse:h-11"
            placeholder="Used when no range matches"
            {...register("referenceRange", { setValueAs: emptyToNull })}
          />
        </Field>
      </div>
      <Field id="lab-visibility" label="Visibility">
        <Controller
          control={control}
          name="visibility"
          render={({ field }) => (
            <Select value={field.value} onValueChange={field.onChange}>
              <SelectTrigger id="lab-visibility" className="pointer-coarse:h-11"><SelectValue /></SelectTrigger>
              <SelectContent>
                <SelectItem value="all">All — reception, doctors and lab can order it</SelectItem>
                <SelectItem value="lab_only">Lab only — referral test, ordered from Referral Tests</SelectItem>
              </SelectContent>
            </Select>
          )}
        />
      </Field>
    </div>
  );
}
