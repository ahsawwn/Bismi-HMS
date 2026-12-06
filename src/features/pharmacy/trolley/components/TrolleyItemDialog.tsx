import { useEffect } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useSaveTrolleyItem } from "../hooks/useTrolley";
import {
  blankToNull,
  saveTrolleyItemSchema,
  TROLLEY_FORMS,
  type SaveTrolleyItemInput,
  type TrolleyItem,
} from "../schemas/trolleySchema";
import { FieldError } from "./FieldError";

const EMPTY: SaveTrolleyItemInput = {
  name: "", genericName: null, form: "injection", strength: null, unit: "ampoule",
  minQty: 1, maxQty: 5, active: true,
};
const toNumber = (value: unknown) => (value === "" || value == null ? 0 : Number(value));

/** Par-list entry. No stock field: stock only changes through restock and use. */
export function TrolleyItemDialog({
  item,
  open,
  onOpenChange,
}: {
  item?: TrolleyItem;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const save = useSaveTrolleyItem();
  const form = useForm<SaveTrolleyItemInput>({
    resolver: zodResolver(saveTrolleyItemSchema),
    defaultValues: EMPTY,
  });
  const errors = form.formState.errors;
  const guard = useGuardedClose(form.formState.isDirty, () => onOpenChange(false));

  useEffect(() => {
    if (!open) return;
    form.reset(item ? {
      name: item.name, genericName: item.genericName,
      form: (TROLLEY_FORMS as readonly string[]).includes(item.form ?? "") ? (item.form as SaveTrolleyItemInput["form"]) : null,
      strength: item.strength, unit: item.unit, minQty: item.minQty, maxQty: item.maxQty, active: item.active,
    } : EMPTY);
  }, [open, item, form]);

  const onSubmit = form.handleSubmit((input) => {
    save.mutate({ id: item?.id, input }, {
      onSuccess: () => {
        toast.success(item ? "Trolley item updated" : "Trolley item added");
        onOpenChange(false);
      },
      onError: (error) => toast.error(error.message),
    });
  });

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? onOpenChange(true) : guard.requestClose())}>
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>{item ? "Edit trolley item" : "Add trolley item"}</DialogTitle>
            <DialogDescription>Stock is added by restocking from the main pharmacy, never typed in.</DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={save} />
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="grid gap-1.5">
                  <Label htmlFor="trolley-name">Name</Label>
                  <Input id="trolley-name" {...form.register("name")} />
                  <FieldError message={errors.name?.message} />
                </div>
                <div className="grid gap-1.5">
                  <Label htmlFor="trolley-generic">Generic name</Label>
                  <Input id="trolley-generic" {...form.register("genericName", { setValueAs: blankToNull })} />
                </div>
                <div className="grid gap-1.5">
                  <Label htmlFor="trolley-form">Form</Label>
                  <Controller control={form.control} name="form" render={({ field }) => (
                    <Select value={field.value ?? "none"} onValueChange={(v) => field.onChange(v === "none" ? null : v)}>
                      <SelectTrigger id="trolley-form" className="w-full"><SelectValue /></SelectTrigger>
                      <SelectContent>
                        <SelectItem value="none">Not set</SelectItem>
                        {TROLLEY_FORMS.map((f) => <SelectItem key={f} value={f} className="capitalize">{f}</SelectItem>)}
                      </SelectContent>
                    </Select>
                  )} />
                </div>
                <div className="grid gap-1.5">
                  <Label htmlFor="trolley-strength">Strength</Label>
                  <Input id="trolley-strength" placeholder="1 mg/mL" {...form.register("strength", { setValueAs: blankToNull })} />
                </div>
                <div className="grid gap-1.5">
                  <Label htmlFor="trolley-unit">Unit</Label>
                  <Input id="trolley-unit" placeholder="ampoule" {...form.register("unit")} />
                  <FieldError message={errors.unit?.message} />
                </div>
                <div className="grid grid-cols-2 gap-3">
                  <div className="grid gap-1.5">
                    <Label htmlFor="trolley-min">Minimum</Label>
                    <Input id="trolley-min" type="number" min={0} className="tabular" {...form.register("minQty", { setValueAs: toNumber })} />
                  </div>
                  <div className="grid gap-1.5">
                    <Label htmlFor="trolley-max">Par level</Label>
                    <Input id="trolley-max" type="number" min={1} className="tabular" {...form.register("maxQty", { setValueAs: toNumber })} />
                  </div>
                </div>
              </div>
              <FieldError message={errors.minQty?.message ?? errors.maxQty?.message} />
              <div className="flex items-center gap-2">
                <Checkbox id="trolley-active" checked={form.watch("active")}
                  onCheckedChange={(checked) => form.setValue("active", checked === true, { shouldDirty: true })} />
                <Label htmlFor="trolley-active">Kept on the trolley</Label>
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={save.isPending}>Save item</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
