import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/shared/components/ui/radio-group";
import { Textarea } from "@/shared/components/ui/textarea";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { formatMoney } from "@/shared/lib/utils";
import { useConsumeFromTrolley, useTrolleyVisitOptions } from "../hooks/useTrolley";
import { formatQty } from "../lib/trolley-status";
import { blankToNull, consumeSchema, type ConsumeInput, type TrolleyBatch } from "../schemas/trolleySchema";
import { FieldError } from "./FieldError";
import { SearchableSelect } from "./SearchableSelect";

const toNumber = (value: unknown) => (value === "" || value == null ? 0 : Number(value));

export function ConsumeDialog({
  batch, unit, onClose, onDispose,
}: { batch: TrolleyBatch; unit: string; onClose: () => void; onDispose: () => void }) {
  const [external, setExternal] = useState(false);
  const visits = useTrolleyVisitOptions(!batch.expired);
  const consume = useConsumeFromTrolley();
  const form = useForm<ConsumeInput>({
    resolver: zodResolver(consumeSchema),
    defaultValues: { trolleyStockId: batch.id, qty: 1, visitId: null, patientName: null, reason: "emergency", notes: null },
  });
  const errors = form.formState.errors;
  const guard = useGuardedClose(form.formState.isDirty, onClose);
  const [linkError, setLinkError] = useState<string | null>(null);

  const onSubmit = form.handleSubmit((values) => {
    const input = external ? { ...values, visitId: null } : { ...values, patientName: null };
    if (!external && input.visitId === null) return setLinkError("Pick the patient's visit, or switch to no visit");
    if (external && !input.patientName) return setLinkError("Patient name is required without a visit");
    if (input.qty > batch.qty) return setLinkError(`Only ${batch.qty} left in this batch`);
    setLinkError(null);
    consume.mutate(input, {
      onSuccess: (result) => {
        toast.success(result.chargePaise !== null
          ? `Recorded and charged ${formatMoney(result.chargePaise)} to the visit`
          : "Use recorded");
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
            <DialogTitle>Use {batch.itemName}</DialogTitle>
            <DialogDescription className="tabular">
              Batch {batch.batchNo} · expires {formatDisplayDate(batch.expiryOn)} · {formatQty(batch.qty, unit)} available
            </DialogDescription>
          </DialogHeader>
          {batch.expired ? (
            <>
              <DialogBody>
                <Alert variant="destructive">
                  <AlertTitle>Cannot dispense expired batch {batch.batchNo}</AlertTitle>
                  <AlertDescription>Use Dispose to remove it from the trolley instead.</AlertDescription>
                </Alert>
              </DialogBody>
              <DialogFooter>
                <Button variant="outline" onClick={onClose}>Close</Button>
                <Button variant="destructive" onClick={onDispose}>Dispose batch</Button>
              </DialogFooter>
            </>
          ) : (
            <form onSubmit={onSubmit}>
              <DialogBody>
                <FormErrorBanner mutation={consume} />
                <div className="grid gap-1.5">
                  <Label htmlFor="consume-qty">Quantity</Label>
                  <Input id="consume-qty" type="number" min={1} max={batch.qty} className="tabular w-32"
                    {...form.register("qty", { setValueAs: toNumber })} />
                  <FieldError message={errors.qty?.message} />
                </div>
                <div className="flex items-center gap-2">
                  <Checkbox id="consume-external" checked={external}
                    onCheckedChange={(checked) => setExternal(checked === true)} />
                  <Label htmlFor="consume-external">No visit / external (not billed)</Label>
                </div>
                {external ? (
                  <div className="grid gap-1.5">
                    <Label htmlFor="consume-patient">Patient name</Label>
                    <Input id="consume-patient" {...form.register("patientName", { setValueAs: blankToNull })} />
                  </div>
                ) : (
                  <div className="grid gap-1.5">
                    <Label htmlFor="consume-visit">Visit (billed as a pharmacy charge)</Label>
                    <Controller control={form.control} name="visitId" render={({ field }) => (
                      <SearchableSelect
                        id="consume-visit" value={field.value} onChange={field.onChange}
                        loading={visits.isPending} placeholder="Search today's open visits"
                        emptyText="No open visit matches."
                        options={(visits.data ?? []).map((v) => ({
                          value: v.visitId,
                          label: v.patientName,
                          hint: `Visit #${v.visitId} · ${v.createdAt}`,
                          keywords: v.patientPhone ?? "",
                        }))}
                      />
                    )} />
                  </div>
                )}
                <div className="grid gap-1.5">
                  <Label>Reason</Label>
                  <Controller control={form.control} name="reason" render={({ field }) => (
                    <RadioGroup value={field.value} onValueChange={field.onChange} className="flex gap-6">
                      {(["emergency", "routine"] as const).map((reason) => (
                        <div key={reason} className="flex items-center gap-2">
                          <RadioGroupItem id={`reason-${reason}`} value={reason} />
                          <Label htmlFor={`reason-${reason}`} className="capitalize">{reason}</Label>
                        </div>
                      ))}
                    </RadioGroup>
                  )} />
                </div>
                <div className="grid gap-1.5">
                  <Label htmlFor="consume-notes">Notes</Label>
                  <Textarea id="consume-notes" rows={2} {...form.register("notes", { setValueAs: blankToNull })} />
                </div>
                <FieldError message={linkError ?? undefined} />
              </DialogBody>
              <DialogFooter>
                <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
                <Button type="submit" loading={consume.isPending}>Record use</Button>
              </DialogFooter>
            </form>
          )}
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
