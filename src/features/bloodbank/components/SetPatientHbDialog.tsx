import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { useSetPatientHb } from "../hooks/useBloodBank";

/** Manual fallback for the Cross-Match Report when no lab HGB result is on file. */
export function SetPatientHbDialog({ requestId, patientName, onClose }: {
  requestId: number; patientName: string; onClose: () => void;
}) {
  const [hb, setHb] = useState("");
  const mutation = useSetPatientHb();
  const value = Number(hb);
  const valid = hb.trim() !== "" && Number.isFinite(value) && value >= 0 && value <= 25;

  const submit = () =>
    mutation.mutate({ requestId, hb: value }, {
      onSuccess: () => { toast.success("Patient HGB recorded"); onClose(); },
      onError: (error) => toast.error(error.message),
    });

  return (
    <Dialog open onOpenChange={(next) => !next && !mutation.isPending && onClose()}>
      <DialogContent size="sm">
        <DialogHeader>
          <DialogTitle>Enter patient HGB — {patientName}</DialogTitle>
          <DialogDescription>No lab haemoglobin result was found for this patient within the last 7 days. Enter it manually for the Cross-Match Report.</DialogDescription>
        </DialogHeader>
        <DialogBody>
          <FormErrorBanner mutation={mutation} />
          <div className="grid gap-1.5">
            <Label htmlFor="manual-hb">Patient HGB (g/dL)</Label>
            <Input id="manual-hb" type="number" step="0.1" min={0} max={25} value={hb} onChange={(e) => setHb(e.target.value)} autoFocus />
          </div>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>Cancel</Button>
          <Button disabled={!valid} loading={mutation.isPending} onClick={submit}>Save</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
