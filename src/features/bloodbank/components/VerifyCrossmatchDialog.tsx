import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { useVerifyCrossmatch } from "../hooks/useBloodBank";
import { componentLabel, localStamp, METHOD_LABEL } from "../lib/bloodbank";
import type { BloodRequest, CrossMatch } from "../schemas/bloodbankSchema";

/** Second verification by a different lab user; the server refuses the same user. */
export function VerifyCrossmatchDialog({ crossMatch, request, onClose }: {
  crossMatch: CrossMatch; request: BloodRequest; onClose: () => void;
}) {
  const verify = useVerifyCrossmatch();
  const [confirmed, setConfirmed] = useState(false);
  const rows: [string, string][] = [
    ["Patient", `${request.patientName} · ${crossMatch.patientBloodGroup}`],
    ["Unit", `Bag ${crossMatch.bagNumber} · ${crossMatch.unitBloodGroup} ${componentLabel(crossMatch.component)}`],
    ["Expiry", formatDisplayDate(crossMatch.expiryOn)],
    ["Method", crossMatch.method ? METHOD_LABEL[crossMatch.method] ?? crossMatch.method : "—"],
    ["Result", crossMatch.compatibility],
    ["Cross-matched", `${crossMatch.crossMatchedByName} · ${localStamp(crossMatch.crossMatchedAt)}`],
  ];

  const submit = () =>
    verify.mutate(crossMatch.id, {
      onSuccess: () => { toast.success(`Bag ${crossMatch.bagNumber} verified`); onClose(); },
      onError: (error) => toast.error(error.message),
    });

  return (
    <Dialog open onOpenChange={(next) => !next && !verify.isPending && onClose()}>
      <DialogContent size="sm">
        <DialogHeader>
          <DialogTitle>Verify cross-match</DialogTitle>
          <DialogDescription>Check the bag label against these details before confirming.</DialogDescription>
        </DialogHeader>
        <DialogBody>
          <FormErrorBanner mutation={verify} />
          <dl className="grid grid-cols-[8rem_1fr] gap-y-1.5 text-sm">
            {rows.map(([key, value]) => (
              <div key={key} className="contents"><dt className="text-muted-foreground">{key}</dt><dd className="font-medium">{value}</dd></div>
            ))}
          </dl>
          <Label className="flex items-start gap-2 text-sm font-normal">
            <Checkbox checked={confirmed} onCheckedChange={(value) => setConfirmed(value === true)} />
            I confirm this cross-match is compatible and safe to issue.
          </Label>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>Cancel</Button>
          <Button disabled={!confirmed} loading={verify.isPending} onClick={submit}>Verify</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
