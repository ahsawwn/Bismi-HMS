import { useState } from "react";
import { toast } from "sonner";

import {
  AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
  AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { FormMessage } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { useCloseOrphanedShift } from "../../hooks/useShiftRecovery";

/** Admin only: closes a stranded shift with no cash count. The note is the audited reason. */
export function AdminCloseWithoutCashDialog({ shiftId, onDone }: { shiftId: number; onDone: () => void }) {
  const close = useCloseOrphanedShift();
  const [notes, setNotes] = useState("");
  const [error, setError] = useState<string | null>(null);

  const submit = () => {
    if (!notes.trim()) {
      setError("Say why the shift is closed without a cash count");
      return;
    }
    close.mutate(
      { shiftId, closingCashPaise: null, otpCode: null, adminOverride: true, notes: notes.trim() },
      {
        onSuccess: () => {
          toast.success("Shift closed");
          onDone();
        },
        onError: (failure) => toast.error(failure.message),
      },
    );
  };

  return (
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Close without a cash count?</AlertDialogTitle>
        <AlertDialogDescription>
          The drawer is recorded as not counted. This is audited under your name and cannot be undone.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <div className="space-y-1.5 py-2">
        <Label htmlFor="recovery-notes">Reason</Label>
        <Textarea
          id="recovery-notes"
          value={notes}
          maxLength={200}
          placeholder="Cashier left without closing; drawer handed to accounts"
          onChange={(event) => {
            setNotes(event.target.value);
            setError(null);
          }}
        />
        {error && <FormMessage>{error}</FormMessage>}
      </div>
      <AlertDialogFooter>
        <AlertDialogCancel type="button" disabled={close.isPending}>Cancel</AlertDialogCancel>
        <Button variant="destructive" loading={close.isPending} onClick={submit}>
          Close without cash
        </Button>
      </AlertDialogFooter>
    </AlertDialogContent>
  );
}
