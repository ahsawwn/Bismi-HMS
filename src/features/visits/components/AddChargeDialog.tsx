import { useState } from "react";
import { Controller, useForm, useWatch } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import {
  needsPhoneConfirmation, PAYMENT_METHODS, referencePlaceholder,
} from "@/features/payments/lib/methods";
import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput } from "@/shared/components/ui/money-input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useAddVisitCharge } from "../hooks/useVisits";
import { createChargeFormSchema, type CreateChargeFormValues } from "../schemas/visitSchema";

/** Phone payments need the QR and confirmation in CollectPaymentDialog. */
const PAID_NOW = PAYMENT_METHODS.filter((method) => !needsPhoneConfirmation(method.value));

const defaults: CreateChargeFormValues = {
  visitId: 0,
  category: "doctor_fee",
  description: "",
  amountRupees: 0,
  paidMethod: "cash",
  paidReference: null,
};

export function AddChargeDialog({ visitId }: { visitId: number }) {
  const [open, setOpen] = useState(false);
  const addCharge = useAddVisitCharge();
  const form = useForm<CreateChargeFormValues>({
    resolver: zodResolver(createChargeFormSchema),
    defaultValues: { ...defaults, visitId },
  });
  const { register, control, formState } = form;
  const paidMethod = useWatch({ control, name: "paidMethod" });

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      form.reset({ ...defaults, visitId });
      addCharge.reset();
    }
  }

  const onSubmit = form.handleSubmit((values) =>
    addCharge.mutate(
      {
        visitId,
        category: values.category,
        description: values.description,
        amountPaise: Math.round(values.amountRupees * 100),
        paidMethod: values.paidMethod,
        paidReference: values.paidReference?.trim() || null,
      },
      {
        onSuccess: () => {
          toast.success("Charge added");
          handleOpenChange(false);
        },
        onError: (error) => toast.error(error.message),
      }
    )
  );

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger asChild><Button size="sm"><Plus /> Add charge</Button></DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Add charge</DialogTitle>
          <DialogDescription>Amounts are stored in whole paisa internally.</DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label>Category</Label>
              <Controller
                control={control}
                name="category"
                render={({ field }) => (
                  <Select value={field.value} onValueChange={field.onChange}>
                    <SelectTrigger><SelectValue /></SelectTrigger>
                    <SelectContent>
                      <SelectItem value="doctor_fee">Doctor fee</SelectItem>
                      <SelectItem value="lab">Lab</SelectItem>
                      <SelectItem value="pharmacy">Pharmacy</SelectItem>
                      <SelectItem value="other">Other</SelectItem>
                    </SelectContent>
                  </Select>
                )}
              />
            </div>
            <div className="space-y-2">
              <Label>Payment</Label>
              <Controller
                control={control}
                name="paidMethod"
                render={({ field }) => (
                  <Select value={field.value ?? "unpaid"} onValueChange={field.onChange}>
                    <SelectTrigger><SelectValue /></SelectTrigger>
                    <SelectContent>
                      <SelectItem value="unpaid">Collect later</SelectItem>
                      {PAID_NOW.map((method) => (
                        <SelectItem key={method.value} value={method.value}>
                          Paid now · {method.label}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                )}
              />
            </div>
          </div>
          <div className="space-y-2">
            <Label htmlFor="charge-description">Description</Label>
            <Input id="charge-description" placeholder="Consultation" {...register("description")} />
            {formState.errors.description && <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.description.message}</p>}
          </div>
          <div className="space-y-2">
            <Label htmlFor="charge-amount">Amount (PKR)</Label>
            <MoneyInput id="charge-amount" {...register("amountRupees", { setValueAs: (value) => Number(value) })} />
            {formState.errors.amountRupees && <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.amountRupees.message}</p>}
          </div>
          {paidMethod && paidMethod !== "unpaid" && paidMethod !== "cash" && (
            <div className="space-y-2">
              <Label htmlFor="charge-reference">Reference</Label>
              <Input
                id="charge-reference"
                maxLength={100}
                placeholder={referencePlaceholder(paidMethod)}
                {...register("paidReference")}
              />
            </div>
          )}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => handleOpenChange(false)}>Cancel</Button>
            <Button type="submit" loading={addCharge.isPending}>{addCharge.isPending ? "Adding…" : "Add charge"}</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
