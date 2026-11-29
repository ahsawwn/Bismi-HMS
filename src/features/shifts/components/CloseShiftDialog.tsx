import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { OtpField } from "@/features/attendance/components/OtpField";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import {
  AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
  AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, moneyInputOptions } from "@/shared/components/ui/money-input";
import { useActiveShift, useCloseShift } from "../hooks/useShifts";
import {
  closeShiftFormSchema,
  type CloseShiftInput,
  type ShiftContext,
} from "../schemas/shiftSchema";

/**
 * Close-shift form. Admin closes directly; reception (and anyone else allowed
 * to close) must enter a code another staff member generated for them.
 */
export function CloseShiftDialog({ shift, onDone }: { shift: ShiftContext; onDone: () => void }) {
  const { user } = useAuth();
  const needsOtp = user?.role !== "admin";
  const closeShift = useCloseShift();
  const activeShift = useActiveShift();
  const form = useForm<CloseShiftInput>({
    resolver: zodResolver(closeShiftFormSchema(needsOtp)),
    defaultValues: {
      shiftId: shift.id,
      actualCashPaise: activeShift.data?.openingCashPaise ?? 0,
      notes: null,
      otpCode: needsOtp ? "" : null,
    },
  });
  const { register, formState } = form;

  const onSubmit = form.handleSubmit((values) =>
    closeShift.mutate(values, {
      onSuccess: () => {
        toast.success("Shift closed");
        onDone();
      },
      onError: (error) => toast.error(error.message),
    })
  );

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
        <div className="space-y-4 py-4">
          <div className="space-y-2">
            <Label htmlFor="actual-cash">Actual cash counted (PKR)</Label>
            <MoneyInput
              id="actual-cash"
              {...register("actualCashPaise", moneyInputOptions())}
            />
            {formState.errors.actualCashPaise && (
              <p role="alert" className="mt-1.5 text-sm text-destructive">
                {formState.errors.actualCashPaise.message}
              </p>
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
