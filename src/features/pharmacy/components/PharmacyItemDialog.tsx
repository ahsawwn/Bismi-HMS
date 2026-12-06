import { useEffect, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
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
  DialogTrigger,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";
import {
  useCreatePharmacyItem,
  useUpdatePharmacyItem,
} from "../hooks/usePharmacy";
import {
  createPharmacyItemSchema,
  updatePharmacyItemSchema,
  type CreatePharmacyItemInput,
  type PharmacyItem,
} from "../schemas/pharmacySchema";

const defaults: CreatePharmacyItemInput = {
  name: "",
  form: null,
  strength: null,
  unit: "pcs",
  openingStock: 0,
  reorderLevel: 10,
  purchasePricePaise: 0,
  salePricePaise: 0,
  batchNo: null,
  expiryOn: null,
};

const emptyToNull = (value: unknown) => (value === "" || value === null || value === undefined ? null : String(value));
const numberValue = (value: unknown) =>
  value === "" || value === null || value === undefined ? 0 : Number(value);

export function PharmacyItemDialog({
  item,
  open: controlledOpen,
  onOpenChange: controlledOnOpenChange,
}: {
  item?: PharmacyItem;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}) {
  const [internalOpen, setInternalOpen] = useState(false);
  const open = controlledOpen ?? internalOpen;
  const create = useCreatePharmacyItem();
  const update = useUpdatePharmacyItem();
  const form = useForm<CreatePharmacyItemInput & { active: boolean }>({
    resolver: zodResolver(createPharmacyItemSchema.merge(updatePharmacyItemSchema)),
    defaultValues: { ...defaults, active: true },
  });

  useEffect(() => {
    if (!open) return;
    form.reset(
      item
        ? {
            name: item.name,
            form: item.form,
            strength: item.strength,
            unit: item.unit,
            openingStock: item.stockQty,
            reorderLevel: item.reorderLevel,
            purchasePricePaise: item.purchasePricePaise,
            salePricePaise: item.salePricePaise,
            batchNo: item.batchNo,
            expiryOn: item.expiryOn,
            active: item.active,
          }
        : { ...defaults, active: true }
    );
  }, [open, item, form]);

  function handleOpenChange(next: boolean) {
    if (controlledOnOpenChange) controlledOnOpenChange(next);
    else setInternalOpen(next);
    if (!next) {
      create.reset();
      update.reset();
    }
  }

  const onSubmit = form.handleSubmit((values) => {
    const fields = {
      name: values.name.trim(),
      form: values.form?.trim() || null,
      strength: values.strength?.trim() || null,
      unit: values.unit.trim(),
      reorderLevel: values.reorderLevel,
      purchasePricePaise: values.purchasePricePaise,
      salePricePaise: values.salePricePaise,
      batchNo: values.batchNo?.trim() || null,
      expiryOn: values.expiryOn || null,
    };
    const onSuccess = () => {
      toast.success(item ? "Item updated" : "Item added");
      handleOpenChange(false);
    };
    const onError = (error: Error) => toast.error(error.message);
    if (item) {
      update.mutate({ id: item.id, input: { ...fields, active: values.active } }, { onSuccess, onError });
    } else {
      create.mutate({ ...fields, openingStock: values.openingStock }, { onSuccess, onError });
    }
  });

  const guard = useDirtyGuard(form, () => handleOpenChange(false));

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? handleOpenChange(true) : guard.requestClose())}>
        {controlledOpen === undefined && (
          <DialogTrigger asChild>
            <Button size="sm">
              <Plus /> New item
            </Button>
          </DialogTrigger>
        )}
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>{item ? "Edit pharmacy item" : "Add pharmacy item"}</DialogTitle>
            <DialogDescription>
              Opening stock sets the starting quantity. Later changes use stock movements.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={[create, update]} />
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="pharm-name">Name</Label>
                  <Input id="pharm-name" {...form.register("name")} />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="pharm-unit">Unit</Label>
                  <Input id="pharm-unit" {...form.register("unit")} />
                </div>
              </div>
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="pharm-form">Form</Label>
                  <Input id="pharm-form" placeholder="Tablet, syrup…" {...form.register("form", { setValueAs: emptyToNull })} />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="pharm-strength">Strength</Label>
                  <Input id="pharm-strength" placeholder="500 mg" {...form.register("strength", { setValueAs: emptyToNull })} />
                </div>
              </div>
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label>Purchase price</Label>
                  <Controller
                    control={form.control}
                    name="purchasePricePaise"
                    render={({ field }) => <ControlledMoneyInput value={field.value} onChange={field.onChange} />}
                  />
                </div>
                <div className="space-y-2">
                  <Label>Sale price</Label>
                  <Controller
                    control={form.control}
                    name="salePricePaise"
                    render={({ field }) => <ControlledMoneyInput value={field.value} onChange={field.onChange} />}
                  />
                </div>
              </div>
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="pharm-stock">{item ? "Current stock" : "Opening stock"}</Label>
                  <Input
                    id="pharm-stock"
                    type="number"
                    min={0}
                    {...form.register("openingStock", { setValueAs: numberValue })}
                    disabled={Boolean(item)}
                  />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="pharm-reorder">Reorder level</Label>
                  <Input id="pharm-reorder" type="number" min={0} {...form.register("reorderLevel", { setValueAs: numberValue })} />
                </div>
              </div>
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="pharm-batch">Batch number</Label>
                  <Input id="pharm-batch" {...form.register("batchNo", { setValueAs: emptyToNull })} />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="pharm-expiry">Expiry date</Label>
                  <ControlledDatePicker id="pharm-expiry" control={form.control} name="expiryOn" yearDropdown clearable />
                </div>
              </div>
              {item && (
                <div className="flex items-center gap-2">
                  <Checkbox
                    id="pharm-active"
                    checked={form.watch("active")}
                    onCheckedChange={(checked) => form.setValue("active", checked === true)}
                  />
                  <Label htmlFor="pharm-active">Available for sales</Label>
                </div>
              )}
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={create.isPending || update.isPending}>
                {create.isPending || update.isPending ? "Saving…" : "Save item"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
