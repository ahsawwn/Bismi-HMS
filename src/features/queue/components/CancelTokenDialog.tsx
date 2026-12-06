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
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { cancelTokenInputSchema, type VisitToken } from "../schemas/queueSchema";
import { FormMessage } from "@/shared/components/ui/form";

interface CancelTokenDialogProps {
  token: VisitToken | null;
  pending: boolean;
  onConfirm: (reason: string) => void;
  onClose: () => void;
}

export function CancelTokenDialog({
  token,
  pending,
  onConfirm,
  onClose,
}: CancelTokenDialogProps) {
  const [reason, setReason] = useState("");
  const parsed = cancelTokenInputSchema.safeParse({ id: token?.id ?? 0, reason });
  const message = !parsed.success ? parsed.error.issues[0]?.message : null;

  return (
    <Dialog
      open={token !== null}
      onOpenChange={(open) => {
        if (!open) {
          setReason("");
          onClose();
        }
      }}
    >
      <DialogContent size="confirm">
        <DialogHeader>
          <DialogTitle>Cancel {token?.tokenLabel ?? "token"}</DialogTitle>
          <DialogDescription>
            The visit and its unpaid charges will be cancelled. The token number is kept for audit
            and never reused.
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <div className="space-y-1.5">
            <Label htmlFor="cancel-reason">Reason</Label>
            <Input
              id="cancel-reason"
              value={reason}
              onChange={(event) => setReason(event.target.value)}
              placeholder="e.g. Patient left the clinic"
              autoFocus
            />
            {reason.length > 0 && message && (
              <FormMessage>
                {message}
              </FormMessage>
            )}
          </div>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>
            Keep token
          </Button>
          <Button
            variant="destructive"
            loading={pending}
            disabled={!parsed.success || pending}
            onClick={() => onConfirm(reason.trim())}
          >
            Cancel token
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
