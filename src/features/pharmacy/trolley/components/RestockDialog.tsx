import { useEffect } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { addDays } from "date-fns";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";
import {
  Dialog, DialogBody,
  DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useRestockTrolley, useTrolleySources } from "../hooks/useTrolley";
import { formatQty, todayIso } from "../lib/trolley-status";
import { blankToNull, restockSchema, type RestockInput, type TrolleyItem } from "../schemas/trolleySchema";
import { FieldError } from "./FieldError";
import { SearchableSelect } from "./SearchableSelect";

const toNumber = (value: unknown) => (value === "" || value == null ? 0 : Number(value));

export function RestockDialog({ item, onClose }: { item: TrolleyItem; onClose: () => void }) {
  const sources = useTrolleySources(true);
  const restock = useRestockTrolley();
  const form = useForm<RestockInput>({
    resolver: zodResolver(restockSchema),
    defaultValues: {
      trolleyItemId: item.id, sourcePharmacyItemId: 0, batchNo: "", expiryOn: "", notes: null,
      qty: Math.max(1, item.maxQty - item.usableQty),
    },
  });
  const errors = form.formState.errors;
  const guard = useGuardedClose(form.formState.isDirty, onClose);
  const sourceId = form.watch("sourcePharmacyItemId");
  const qty = form.watch("qty");
  const source = sources.data?.find((s) => s.id === sourceId);
  const short = source !== undefined && qty > source.stockQty;

  useEffect(() => {
    // Take the pharmacy batch and a future expiry as a starting point.
    if (!source) return;
    if (source.batchNo) form.setValue("batchNo", source.batchNo, { shouldDirty: true });
    if (source.expiryOn && source.expiryOn > todayIso()) {
      form.setValue("expiryOn", source.expiryOn, { shouldDirty: true });
    }
  }, [source, form]);

  const onSubmit = form.handleSubmit((input) => {
    if (short) return;
    restock.mutate(input, {
      onSuccess: (updated) => {
        toast.success(`${updated.name}: ${formatQty(updated.usableQty, updated.unit)} on the trolley`);
        onClose();
      },
      onError: (error) => toast.error(error.message),
    });
  });

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Restock {item.name}</DialogTitle>
            <DialogDescription className="tabular">
              On the trolley: {formatQty(item.usableQty, item.unit)} · minimum {item.minQty} · par {item.maxQty}
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={restock} />
              <div className="grid gap-1.5">
                <Label htmlFor="restock-source">From main pharmacy item</Label>
                <Controller control={form.control} name="sourcePharmacyItemId" render={({ field }) => (
                  <SearchableSelect
                    id="restock-source"
                    value={field.value || null}
                    onChange={(value) => field.onChange(value ?? 0)}
                    loading={sources.isPending}
                    invalid={Boolean(errors.sourcePharmacyItemId)}
                    placeholder="Pick the pharmacy stock to take from"
                    emptyText="No pharmacy item with stock matches."
                    options={(sources.data ?? []).map((s) => ({
                      value: s.id,
                      label: [s.name, s.strength].filter(Boolean).join(" "),
                      hint: `${formatQty(s.stockQty, s.unit)} available${s.batchNo ? ` · batch ${s.batchNo}` : ""}`,
                      keywords: s.batchNo ?? "",
                    }))}
                  />
                )} />
                <FieldError message={errors.sourcePharmacyItemId ? "Pick a pharmacy item" : undefined} />
              </div>
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="grid gap-1.5">
                  <Label htmlFor="restock-qty">Quantity</Label>
                  <Input id="restock-qty" type="number" min={1} className="tabular"
                    {...form.register("qty", { setValueAs: toNumber })} />
                  <FieldError message={errors.qty?.message} />
                </div>
                <div className="grid gap-1.5">
                  <Label htmlFor="restock-batch">Batch number</Label>
                  <Input id="restock-batch" {...form.register("batchNo")} />
                  <FieldError message={errors.batchNo?.message} />
                </div>
              </div>
              <div className="grid gap-1.5">
                <Label htmlFor="restock-expiry">Expiry date</Label>
                <ControlledDatePicker id="restock-expiry" control={form.control} name="expiryOn" empty=""
                  minDate={addDays(new Date(), 1)} yearDropdown />
                <FieldError message={errors.expiryOn ? "Pick a future expiry date" : undefined} />
              </div>
              <div className="grid gap-1.5">
                <Label htmlFor="restock-notes">Notes</Label>
                <Textarea id="restock-notes" rows={2} {...form.register("notes", { setValueAs: blankToNull })} />
              </div>
              {source && (
                <p className={short ? "text-sm text-destructive" : "text-sm text-muted-foreground"}>
                  {short
                    ? `Only ${formatQty(source.stockQty, source.unit)} left in the main pharmacy.`
                    : `This will deduct ${qty || 0} from pharmacy batch ${source.batchNo ?? "(no batch recorded)"} (available: ${source.stockQty}).`}
                </p>
              )}
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" disabled={short} loading={restock.isPending}>Restock</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
