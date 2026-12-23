import { useEffect, useMemo, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { PackagePlus } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/components/ui/select";
import { Textarea } from "@/shared/components/ui/textarea";
import { formatMoney } from "@/shared/lib/utils";
import { usePharmacyItems, useRecordPharmacyMovement } from "../hooks/usePharmacy";
import {
  createPharmacyMovementSchema,
  MOVEMENT_KINDS,
  type CreatePharmacyMovementInput,
  type PharmacyItem,
} from "../schemas/pharmacySchema";

const defaults: CreatePharmacyMovementInput = {
  itemId: 0,
  kind: "sale",
  qtyChange: -1,
  unitPricePaise: 0,
  visitId: null,
  supplier: null,
  reason: null,
};

const emptyToNull = (value: unknown) => (value === "" || value === null || value === undefined ? null : String(value));

export function StockMovementDialog({
  items: suppliedItems,
  defaultItemId,
  visitId,
  label = "Record movement",
}: {
  items?: PharmacyItem[];
  defaultItemId?: number;
  visitId?: number;
  label?: string;
}) {
  const [open, setOpen] = useState(false);
  const [magnitude, setMagnitude] = useState("1");
  const fetched = usePharmacyItems();
  const items = (suppliedItems ?? fetched.data ?? []).filter((item) => item.active);
  const record = useRecordPharmacyMovement();
  const form = useForm<CreatePharmacyMovementInput>({
    resolver: zodResolver(createPharmacyMovementSchema),
    defaultValues: { ...defaults, itemId: defaultItemId ?? 0, visitId: visitId ?? null },
  });

  const selectedId = form.watch("itemId");
  const kind = form.watch("kind");
  const selected = useMemo(
    () => items.find((item) => item.id === selectedId) ?? null,
    [items, selectedId]
  );
  const price = form.watch("unitPricePaise");
  const total = Math.abs(Number(magnitude) || 0) * price;

  useEffect(() => {
    if (!open) return;
    const first = suppliedItems?.find((item) => item.active) ?? fetched.data?.find((item) => item.active);
    form.reset({
      ...defaults,
      itemId: defaultItemId ?? first?.id ?? 0,
      visitId: visitId ?? null,
    });
    setMagnitude("1");
  }, [open, defaultItemId, visitId, suppliedItems, fetched.data, form]);

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) record.reset();
  }

  function changeKind(next: CreatePharmacyMovementInput["kind"]) {
    form.setValue("kind", next);
    const price = next === "purchase" ? selected?.purchasePricePaise : selected?.salePricePaise;
    form.setValue("unitPricePaise", price ?? 0);
    setMagnitude("1");
  }

  function changeItem(id: number) {
    form.setValue("itemId", id);
    const item = items.find((entry) => entry.id === id);
    form.setValue(
      "unitPricePaise",
      kind === "purchase" ? (item?.purchasePricePaise ?? 0) : (item?.salePricePaise ?? 0)
    );
  }

  const onSubmit = form.handleSubmit((values) => {
    const amount = Math.abs(Number(magnitude));
    if (!Number.isInteger(amount) || amount <= 0) {
      toast.error("Enter a whole quantity greater than zero");
      return;
    }
    const signed = values.kind === "purchase" || values.kind === "return" ? amount : -amount;
    record.mutate(
      {
        itemId: values.itemId,
        kind: values.kind,
        qtyChange: signed,
        unitPricePaise: values.unitPricePaise,
        visitId: values.visitId,
        supplier: values.supplier?.trim() || null,
        reason: values.reason?.trim() || null,
      },
      {
        onSuccess: () => {
          toast.success("Stock movement recorded");
          handleOpenChange(false);
        },
        onError: (error) => toast.error(error.message),
      }
    );
  });

  const guard = useDirtyGuard(form, () => handleOpenChange(false));

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? handleOpenChange(true) : guard.requestClose())}>
        <DialogTrigger asChild>
          <Button size="sm" variant="outline">
            <PackagePlus /> {label}
          </Button>
        </DialogTrigger>
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Record stock movement</DialogTitle>
            <DialogDescription>
              Purchases add an expense and sales add an income to the open shift's business date.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={record} />
              <div className="space-y-2">
                <Label htmlFor="movement-item">Item</Label>
                <Select value={selectedId ? String(selectedId) : ""} onValueChange={(value) => changeItem(Number(value))}>
                  <SelectTrigger id="movement-item" className="w-full">
                    <SelectValue placeholder="Select item" />
                  </SelectTrigger>
                  <SelectContent>
                    {items.map((item) => (
                      <SelectItem key={item.id} value={String(item.id)}>
                        {item.name} · {item.stockQty} {item.unit} in stock
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label>Movement type</Label>
                  <Select value={kind} onValueChange={(value) => changeKind(value as CreatePharmacyMovementInput["kind"])}>
                    <SelectTrigger className="w-full">
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                      {MOVEMENT_KINDS.map((option) => (
                        <SelectItem key={option} value={option}>
                          {option.charAt(0).toUpperCase() + option.slice(1)}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                </div>
                <div className="space-y-2">
                  <Label htmlFor="movement-qty">Quantity</Label>
                  <Input
                    id="movement-qty"
                    type="number"
                    min={1}
                    step={1}
                    value={magnitude}
                    onChange={(event) => setMagnitude(event.target.value)}
                  />
                </div>
              </div>
              <div className="space-y-2">
                <Label>Unit price</Label>
                <Controller
                  control={form.control}
                  name="unitPricePaise"
                  render={({ field }) => <ControlledMoneyInput value={field.value} onChange={field.onChange} />}
                />
              </div>
              {(kind === "purchase" || kind === "adjustment") && (
                <div className="space-y-2">
                  <Label htmlFor="movement-detail">
                    {kind === "purchase" ? "Supplier" : "Reason"}
                  </Label>
                  <Input
                    id="movement-detail"
                    {...form.register(kind === "purchase" ? "supplier" : "reason", { setValueAs: emptyToNull })}
                  />
                </div>
              )}
              {kind === "return" && (
                <div className="space-y-2">
                  <Label htmlFor="movement-reason">Reason</Label>
                  <Textarea id="movement-reason" rows={2} {...form.register("reason", { setValueAs: emptyToNull })} />
                </div>
              )}
              <div className="flex items-center justify-between rounded-md bg-muted p-3 text-sm">
                <span>{selected ? `${selected.name} · ${selected.stockQty} ${selected.unit} available` : "Select an item"}</span>
                <span className="font-medium tabular-nums">{formatMoney(total)}</span>
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" disabled={record.isPending || !selectedId}>Record movement</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
