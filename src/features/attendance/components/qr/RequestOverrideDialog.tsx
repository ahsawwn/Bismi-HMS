import { useState } from "react";
import { toast } from "sonner";

import {
  AlertDialog, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
  AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { useRequestOverride } from "../../hooks/useQrAttendance";
import { ACTION_LABELS, type AttendanceAction } from "../../schemas/qrAttendanceSchema";

/**
 * Asks every admin to record `action` for me (no usable QR or code). For a
 * shift close the counted cash goes with the request.
 */
export function RequestOverrideDialog({
  open, onOpenChange, action, closingCashPaise = null, onSent,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  action: AttendanceAction;
  closingCashPaise?: number | null;
  onSent?: () => void;
}) {
  const [reason, setReason] = useState("");
  const request = useRequestOverride();
  const send = () =>
    request.mutate(
      { action, reason: reason.trim() || null, closingCashPaise },
      {
        onSuccess: () => {
          toast.success("Sent to the admins. You'll be notified when they decide.");
          setReason("");
          onOpenChange(false);
          onSent?.();
        },
        onError: (error) => toast.error(error.message),
      },
    );

  return (
    <AlertDialog open={open} onOpenChange={onOpenChange}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Ask an admin: {ACTION_LABELS[action]}</AlertDialogTitle>
          <AlertDialogDescription>
            An admin approves this from their screen and it is recorded as an admin override.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <div className="flex flex-col gap-1.5">
          <FormErrorBanner mutation={request} />
          <Label htmlFor="override-reason">Reason (optional)</Label>
          <Textarea
            id="override-reason"
            maxLength={300}
            placeholder="Phone camera broken"
            value={reason}
            onChange={(event) => setReason(event.target.value)}
          />
        </div>
        <AlertDialogFooter>
          <AlertDialogCancel type="button">Cancel</AlertDialogCancel>
          <Button type="button" loading={request.isPending} onClick={send}>
            Send request
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
