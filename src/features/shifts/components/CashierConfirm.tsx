import { useState, type ReactNode } from "react";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import { useCashierShift } from "../hooks/useShiftOversight";
import { cashierName } from "./AdminNoShiftBanner";

const dismissKey = (userId: number, shiftId: number) => `cashierConfirm.skip.${userId}.${shiftId}`;

/**
 * An admin without a shift takes money into the cashier's shift. Ask once
 * (per cashier shift and browser session, unless "don't ask again" is left
 * off); with nobody on duty, refuse up front. Everyone else passes straight through.
 */
export function useCashierConfirm(): { guard: (run: () => void) => void; dialog: ReactNode } {
  const { user } = useAuth();
  const isAdmin = user?.role === "admin";
  const cashier = useCashierShift(isAdmin);
  const [pending, setPending] = useState<(() => void) | null>(null);
  const [skip, setSkip] = useState(false);
  const other = cashier.data && !cashier.data.own ? cashier.data : null;

  function guard(run: () => void) {
    if (!isAdmin || !user || cashier.data?.own) return run();
    if (!other) {
      toast.error("Open a shift to record payments");
      return;
    }
    if (sessionStorage.getItem(dismissKey(user.id, other.shiftId))) return run();
    setSkip(false);
    setPending(() => run);
  }

  function proceed() {
    if (skip && user && other) sessionStorage.setItem(dismissKey(user.id, other.shiftId), "1");
    const run = pending;
    setPending(null);
    run?.();
  }

  const dialog = (
    <AlertDialog open={pending !== null} onOpenChange={(open) => !open && setPending(null)}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Record under another shift?</AlertDialogTitle>
          <AlertDialogDescription>
            This payment will be recorded under {other ? cashierName(other) : "the cashier"}&rsquo;s
            shift. Continue?
          </AlertDialogDescription>
        </AlertDialogHeader>
        <Label className="flex items-center gap-2 font-normal">
          <Checkbox checked={skip} onCheckedChange={(checked) => setSkip(checked === true)} />
          Don&rsquo;t ask again for this session
        </Label>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction onClick={proceed}>Continue</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
  return { guard, dialog };
}
