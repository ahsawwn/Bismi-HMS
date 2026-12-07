import { useEffect, useRef } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";
import { toast } from "sonner";

import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import { recordAncVisit } from "../api/gynecApi";
import { useGynecMutation } from "../hooks/useGynec";
import { EDEMA, FETAL_MOVEMENT, PRESENTATIONS, PROTEINURIA } from "../lib/labels";
import { ancFormSchema, type AncForm } from "../schemas/gynecForms";
import type { AncValues, AncVisit } from "../schemas/gynecSchema";
import { asInput, ChoiceField, NumberField, TextField } from "./fields";

function defaults(anc: AncVisit | null): AncForm {
  return {
    fundalHeightCm: asInput(anc?.fundalHeightCm), fetalHeartRate: asInput(anc?.fetalHeartRate),
    presentation: anc?.presentation ?? null, weightKg: asInput(anc?.weightKg),
    bpSystolic: asInput(anc?.bpSystolic), bpDiastolic: asInput(anc?.bpDiastolic),
    edema: anc?.edema ?? null, proteinuria: anc?.proteinuria ?? null, hemoglobin: asInput(anc?.hemoglobin),
    fetalMovement: anc?.fetalMovement ?? null, ultrasoundAdvised: anc?.ultrasoundAdvised ?? false,
    notes: anc?.notes ?? "",
  };
}

/**
 * ANC readings for this consult, all optional. Saved when focus leaves the
 * panel with changes (one row per pregnancy per visit, updated on later saves).
 */
export function AncPanel({ pregnancyId, visitId, anc, disabled }: {
  pregnancyId: number; visitId: number; anc: AncVisit | null; disabled: boolean;
}) {
  const form = useForm<AncForm>({ resolver: zodResolver(ancFormSchema), defaultValues: defaults(anc) });
  const save = useGynecMutation((values: AncValues) => recordAncVisit(pregnancyId, visitId, values));
  const loaded = useRef(false);
  useEffect(() => {
    if (loaded.current) return;
    loaded.current = true;
    form.reset(defaults(anc));
  }, [anc, form]);

  const flush = (event: React.FocusEvent<HTMLFieldSetElement>) => {
    if (event.currentTarget.contains(event.relatedTarget as Node | null)) return;
    if (!form.formState.isDirty || save.isPending) return;
    void form.handleSubmit((values) =>
      save.mutate(values as unknown as AncValues, {
        onSuccess: () => form.reset(form.getValues(), { keepValues: true }),
        onError: (error) => toast.error(`ANC not saved: ${error.message}`),
      }),
    )();
  };
  const e = form.formState.errors;
  const { register, control } = form;
  const status = save.isPending ? "Saving…" : form.formState.isDirty ? "Unsaved changes" : anc || save.isSuccess ? "Saved" : "";

  return (
    <fieldset className="space-y-3" disabled={disabled} onBlur={flush}>
      <div className="flex items-center justify-between">
        <legend className="text-sm font-medium">ANC readings</legend>
        <span className="text-xs text-muted-foreground" aria-live="polite">{status}</span>
      </div>
      <div className="grid gap-3 sm:grid-cols-3">
        <NumberField register={register} name="weightKg" label="Weight" unit="kg" error={e.weightKg?.message} />
        <NumberField register={register} name="bpSystolic" label="BP systolic" unit="mmHg" step="1" error={e.bpSystolic?.message} />
        <NumberField register={register} name="bpDiastolic" label="BP diastolic" unit="mmHg" step="1" error={e.bpDiastolic?.message} />
        <NumberField register={register} name="fundalHeightCm" label="Fundal height" unit="cm" step="1" error={e.fundalHeightCm?.message} />
        <NumberField register={register} name="fetalHeartRate" label="FHR" unit="bpm" step="1" error={e.fetalHeartRate?.message} />
        <NumberField register={register} name="hemoglobin" label="Hb" unit="g/dL" error={e.hemoglobin?.message} />
        <ChoiceField control={control} name="presentation" label="Presentation" options={PRESENTATIONS} />
        <ChoiceField control={control} name="edema" label="Edema" options={EDEMA} />
        <ChoiceField control={control} name="proteinuria" label="Proteinuria" options={PROTEINURIA} />
        <ChoiceField control={control} name="fetalMovement" label="Fetal movement" options={FETAL_MOVEMENT} />
      </div>
      <TextField register={register} name="notes" label="ANC notes" rows={2} error={e.notes?.message} />
      <Controller
        control={control}
        name="ultrasoundAdvised"
        render={({ field }) => (
          <div className="flex items-center gap-2">
            <Checkbox id="anc-us-advised" checked={field.value} onCheckedChange={(v) => field.onChange(v === true)} />
            <Label htmlFor="anc-us-advised">Ultrasound advised</Label>
          </div>
        )}
      />
    </fieldset>
  );
}
