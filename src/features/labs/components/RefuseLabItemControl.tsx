import { useState } from "react";
import { toast } from "sonner";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { useRefuseLabItem } from "../hooks/useLabs";
import { refuseLabItemSchema, type LabOrderItem } from "../schemas/labSchema";
import { FormMessage } from "@/shared/components/ui/form";

export function isLabItemRefused(item: LabOrderItem): boolean {
  return item.refusedAt !== null;
}

export function RefuseLabItemControl({
  item,
  visitId,
  locked,
  canRefuse,
}: {
  item: LabOrderItem;
  visitId: number;
  locked: boolean;
  canRefuse: boolean;
}) {
  const [refusing, setRefusing] = useState(false);
  const [reason, setReason] = useState("");
  const [reasonError, setReasonError] = useState<string | null>(null);
  const refuse = useRefuseLabItem();

  function cancel() {
    setRefusing(false);
    setReason("");
    setReasonError(null);
  }

  function confirm() {
    const parsed = refuseLabItemSchema.safeParse({ reason });
    if (!parsed.success) {
      setReasonError("Enter a reason of 1–500 characters.");
      return;
    }
    setReasonError(null);
    refuse.mutate(
      { id: item.id, visitId, input: parsed.data },
      {
        onSuccess: () => {
          toast.success("Test marked refused");
          cancel();
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  if (isLabItemRefused(item)) {
    return (
      <div className="flex flex-wrap items-center gap-2">
        <Badge variant="secondary">Refused</Badge>
        <span className="text-xs text-muted-foreground">
          Reason: {item.refusedReason ?? "Not provided"}
        </span>
      </div>
    );
  }

  // Refusing would wipe a signed result, so the backend rejects it too.
  if (!canRefuse || locked || item.completedAt !== null) return null;

  return (
    <div className="space-y-2">
      {!refusing && (
        <Button type="button" size="sm" variant="ghost" onClick={() => setRefusing(true)}>
          Refuse test
        </Button>
      )}
      {refusing && (
        <div className="space-y-2 rounded-md border border-destructive/30 bg-destructive/5 p-3">
          <Label htmlFor={`refuse-reason-${item.id}`}>Reason for refusal</Label>
          <Input
            id={`refuse-reason-${item.id}`}
            value={reason}
            maxLength={500}
            onChange={(event) => setReason(event.target.value)}
            placeholder="e.g. Patient declined the test"
          />
          {reasonError && <FormMessage>{reasonError}</FormMessage>}
          <div className="flex gap-2">
            <Button
              type="button"
              size="sm"
              variant="destructive"
              loading={refuse.isPending}
              onClick={confirm}
            >
              Confirm refusal
            </Button>
            <Button type="button" size="sm" variant="ghost" onClick={cancel}>
              Cancel
            </Button>
          </div>
        </div>
      )}
    </div>
  );
}
