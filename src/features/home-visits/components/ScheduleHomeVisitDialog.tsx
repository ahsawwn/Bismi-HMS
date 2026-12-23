import { useState } from "react";
import { Check, Home } from "lucide-react";

import { useActiveShift } from "@/features/shifts/hooks/useShifts";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/shared/components/ui/dialog";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import type { ScheduleHomeVisitResult } from "../schemas/homeVisitSchema";
import { ScheduleHomeVisitForm } from "./ScheduleHomeVisitForm";

/** Reception's dedicated home-visit flow — doctor and nurse are each
 * optional (the `NewVisitDialog` "Home visit" toggle still requires a
 * doctor, for a doctor going out right now). */
export function ScheduleHomeVisitDialog() {
  const [open, setOpen] = useState(false);
  const [result, setResult] = useState<ScheduleHomeVisitResult | null>(null);
  const [dirty, setDirty] = useState(false);
  const guard = useGuardedClose(dirty && !result, () => handleOpenChange(false));
  const activeShift = useActiveShift();

  function handleOpenChange(next: boolean) {
    setOpen(next);
    setDirty(false);
    if (!next) setResult(null);
  }

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? handleOpenChange(true) : guard.requestClose())}>
        <DialogTrigger asChild>
          <Button size="sm" variant="outline" disabled={!activeShift.data}>
            <Home /> Schedule home visit
          </Button>
        </DialogTrigger>
        <DialogContent size={result ? "sm" : "form"} className={result ? undefined : "sm:top-8 sm:translate-y-0"} {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>{result ? "Home visit scheduled" : "Schedule a home visit"}</DialogTitle>
            <DialogDescription>
              {result
                ? "The assigned doctor and/or nurse have been notified."
                : "Assign a doctor and/or a nurse — at least one is required. Neither gets a queue token; they are told through a task."}
            </DialogDescription>
          </DialogHeader>
          {result ? (
            <>
              <DialogBody>
                <p className="flex items-center gap-2 text-sm">
                  <Check className="size-4 text-primary" /> Scheduled for {result.patientName}.
                </p>
              </DialogBody>
              <DialogFooter>
                <Button type="button" variant="outline" onClick={() => setResult(null)}>
                  Schedule another
                </Button>
                <Button type="button" onClick={() => handleOpenChange(false)}>
                  Done
                </Button>
              </DialogFooter>
            </>
          ) : (
            <ScheduleHomeVisitForm
              onSuccess={setResult}
              onDirtyChange={setDirty}
              onCancel={guard.requestClose}
            />
          )}
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
