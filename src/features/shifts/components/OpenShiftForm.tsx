import { useEffect, useMemo, useState } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { format } from "date-fns";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { Button } from "@/shared/components/ui/button";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, moneyInputOptions } from "@/shared/components/ui/money-input";
import { useOpenShift, useShiftDefinitions, shiftKeys } from "../hooks/useShifts";
import { alreadyOpenShift } from "../api/shiftRecoveryApi";
import { useQueryClient } from "@tanstack/react-query";
import { openShiftSchema, type OpenShiftInput } from "../schemas/shiftSchema";
import { ShiftTypePicker } from "./ShiftTypePicker";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";
import { FormMessage } from "@/shared/components/ui/form";

const defaults: OpenShiftInput = {
  shiftType: "",
  businessDate: format(new Date(), "yyyy-MM-dd"),
  openedBy: null,
  openingCashPaise: 0,
};

/** Shift type, business date and opening cash. Used by the gate and the admin banner. */
export function OpenShiftForm({ onOpened }: { onOpened?: () => void }) {
  const openShift = useOpenShift();
  const queryClient = useQueryClient();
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
      onSuccess: () => {
        toast.success("Shift opened");
        onOpened?.();
      },
      onError: (error) => {
        setSubmitted(false);
        // The server already holds a shift for this user: never just show the
        // refusal. Re-read the shift so the layout shows its real state
        // (running, paused → resume/close, orphaned → recovery screen).
        if (alreadyOpenShift(error)) {
          toast.info(error.message);
          void queryClient.invalidateQueries({ queryKey: shiftKeys.all });
          return;
        }
        toast.error(error.message);
      },
    });
  });

  return (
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
          <FormMessage>
            {formState.errors.businessDate.message}
          </FormMessage>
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
            <FormMessage>
              {formState.errors.openingCashPaise.message}
            </FormMessage>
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
  );
}
