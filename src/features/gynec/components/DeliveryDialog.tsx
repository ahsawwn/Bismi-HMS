import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { DatePicker } from "@/shared/components/ui/date-picker";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { recordDelivery } from "../api/gynecApi";
import { useGynecMutation } from "../hooks/useGynec";
import { DELIVERY_TYPES, OUTCOMES } from "../lib/labels";
import { deliveryFormSchema, type DeliveryForm, type DeliveryFormValues } from "../schemas/gynecForms";
import type { PregnancyDetail } from "../schemas/gynecSchema";
import { ChoiceField, NumberField, TextField } from "./fields";

const NONE = "none";

/** Records the birth and closes the pregnancy as delivered. A C-section links its OT record. */
export function DeliveryDialog({ detail, onClose }: { detail: PregnancyDetail; onClose: () => void }) {
  const form = useForm<DeliveryForm, unknown, DeliveryFormValues>({
    resolver: zodResolver(deliveryFormSchema),
    defaultValues: {
      deliveryDate: null, deliveryType: "svd", outcome: "live_birth", babyWeightGrams: "", apgar1min: "", apgar5min: "",
      sex: null, surgeryId: null, complications: "", bloodLossMl: "", notes: "",
    },
  });
  const mutation = useGynecMutation((v: DeliveryFormValues) => recordDelivery(detail.pregnancy.id, v));
  const guard = useGuardedClose(form.formState.isDirty, onClose);
  const submit = form.handleSubmit((values) =>
    mutation.mutate(values, {
      onSuccess: () => { toast.success("Delivery recorded"); onClose(); },
      onError: (error) => toast.error(error.message),
    }),
  );
  const e = form.formState.errors;
  const surgeries = detail.surgeries.filter((s) => s.status !== "cancelled");

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent {...guard.contentProps} preventClose={mutation.isPending}>
          <DialogHeader>
            <DialogTitle>Record delivery</DialogTitle>
            <DialogDescription>{detail.pregnancy.obstetricCode}. The pregnancy is closed as delivered.</DialogDescription>
          </DialogHeader>
          <form onSubmit={submit}>
            <DialogBody className="space-y-4">
              <FormErrorBanner mutation={mutation} />
              <div className="grid gap-3 sm:grid-cols-3">
                <div className="grid gap-1.5">
                  <Label htmlFor="delivery-date">Date</Label>
                  <Controller control={form.control} name="deliveryDate" render={({ field }) => (
                    <DatePicker id="delivery-date" value={field.value} onChange={field.onChange} maxDate="today" placeholder="Today" clearable />
                  )} />
                </div>
                <ChoiceField control={form.control} name="deliveryType" label="Delivery type" options={Object.keys(DELIVERY_TYPES)} labels={DELIVERY_TYPES} />
                <ChoiceField control={form.control} name="outcome" label="Outcome" options={Object.keys(OUTCOMES)} labels={OUTCOMES} />
                <NumberField register={form.register} name="babyWeightGrams" label="Baby weight" unit="g" step="1" error={e.babyWeightGrams?.message} />
                <NumberField register={form.register} name="apgar1min" label="Apgar 1 min" step="1" error={e.apgar1min?.message} />
                <NumberField register={form.register} name="apgar5min" label="Apgar 5 min" step="1" error={e.apgar5min?.message} />
                <ChoiceField control={form.control} name="sex" label="Sex" options={["male", "female", "ambiguous"]} />
                <NumberField register={form.register} name="bloodLossMl" label="Blood loss" unit="ml" step="1" error={e.bloodLossMl?.message} />
                <div className="grid gap-1.5">
                  <Label htmlFor="delivery-surgery">OT record</Label>
                  <Controller control={form.control} name="surgeryId" render={({ field }) => (
                    <Select value={field.value ? String(field.value) : NONE} onValueChange={(v) => field.onChange(v === NONE ? null : Number(v))}>
                      <SelectTrigger id="delivery-surgery" className="w-full"><SelectValue /></SelectTrigger>
                      <SelectContent>
                        <SelectItem value={NONE}>None</SelectItem>
                        {surgeries.map((s) => (
                          <SelectItem key={s.id} value={String(s.id)}>{s.procedureName} · {s.scheduledDate}</SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  )} />
                </div>
              </div>
              <TextField register={form.register} name="complications" label="Complications" rows={2} />
              <TextField register={form.register} name="notes" label="Notes" rows={2} />
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={mutation.isPending}>Record delivery</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
