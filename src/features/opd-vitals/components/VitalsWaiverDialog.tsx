import { useState } from "react";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormMessage } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";

const MIN_LENGTH = 10;

/** Admin-only override for a genuine emergency; the reason is always audited
 * (`vitals.waived`), never silent. */
export function VitalsWaiverDialog({
  open,
  pending,
  onConfirm,
  onClose,
}: {
  open: boolean;
  pending: boolean;
  onConfirm: (reason: string) => void;
  onClose: () => void;
}) {
  const [reason, setReason] = useState("");
  const tooShort = reason.trim().length > 0 && reason.trim().length < MIN_LENGTH;
  const valid = reason.trim().length >= MIN_LENGTH;

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) {
          setReason("");
          onClose();
        }
      }}
    >
      <DialogContent size="confirm">
        <DialogHeader>
          <DialogTitle>Complete without vitals</DialogTitle>
          <DialogDescription>
            This skips the vitals requirement for this consult only. It is logged to the audit
            trail — use it only for a genuine emergency.
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <div className="space-y-1.5">
            <Label htmlFor="vitals-waiver-reason">Reason (at least {MIN_LENGTH} characters)</Label>
            <Textarea
              id="vitals-waiver-reason"
              rows={3}
              value={reason}
              onChange={(event) => setReason(event.target.value)}
              placeholder="e.g. Unconscious on arrival, taken straight to resuscitation"
              autoFocus
            />
            {tooShort && <FormMessage>At least {MIN_LENGTH} characters are required.</FormMessage>}
          </div>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="destructive"
            loading={pending}
            disabled={!valid || pending}
            onClick={() => onConfirm(reason.trim())}
          >
            Complete without vitals
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
