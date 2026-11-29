import { useEffect, useMemo, useState } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { format } from "date-fns";
import { Clock4 } from "lucide-react";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { Button } from "@/shared/components/ui/button";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, moneyInputOptions } from "@/shared/components/ui/money-input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useOpenShift, useShiftDefinitions } from "../hooks/useShifts";
import { openShiftSchema, type OpenShiftInput } from "../schemas/shiftSchema";
import { ShiftTypePicker } from "./ShiftTypePicker";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";

const defaults: OpenShiftInput = {
  shiftType: "",
  businessDate: format(new Date(), "yyyy-MM-dd"),
  openedBy: null,
  openingCashPaise: 0,
};

export function OpenShiftGate() {
  const openShift = useOpenShift();
  const definitions = useShiftDefinitions();
  const { canViewBilling } = usePermissions();
  const [submitted, setSubmitted] = useState(false);
  const activeDefinitions = useMemo(
    () => definitions.data?.filter((item) => item.active) ?? [],
    [definitions.data]
  );
  const form = useForm<OpenShiftInput>({
    resolver: zodResolver(openShiftSchema),
    defaultValues: defaults,
  });
  const { control, register, formState } = form;

  useEffect(() => {
    if (!form.getValues("shiftType") && activeDefinitions.length > 0) {
      form.setValue("shiftType", activeDefinitions[0]?.code ?? "", { shouldDirty: false });
    }
  }, [activeDefinitions, form]);

  const onSubmit = form.handleSubmit((values) => {
    if (activeDefinitions.length === 0) return;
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
      <div className="w-full max-w-md space-y-6 rounded-lg border bg-card p-8">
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
            <ShiftTypePicker
              control={control}
              definitions={activeDefinitions}
              isPending={definitions.isPending}
              isError={definitions.isError}
              errorMessage={definitions.error?.message}
            />
          </div>

          <div className="space-y-2">
            <Label htmlFor="shift-date">Business date</Label>
            <ControlledDatePicker id="shift-date" control={control} name="businessDate" empty="" />
            {formState.errors.businessDate && (
              <p role="alert" className="mt-1.5 text-sm text-destructive">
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
                <p role="alert" className="mt-1.5 text-sm text-destructive">
                  {formState.errors.openingCashPaise.message}
                </p>
              )}
            </div>
          ) : (
            <input type="hidden" {...register("openingCashPaise")} />
          )}

          <Button
            type="submit"
            className="w-full"
            disabled={submitted || openShift.isPending || activeDefinitions.length === 0}
          >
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
