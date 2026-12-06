import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { usePharmacyItems } from "@/features/pharmacy/hooks/usePharmacy";
import { SearchableSelect } from "@/features/pharmacy/trolley/components/SearchableSelect";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog, DialogBody,
  DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useSaveNightItem } from "../hooks/useNight";
import { blankToNull, saveNightItemSchema, type NightItem, type SaveNightItemInput } from "../schemas/nightSchema";
import { FormMessage, FormErrorBanner } from "@/shared/components/ui/form";

const toNumber = (value: unknown) => (value === "" || value == null ? 0 : Number(value));

function Field({ id, label, error, children }: { id: string; label: string; error?: string; children: React.ReactNode }) {
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      {children}
      {error && <FormMessage>{error}</FormMessage>}
    </div>
  );
}

export function NightItemDialog({ item, onClose }: { item: NightItem | null; onClose: () => void }) {
  const main = usePharmacyItems();
  const save = useSaveNightItem();
  const form = useForm<SaveNightItemInput>({
    resolver: zodResolver(saveNightItemSchema),
    defaultValues: item
      ? {
          pharmacyItemId: item.pharmacyItemId, name: item.name, genericName: item.genericName, form: item.form,
          strength: item.strength, unit: item.unit, reorderPar: item.reorderPar, maxPar: item.maxPar,
          salePricePaise: item.salePricePaise, active: item.active,
        }
      : {
          pharmacyItemId: 0, name: "", genericName: null, form: null, strength: null, unit: "pcs",
          reorderPar: 10, maxPar: 20, salePricePaise: 0, active: true,
        },
  });
  const errors = form.formState.errors;
  const guard = useGuardedClose(form.formState.isDirty, onClose);

  /** Picking a main item fills in its details on a new entry. */
  function pickMain(id: number | null) {
    form.setValue("pharmacyItemId", id ?? 0, { shouldDirty: true, shouldValidate: true });
    const source = main.data?.find((candidate) => candidate.id === id);
    if (!source || item) return;
    form.setValue("name", source.name, { shouldDirty: true });
    form.setValue("form", source.form, { shouldDirty: true });
    form.setValue("strength", source.strength, { shouldDirty: true });
    form.setValue("unit", source.unit, { shouldDirty: true });
    form.setValue("salePricePaise", source.salePricePaise, { shouldDirty: true });
  }

  const onSubmit = form.handleSubmit((values) =>
    save.mutate(
      { id: item?.id, input: values },
      {
        onSuccess: () => {
          toast.success(item ? "Night item updated" : "Night item added");
          onClose();
        },
        onError: (error) => toast.error(error.message),
      },
    ),
  );

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>{item ? `Edit ${item.name}` : "Add night item"}</DialogTitle>
            <DialogDescription>Restocked each night up to the par from the main-pharmacy item below.</DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={save} />
              <Field id="night-main" label="Main pharmacy item" error={errors.pharmacyItemId ? "Pick a main pharmacy item" : undefined}>
                <Controller control={form.control} name="pharmacyItemId" render={({ field }) => (
                  <SearchableSelect
                    id="night-main" value={field.value || null} onChange={pickMain} loading={main.isPending}
                    placeholder="Search the main catalog" emptyText="No item matches."
                    options={(main.data ?? []).filter((m) => m.active).map((m) => ({
                      value: m.id, label: m.name,
                      hint: `${m.stockQty} ${m.unit} · batch ${m.batchNo ?? "—"} · exp ${m.expiryOn ?? "—"}`,
                    }))}
                  />
                )} />
              </Field>
              <div className="grid gap-4 sm:grid-cols-2">
                <Field id="night-name" label="Name" error={errors.name?.message}>
                  <Input id="night-name" {...form.register("name")} />
                </Field>
                <Field id="night-generic" label="Generic name" error={errors.genericName?.message}>
                  <Input id="night-generic" {...form.register("genericName", { setValueAs: blankToNull })} />
                </Field>
                <Field id="night-form" label="Form" error={errors.form?.message}>
                  <Input id="night-form" {...form.register("form", { setValueAs: blankToNull })} />
                </Field>
                <Field id="night-strength" label="Strength" error={errors.strength?.message}>
                  <Input id="night-strength" {...form.register("strength", { setValueAs: blankToNull })} />
                </Field>
                <Field id="night-unit" label="Unit" error={errors.unit?.message}>
                  <Input id="night-unit" {...form.register("unit")} />
                </Field>
                <Field id="night-price" label="Sale price" error={errors.salePricePaise?.message}>
                  <Controller control={form.control} name="salePricePaise" render={({ field }) => (
                    <ControlledMoneyInput id="night-price" value={field.value} onChange={field.onChange} />
                  )} />
                </Field>
                <Field id="night-par" label="Night par (target each night)" error={errors.reorderPar?.message}>
                  <Input id="night-par" type="number" min={0} className="tabular" {...form.register("reorderPar", { setValueAs: toNumber })} />
                </Field>
                <Field id="night-max" label="Maximum" error={errors.maxPar?.message}>
                  <Input id="night-max" type="number" min={1} className="tabular" {...form.register("maxPar", { setValueAs: toNumber })} />
                </Field>
              </div>
              <Controller control={form.control} name="active" render={({ field }) => (
                <div className="flex items-center gap-2">
                  <Checkbox id="night-active" checked={field.value} onCheckedChange={(c) => field.onChange(c === true)} />
                  <Label htmlFor="night-active">Keep on the night list</Label>
                </div>
              )} />
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={save.isPending}>Save</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
