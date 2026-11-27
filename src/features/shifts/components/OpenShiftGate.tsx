import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { format } from "date-fns";
import { Clock4 } from "lucide-react";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, moneyInputOptions } from "@/shared/components/ui/money-input";
import { RadioGroup, RadioGroupItem } from "@/shared/components/ui/radio-group";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useOpenShift } from "../hooks/useShifts";
import { openShiftSchema, type OpenShiftInput } from "../schemas/shiftSchema";

const defaults: OpenShiftInput = {
  shiftType: "morning",
  businessDate: format(new Date(), "yyyy-MM-dd"),
  openedBy: null,
  openingCashPaise: 0,
};

const shiftOptions = [
  { value: "morning", label: "Morning" },
  { value: "evening", label: "Evening" },
  { value: "night", label: "Night" },
] as const;

export function OpenShiftGate() {
  const openShift = useOpenShift();
  const { canViewBilling } = usePermissions();
  const [submitted, setSubmitted] = useState(false);
  const form = useForm<OpenShiftInput>({ resolver: zodResolver(openShiftSchema), defaultValues: defaults });
  const { control, register, formState } = form;

  const onSubmit = form.handleSubmit((values) => {
    setSubmitted(true);
    openShift.mutate(values, {
      onSuccess: () => toast.success("Shift opened"),
      onError: (error) => {
        setSubmitted(false);
        toast.error(error.message);
      },
    });
  });

  return (
    <div className="flex min-h-screen items-center justify-center bg-muted/40 p-6">
      <div className="w-full max-w-md space-y-6 rounded-xl border bg-background p-8 shadow-sm">
        <div className="flex flex-col items-center gap-3 text-center">
          <div className="rounded-full bg-primary/10 p-4 text-primary">
            <Clock4 className="size-7" aria-hidden="true" />
          </div>
          <div className="space-y-1">
            <h1 className="text-xl font-semibold">Open a shift to continue</h1>
            <p className="text-sm text-muted-foreground">
              All visits and expenses belong to one active shift.
            </p>
          </div>
        </div>

        <form onSubmit={onSubmit} className="space-y-5">
          <div className="space-y-2">
            <Label>Shift type</Label>
            <Controller
              control={control}
              name="shiftType"
              render={({ field }) => (
                <RadioGroup
                  value={field.value}
                  onValueChange={(value) => field.onChange(value)}
                  className="grid grid-cols-3 gap-2"
                >
                  {shiftOptions.map((option) => (
                    <Label
                      key={option.value}
                      htmlFor={`shift-${option.value}`}
                      className="flex cursor-pointer items-center gap-2 rounded-md border p-3 text-sm font-normal has-[:checked]:border-primary has-[:checked]:bg-primary/5"
                    >
                      <RadioGroupItem value={option.value} id={`shift-${option.value}`} />
                      {option.label}
                    </Label>
                  ))}
                </RadioGroup>
              )}
            />
          </div>

          <div className="space-y-2">
            <Label htmlFor="shift-date">Business date</Label>
            <Input id="shift-date" type="date" {...register("businessDate")} />
            {formState.errors.businessDate && (
              <p role="alert" className="text-xs text-destructive">
                {formState.errors.businessDate.message}
              </p>
            )}
          </div>

          {canViewBilling ? (
            <div className="space-y-2">
              <Label htmlFor="opening-cash">Opening cash (PKR)</Label>
              <MoneyInput
                id="opening-cash"
                {...register("openingCashPaise", moneyInputOptions())}
              />
              {formState.errors.openingCashPaise && (
                <p role="alert" className="text-xs text-destructive">
                  {formState.errors.openingCashPaise.message}
                </p>
              )}
            </div>
          ) : (
            <input type="hidden" {...register("openingCashPaise")} />
          )}

          <Button type="submit" className="w-full" disabled={submitted || openShift.isPending}>
            {submitted || openShift.isPending ? "Opening…" : "Open shift"}
          </Button>
        </form>
      </div>
    </div>
  );
}

export function OpenShiftGateSkeleton() {
  return (
    <div className="flex min-h-screen items-center justify-center p-6">
      <div className="w-full max-w-md space-y-4 rounded-xl border p-8">
        <Skeleton className="mx-auto size-12 rounded-full" />
        <Skeleton className="mx-auto h-6 w-56" />
        <Skeleton className="mx-auto h-4 w-72" />
        <Skeleton className="h-10 w-full" />
        <Skeleton className="h-10 w-full" />
        <Skeleton className="h-10 w-full" />
      </div>
    </div>
  );
}
