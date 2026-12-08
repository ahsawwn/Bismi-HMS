import { useForm, useWatch } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { OtpField } from "@/features/attendance/components/OtpField";
import { formatWorked } from "@/features/attendance/lib/time";
import { canAccess, FINANCE_ROLES } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import {
  AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
  AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, paiseFromRupees } from "@/shared/components/ui/money-input";
import { useCloseShift } from "../hooks/useShifts";
import { useCloseOrphanedShift } from "../hooks/useShiftRecovery";
import {
  closeShiftFormSchema,
  type CloseShiftFormValues,
  type ShiftContext,
} from "../schemas/shiftSchema";
import { CloseShiftSummary } from "./CloseShiftSummary";
import { FormMessage } from "@/shared/components/ui/form";

/**
 * Close-shift form. Admin closes directly; reception (and anyone else allowed
 * to close) must enter a code another staff member generated for them.
 * `recover` closes through `close_orphaned_shift` (audited as a recovery).
 */
export function CloseShiftDialog({
  shift, onDone, recover = false,
}: { shift: ShiftContext; onDone: () => void; recover?: boolean }) {
  const { user } = useAuth();
  const needsOtp = user?.role !== "admin";
  // The drawer summary is a finance read; pharmacy closes without it.
  const showsCash = canAccess(user?.role, FINANCE_ROLES);
  const plainClose = useCloseShift();
  const recoveryClose = useCloseOrphanedShift();
  const closeShift = recover ? recoveryClose : plainClose;
  const form = useForm<CloseShiftFormValues>({
    resolver: zodResolver(closeShiftFormSchema(needsOtp)),
    defaultValues: {
      actualCashRupees: "",
      notes: null,
      otpCode: needsOtp ? "" : null,
    },
  });
  const { register, formState, control } = form;
  const counted = useWatch({ control, name: "actualCashRupees" });

  const onSubmit = form.handleSubmit((values) => {
    const cash = paiseFromRupees(values.actualCashRupees);
    const callbacks = {
      onSuccess: () => {
        toast.success("Shift closed");
        onDone();
      },
      onError: (error: Error) => toast.error(error.message),
    };
    if (recover) {
      recoveryClose.mutate(
        {
          shiftId: shift.id,
          closingCashPaise: cash,
          otpCode: values.otpCode ?? null,
          adminOverride: false,
          notes: values.notes,
        },
        callbacks,
      );
    } else {
      plainClose.mutate(
        { shiftId: shift.id, actualCashPaise: cash, notes: values.notes, otpCode: values.otpCode },
        callbacks,
      );
    }
  });

  return (
    <AlertDialogContent>
      <form onSubmit={onSubmit}>
        <AlertDialogHeader>
          <AlertDialogTitle>Close this shift?</AlertDialogTitle>
          <AlertDialogDescription>
            Closing is irreversible. Any visit still open will prevent the shift from closing.
            {needsOtp && " Closing also checks you out."}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <div className="max-h-[60vh] space-y-4 overflow-y-auto py-4">
          <div className="rounded-md border p-3 text-sm">
            <p>
              Active for <span className="tabular font-medium">{formatWorked(shift.workedMinutes)}</span>
              {", "}paused {shift.pauseCount} {shift.pauseCount === 1 ? "time" : "times"}
              {shift.status === "paused" && " (paused now)"}.
            </p>
            {shift.lateMinutes > 0 && (
              <p className="mt-1 text-muted-foreground">Opened {shift.lateMinutes} min late today.</p>
            )}
          </div>
          {showsCash && (
            <CloseShiftSummary
              shiftId={shift.id}
              countedPaise={counted.trim() === "" ? null : paiseFromRupees(counted)}
            />
          )}
          <div className="space-y-2">
            <Label htmlFor="actual-cash">Actual cash counted (PKR)</Label>
            <MoneyInput id="actual-cash" {...register("actualCashRupees")} />
            {formState.errors.actualCashRupees && (
              <FormMessage>
                {formState.errors.actualCashRupees.message}
              </FormMessage>
            )}
          </div>
          <div className="space-y-2">
            <Label htmlFor="close-notes">Notes (optional)</Label>
            <Input id="close-notes" placeholder="Cash short by Rs 20" {...register("notes")} />
          </div>
          {needsOtp && (
            <OtpField
              id="close-otp"
              registration={register("otpCode")}
              error={formState.errors.otpCode?.message}
            />
          )}
        </div>
        <AlertDialogFooter>
          <AlertDialogCancel type="button">Cancel</AlertDialogCancel>
          <Button type="submit" loading={closeShift.isPending}>
            {closeShift.isPending ? "Closing…" : "Close shift"}
          </Button>
        </AlertDialogFooter>
      </form>
    </AlertDialogContent>
  );
}
