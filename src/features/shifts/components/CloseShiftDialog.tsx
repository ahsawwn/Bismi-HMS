import { useState } from "react";
import { useForm, useWatch } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { useQrSettings } from "@/features/attendance/hooks/useQrAttendance";
import { formatWorked } from "@/features/attendance/lib/time";
import { canAccess, FINANCE_ROLES } from "@/features/auth/lib/roles";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import {
  AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
  AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { FormMessage } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, paiseFromRupees } from "@/shared/components/ui/money-input";
import { useCloseShift } from "../hooks/useShifts";
import { useCloseOrphanedShift } from "../hooks/useShiftRecovery";
import {
  closeShiftFormSchema,
  type CloseProof,
  type CloseShiftFormValues,
  type ShiftContext,
} from "../schemas/shiftSchema";
import { CloseShiftProof } from "./CloseShiftProof";
import { CloseShiftSummary } from "./CloseShiftSummary";

/**
 * Close-shift form. Admin closes directly; everyone else proves they are at
 * reception with the attendance station's code (or a reception OTP while QR
 * attendance is off / its OTP fallback is on), or asks an admin to override.
 * `recover` closes through `close_orphaned_shift` (audited as a recovery).
 */
export function CloseShiftDialog({
  shift, onDone, recover = false,
}: { shift: ShiftContext; onDone: () => void; recover?: boolean }) {
  const { user } = useAuth();
  // Reception closes by button — no QR/OTP proof (Part A); every other
  // non-admin role still proves presence.
  const needsProof = user?.role !== "admin" && user?.role !== "reception";
  const qr = useQrSettings();
  const qrOn = qr.data?.enabled !== false;
  const [chosen, setChosen] = useState<CloseProof>(null);
  const proof: CloseProof = !needsProof ? null : (chosen ?? (qrOn ? "qr" : "otp"));
  // The drawer summary is a finance read; pharmacy closes without it.
  const showsCash = canAccess(user?.role, FINANCE_ROLES);
  const plainClose = useCloseShift();
  const recoveryClose = useCloseOrphanedShift();
  const closeShift = recover ? recoveryClose : plainClose;
  const form = useForm<CloseShiftFormValues>({
    resolver: zodResolver(closeShiftFormSchema(proof)),
    defaultValues: { actualCashRupees: "", notes: null, otpCode: null, qrCode: null },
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
          otpCode: proof === "otp" ? (values.otpCode ?? null) : null,
          qrCode: proof === "qr" ? (values.qrCode ?? null) : null,
          adminOverride: false,
          notes: values.notes,
        },
        callbacks,
      );
    } else {
      plainClose.mutate(
        {
          shiftId: shift.id,
          actualCashPaise: cash,
          notes: values.notes,
          otpCode: proof === "otp" ? values.otpCode : null,
          qrCode: proof === "qr" ? values.qrCode : null,
        },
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
            {needsProof && " Closing also checks you out."}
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
              <FormMessage>{formState.errors.actualCashRupees.message}</FormMessage>
            )}
          </div>
          <div className="space-y-2">
            <Label htmlFor="close-notes">Notes (optional)</Label>
            <Input id="close-notes" placeholder="Cash short by Rs 20" {...register("notes")} />
          </div>
          <CloseShiftProof
            proof={proof}
            otpFallback={qr.data?.otpFallback === true}
            onProofChange={setChosen}
            register={register}
            errors={formState.errors}
            countedPaise={counted.trim() === "" ? null : paiseFromRupees(counted)}
            onOverrideSent={onDone}
          />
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
