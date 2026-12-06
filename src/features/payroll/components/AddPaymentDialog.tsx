import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { format } from "date-fns";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { useStaff } from "@/features/staff/hooks/useStaff";
import type { Staff } from "@/features/staff/schemas/staffSchema";
import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/shared/components/ui/dialog";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, moneyInputOptions } from "@/shared/components/ui/money-input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { formatMonth } from "@/shared/lib/utils";
import { useCreateSalaryPayment } from "../hooks/usePayroll";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";
import {
  createSalaryPaymentSchema,
  PAYMENT_METHODS,
  type CreateSalaryPaymentInput,
} from "../schemas/payrollSchema";
import { FieldError, FormErrorBanner } from "@/shared/components/ui/form";


const emptyToNull = (value: unknown) => (value === "" || value === null || value === undefined ? null : String(value));

export function AddPaymentDialog({ month }: { month: string }) {
  const [open, setOpen] = useState(false);
  const staff = useStaff();
  const createPayment = useCreateSalaryPayment();
  const activeStaff = (staff.data ?? []).filter((member) => member.active);

  const defaults = (): CreateSalaryPaymentInput => ({
    staffId: 0,
    month,
    amountPaise: 0,
    paidOn: format(new Date(), "yyyy-MM-dd"),
    paymentMethod: "cash",
    notes: null,
  });

  const form = useForm<CreateSalaryPaymentInput>({
    resolver: zodResolver(createSalaryPaymentSchema),
    defaultValues: defaults(),
  });

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      form.reset(defaults());
      createPayment.reset();
    }
  }

  const onSubmit = form.handleSubmit((values) =>
    createPayment.mutate(values, {
      onSuccess: () => {
        toast.success("Salary payment recorded");
        handleOpenChange(false);
      },
      onError: (error) => toast.error(error.message),
    })
  );

  function selectStaff(member: Staff) {
    form.setValue("staffId", member.id, { shouldValidate: true });
    form.setValue("amountPaise", member.monthlySalaryPaise, { shouldValidate: true });
  }

  const guard = useDirtyGuard(form, () => handleOpenChange(false));

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? handleOpenChange(true) : guard.requestClose())}>
        <DialogTrigger asChild>
          <Button size="sm"><Plus /> Record payment</Button>
        </DialogTrigger>
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Record salary payment</DialogTitle>
            <DialogDescription>
              Payroll for {formatMonth(month)}. One payment per staff member per month.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={createPayment} />
              <div className="space-y-2">
                <Label htmlFor="payment-staff">Staff member</Label>
                <Controller
                  control={form.control}
                  name="staffId"
                  render={({ field }) => (
                    <Select
                      value={field.value ? String(field.value) : ""}
                      onValueChange={(value) => {
                        const member = activeStaff.find((item) => item.id === Number(value));
                        if (member) selectStaff(member);
                      }}
                    >
                      <SelectTrigger id="payment-staff"><SelectValue placeholder="Select staff" /></SelectTrigger>
                      <SelectContent>
                        {activeStaff.map((member) => (
                          <SelectItem key={member.id} value={String(member.id)}>
                            {member.name} · {member.role}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  )}
                />
                <FieldError message={form.formState.errors.staffId?.message} />
              </div>
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="payment-amount">Amount (PKR)</Label>
                  <MoneyInput id="payment-amount" {...form.register("amountPaise", moneyInputOptions())} />
                  <FieldError message={form.formState.errors.amountPaise?.message} />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="payment-date">Paid on</Label>
                  <ControlledDatePicker id="payment-date" control={form.control} name="paidOn" empty="" />
                  <FieldError message={form.formState.errors.paidOn?.message} />
                </div>
              </div>
              <div className="space-y-2">
                <Label htmlFor="payment-method">Payment method</Label>
                <Controller
                  control={form.control}
                  name="paymentMethod"
                  render={({ field }) => (
                    <Select value={field.value} onValueChange={field.onChange}>
                      <SelectTrigger id="payment-method"><SelectValue /></SelectTrigger>
                      <SelectContent>
                        {PAYMENT_METHODS.map((method) => (
                          <SelectItem key={method} value={method}>
                            {method.charAt(0).toUpperCase() + method.slice(1)}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  )}
                />
                <FieldError message={form.formState.errors.paymentMethod?.message} />
              </div>
              <div className="space-y-2">
                <Label htmlFor="payment-notes">Notes (optional)</Label>
                <Input id="payment-notes" {...form.register("notes", { setValueAs: emptyToNull })} />
                <FieldError message={form.formState.errors.notes?.message} />
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={createPayment.isPending}>
                {createPayment.isPending ? "Saving…" : "Record payment"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
