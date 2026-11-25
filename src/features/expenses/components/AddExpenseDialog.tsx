import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { format } from "date-fns";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { useActiveShift } from "@/features/shifts/hooks/useShifts";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useCreateExpense } from "../hooks/useExpenses";
import { createExpenseSchema, EXPENSE_CATEGORIES, type CreateExpenseInput } from "../schemas/expenseSchema";

const defaultValues: CreateExpenseInput = {
  shiftId: null,
  category: "other",
  description: "",
  amountPaise: 0,
  spentOn: format(new Date(), "yyyy-MM-dd"),
};

function FieldError({ message }: { message?: string }) {
  return message ? <p role="alert" className="text-xs text-destructive">{message}</p> : null;
}

export function AddExpenseDialog() {
  const [open, setOpen] = useState(false);
  const [linkToShift, setLinkToShift] = useState(false);
  const activeShift = useActiveShift();
  const createExpense = useCreateExpense();
  const form = useForm<CreateExpenseInput>({
    resolver: zodResolver(createExpenseSchema),
    defaultValues,
  });

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      form.reset(defaultValues);
      createExpense.reset();
      setLinkToShift(false);
    }
  }

  const onSubmit = form.handleSubmit((values) => {
    if (linkToShift && !activeShift.data) {
      toast.error("There is no active shift to link this expense to");
      return;
    }
    createExpense.mutate(
      { ...values, shiftId: linkToShift ? activeShift.data?.id ?? null : null },
      {
        onSuccess: () => {
          toast.success("Expense recorded");
          handleOpenChange(false);
        },
        onError: (error) => toast.error(error.message),
      }
    );
  });

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger asChild>
        <Button size="sm">
          <Plus /> Add expense
        </Button>
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Add expense</DialogTitle>
          <DialogDescription>Record a hospital expense in Pakistani rupees.</DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="expense-category">Category</Label>
            <Controller
              control={form.control}
              name="category"
              render={({ field }) => (
                <Select
                  value={field.value}
                  onValueChange={(value) =>
                    field.onChange(value as CreateExpenseInput["category"])
                  }
                >
                  <SelectTrigger id="expense-category">
                    <SelectValue placeholder="Select a category" />
                  </SelectTrigger>
                  <SelectContent>
                    {EXPENSE_CATEGORIES.map((category) => (
                      <SelectItem key={category} value={category}>
                        {category.charAt(0).toUpperCase() + category.slice(1)}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
            <FieldError message={form.formState.errors.category?.message} />
          </div>

          <div className="space-y-2">
            <Label htmlFor="expense-description">Description</Label>
            <Input
              id="expense-description"
              placeholder="e.g. July electricity bill"
              aria-invalid={Boolean(form.formState.errors.description)}
              {...form.register("description")}
            />
            <FieldError message={form.formState.errors.description?.message} />
          </div>

          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="expense-amount">Amount (PKR)</Label>
              <Input
                id="expense-amount"
                type="number"
                min="0"
                step="0.01"
                aria-invalid={Boolean(form.formState.errors.amountPaise)}
                {...form.register("amountPaise", {
                  setValueAs: (value) => Math.round(Number(value) * 100),
                })}
              />
              <FieldError message={form.formState.errors.amountPaise?.message} />
            </div>
            <div className="space-y-2">
              <Label htmlFor="expense-date">Date</Label>
              <Input
                id="expense-date"
                type="date"
                aria-invalid={Boolean(form.formState.errors.spentOn)}
                {...form.register("spentOn")}
              />
              <FieldError message={form.formState.errors.spentOn?.message} />
            </div>
          </div>

          <label className="flex items-center gap-2 text-sm">
            <Checkbox
              checked={linkToShift}
              disabled={!activeShift.data}
              onCheckedChange={(checked) => setLinkToShift(checked === true)}
            />
            Link to active shift ({activeShift.data?.businessDate ?? "none"})
          </label>

          {createExpense.isError && (
            <p role="alert" className="text-sm text-destructive">
              {createExpense.error.message}
            </p>
          )}

          <DialogFooter>
            <Button
              type="button"
              variant="outline"
              onClick={() => handleOpenChange(false)}
            >
              Cancel
            </Button>
            <Button type="submit" disabled={createExpense.isPending}>
              {createExpense.isPending ? "Saving…" : "Save expense"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
