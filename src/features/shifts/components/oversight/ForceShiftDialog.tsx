import { useState } from "react";
import { toast } from "sonner";

import {
  AlertDialog, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
  AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import type { ForceKind } from "../../api/oversightApi";
import { useForceShift } from "../../hooks/useShiftOversight";
import { FormMessage } from "@/shared/components/ui/form";

const COPY: Record<ForceKind, { title: string; action: string; done: string }> = {
  pause: { title: "Force pause", action: "Pause shift", done: "paused" },
  resume: { title: "Force resume", action: "Resume shift", done: "resumed" },
  close: { title: "Force close", action: "Close shift", done: "closed" },
};

/** Admin override with an audited reason. Close needs no OTP and takes no cash count. */
export function ForceShiftDialog({
  kind, shiftId, name, onClose,
}: {
  kind: ForceKind;
  shiftId: number;
  name: string;
  onClose: () => void;
}) {
  const [reason, setReason] = useState("");
  const [error, setError] = useState<string | null>(null);
  const force = useForceShift();
  const copy = COPY[kind];

  function submit() {
    if (!reason.trim()) {
      setError("Give a reason; it goes into the audit log");
      return;
    }
    force.mutate(
      { kind, input: { shiftId, adminReason: reason.trim() } },
      {
        onSuccess: () => {
          toast.success(`${name}'s shift ${copy.done}`);
          onClose();
        },
        onError: (failure) => toast.error(failure.message),
      },
    );
  }

  return (
    <AlertDialog open onOpenChange={(open) => !open && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{copy.title}: {name}</AlertDialogTitle>
          <AlertDialogDescription>
            {kind === "close"
              ? `Close ${name}'s shift without their OTP? Cash counted will be recorded as-is.`
              : `${copy.action} for ${name}. No OTP is needed; the action is logged under your name.`}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <div className="grid gap-1.5">
          <Label htmlFor="force-reason">Reason</Label>
          <Textarea
            id="force-reason"
            maxLength={200}
            value={reason}
            onChange={(event) => {
              setReason(event.target.value);
              setError(null);
            }}
            aria-invalid={error !== null}
          />
          {error && <FormMessage>{error}</FormMessage>}
        </div>
        <AlertDialogFooter>
          <AlertDialogCancel disabled={force.isPending}>Cancel</AlertDialogCancel>
          <Button
            variant={kind === "close" ? "destructive" : "default"}
            onClick={submit}
            loading={force.isPending}
          >
            {copy.action}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
