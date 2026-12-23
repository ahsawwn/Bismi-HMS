import { useState } from "react";
import { format } from "date-fns";
import { Clock4, TriangleAlert } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { useCashierShift } from "../hooks/useShiftOversight";
import { OpenShiftForm } from "./OpenShiftForm";

export function cashierName(cashier: { fullName: string | null; username: string }): string {
  return cashier.fullName?.trim() || cashier.username;
}

export function utcClock(value: string): string {
  return format(new Date(`${value.replace(" ", "T")}Z`), "h:mm a");
}

/**
 * Admins browse without a shift. Money still needs one: with a cashier on duty
 * it posts to that shift, otherwise it is refused until a shift is opened.
 */
export function AdminNoShiftBanner() {
  const [opening, setOpening] = useState(false);
  const cashier = useCashierShift();
  const onDuty = cashier.data && !cashier.data.own ? cashier.data : null;

  return (
    <div
      role="status"
      className="mb-6 max-md:mb-5 short:mb-4 flex flex-wrap items-center gap-x-4 gap-y-2 rounded-xl border border-amber-500/40 bg-amber-500/10 px-4 py-2.5 text-sm short:py-1.5"
    >
      <TriangleAlert className="size-4 shrink-0 text-amber-600 dark:text-amber-400" aria-hidden="true" />
      <span className="min-w-0 flex-1">
        {onDuty ? (
          <>
            No shift of your own — payments you take go to{" "}
            <span className="font-medium">{cashierName(onDuty)}</span>'s shift (opened{" "}
            <span className="tabular">{utcClock(onDuty.openedAt)}</span>).
          </>
        ) : (
          <>No shift open — money actions disabled until you open a shift.</>
        )}
      </span>
      <Button size="sm" variant="outline" onClick={() => setOpening(true)}>
        <Clock4 /> Open Shift
      </Button>
      <Dialog open={opening} onOpenChange={setOpening}>
        <DialogContent size="sm">
          <DialogHeader>
            <DialogTitle>Open a shift</DialogTitle>
            <DialogDescription>Your payments and expenses will post to your own shift.</DialogDescription>
          </DialogHeader>
          <DialogBody>
            {opening && <OpenShiftForm onOpened={() => setOpening(false)} />}
          </DialogBody>
        </DialogContent>
      </Dialog>
    </div>
  );
}
