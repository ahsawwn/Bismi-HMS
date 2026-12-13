import { useFieldArray, useWatch, type UseFormReturn } from "react-hook-form";
import { Plus, Trash2 } from "lucide-react";

import { DrugSuggestionStrip } from "@/features/catalog/components/DrugSuggestionStrip";
import type { DrugOption } from "@/features/catalog/api/catalogApi";
import { DrugSafetyNote } from "@/features/gynec/components/DrugSafetyNote";
import { usePregnancyDrugWarnings } from "@/features/gynec/hooks/usePregnancyDrugWarnings";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { emptyItem, emptyToNull, numberOrNull } from "../lib/prescriptionForm";
import type { CreatePrescriptionInput } from "../schemas/prescriptionSchema";
import { FormMessage } from "@/shared/components/ui/form";

/** `visitId` turns on pregnancy drug advice for a gynec consult (advisory, never blocking). */
export function PrescriptionItemsFields({ form, visitId }: { form: UseFormReturn<CreatePrescriptionInput>; visitId?: number }) {
  const { fields, append, remove } = useFieldArray({ control: form.control, name: "items" });
  const errors = form.formState.errors.items;
  const items = useWatch({ control: form.control, name: "items" }) ?? [];
  const warnings = usePregnancyDrugWarnings(visitId, items.map((item) => item?.medicineName ?? ""));
  const fill = (index: number, drug: DrugOption) => {
    const at = `items.${index}` as const;
    const keep = (value: string | number | null | undefined, fallback: string | number | null) => value || fallback;
    const item = form.getValues(at);
    form.setValue(at, {
      medicineName: [drug.name, drug.strength].filter(Boolean).join(" "),
      drugId: drug.id,
      dosage: keep(item.dosage, drug.defaultDosage) as string | null,
      frequency: keep(item.frequency, drug.defaultFrequency) as string | null,
      durationDays: keep(item.durationDays, drug.defaultDurationDays) as number | null,
      instructions: keep(item.instructions, drug.defaultInstructions) as string | null,
    }, { shouldDirty: true });
  };

  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between">
        <Label>Medicines</Label>
        <Button
          type="button"
          size="sm"
          variant="ghost"
          className="h-11 sm:h-8 sm:pointer-coarse:h-11"
          onClick={() => append({ ...emptyItem })}
          disabled={fields.length >= 100}
        >
          <Plus /> Add medicine
        </Button>
      </div>
      {fields.map((field, index) => {
        const n = index + 1;
        return (
          <div key={field.id} className="space-y-2 rounded-md border p-3">
            <div className="flex items-center justify-between gap-2">
              <span className="text-xs font-medium text-muted-foreground">Medicine {n}</span>
              <Button
                type="button"
                size="icon-sm"
                variant="ghost"
                className="size-11 sm:size-8 sm:pointer-coarse:size-11"
                aria-label={`Remove medicine ${n}`}
                onClick={() => remove(index)}
                disabled={fields.length === 1}
              >
                <Trash2 />
              </Button>
            </div>
            <div className="grid gap-3 sm:grid-cols-2">
              <div className="relative">
                <Input
                  className="h-11 sm:h-9 sm:pointer-coarse:h-11"
                  placeholder="Medicine name"
                  aria-label={`Medicine ${n} name`}
                  {...form.register(`items.${index}.medicineName`, {
                    // Typing after a pick makes it free text again.
                    onChange: () => form.setValue(`items.${index}.drugId`, null),
                  })}
                />
                <DrugSuggestionStrip
                  query={items[index]?.medicineName ?? ""}
                  pickedId={items[index]?.drugId}
                  onPick={(drug) => fill(index, drug)}
                />
                {errors?.[index]?.medicineName && (
                  <FormMessage>
                    {errors[index]?.medicineName?.message}
                  </FormMessage>
                )}
              </div>
              <Input
                className="h-11 sm:h-9 sm:pointer-coarse:h-11"
                placeholder="Dosage (e.g. 1-0-1)"
                aria-label={`Medicine ${n} dosage`}
                {...form.register(`items.${index}.dosage`, { setValueAs: emptyToNull })}
              />
              <Input
                className="h-11 sm:h-9 sm:pointer-coarse:h-11"
                placeholder="Frequency"
                aria-label={`Medicine ${n} frequency`}
                {...form.register(`items.${index}.frequency`, { setValueAs: emptyToNull })}
              />
              <Input
                className="h-11 sm:h-9 sm:pointer-coarse:h-11"
                type="number"
                min={0}
                placeholder="Duration (days)"
                aria-label={`Medicine ${n} duration`}
                {...form.register(`items.${index}.durationDays`, { setValueAs: numberOrNull })}
              />
            </div>
            <Input
              className="h-11 sm:h-9 sm:pointer-coarse:h-11"
              placeholder="Instructions"
              aria-label={`Medicine ${n} instructions`}
              {...form.register(`items.${index}.instructions`, { setValueAs: emptyToNull })}
            />
            <DrugSafetyNote safety={warnings.lookup(items[index]?.medicineName)} />
          </div>
        );
      })}
    </div>
  );
}
