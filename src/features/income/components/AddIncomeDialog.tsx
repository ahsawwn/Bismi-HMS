import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { format } from "date-fns";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/shared/components/ui/dialog";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, moneyInputOptions } from "@/shared/components/ui/money-input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useCreateIncome } from "../hooks/useIncome";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";
import {
  createIncomeSchema,
  INCOME_PAYMENT_METHODS,
  INCOME_SOURCES,
  type CreateIncomeInput,
} from "../schemas/incomeSchema";
import { FieldError, FormErrorBanner } from "@/shared/components/ui/form";

const defaults: CreateIncomeInput = {
  source: "donation",
  description: "",
  amountPaise: 0,
  paymentMethod: "cash",
  receivedOn: format(new Date(), "yyyy-MM-dd"),
};


export function AddIncomeDialog() {
  const [open, setOpen] = useState(false);
  const createIncome = useCreateIncome();
  const form = useForm<CreateIncomeInput>({
    resolver: zodResolver(createIncomeSchema),
    defaultValues: defaults,
  });

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      form.reset(defaults);
      createIncome.reset();
    }
  }

  const onSubmit = form.handleSubmit((values) =>
    createIncome.mutate(values, {
      onSuccess: () => {
        toast.success("Income recorded");
        handleOpenChange(false);
      },
      onError: (error) => toast.error(error.message),
    })
  );

  const guard = useDirtyGuard(form, () => handleOpenChange(false));

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? handleOpenChange(true) : guard.requestClose())}>
        <DialogTrigger asChild>
          <Button size="sm"><Plus /> Add income</Button>
        </DialogTrigger>
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Add misc income</DialogTitle>
            <DialogDescription>
              Donations, grants, canteen sales, gift shop, interest — anything except patient charges.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={createIncome} />
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="income-source">Source</Label>
                  <Controller
                    control={form.control}
                    name="source"
                    render={({ field }) => (
                      <Select value={field.value} onValueChange={field.onChange}>
                        <SelectTrigger id="income-source"><SelectValue /></SelectTrigger>
                        <SelectContent>
                          {INCOME_SOURCES.map((source) => (
                            <SelectItem key={source} value={source}>
                              {source.replace(/\b\w/g, (letter) => letter.toUpperCase())}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    )}
                  />
                  <FieldError message={form.formState.errors.source?.message} />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="income-method">Payment method</Label>
                  <Controller
                    control={form.control}
                    name="paymentMethod"
                    render={({ field }) => (
                      <Select value={field.value} onValueChange={(value) => field.onChange(value as CreateIncomeInput["paymentMethod"])}>
                        <SelectTrigger id="income-method"><SelectValue /></SelectTrigger>
                        <SelectContent>
                          {INCOME_PAYMENT_METHODS.map((method) => (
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
              </div>
              <div className="space-y-2">
                <Label htmlFor="income-description">Description</Label>
                <Input id="income-description" placeholder="e.g. Friday donation box" {...form.register("description")} />
                <FieldError message={form.formState.errors.description?.message} />
              </div>
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="income-amount">Amount (PKR)</Label>
                  <MoneyInput id="income-amount" {...form.register("amountPaise", moneyInputOptions())} />
                  <FieldError message={form.formState.errors.amountPaise?.message} />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="income-date">Received on</Label>
                  <ControlledDatePicker id="income-date" control={form.control} name="receivedOn" empty="" maxDate="today" />
                  <FieldError message={form.formState.errors.receivedOn?.message} />
                </div>
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={createIncome.isPending}>
                {createIncome.isPending ? "Saving…" : "Save income"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
