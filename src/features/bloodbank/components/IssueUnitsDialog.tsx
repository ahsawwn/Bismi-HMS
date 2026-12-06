import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { printIssueSlip } from "../api/bloodbankPrint";
import { useBloodSettings, useIssueUnits, useRequestCrossMatches } from "../hooks/useBloodBank";
import { componentLabel } from "../lib/bloodbank";
import type { BloodRequest } from "../schemas/bloodbankSchema";

/** Only verified (when required), still cross-matched units can leave the blood bank. */
export function IssueUnitsDialog({ request, onClose }: { request: BloodRequest; onClose: () => void }) {
  const rows = useRequestCrossMatches(request.id);
  const settings = useBloodSettings();
  const issue = useIssueUnits();
  const [picked, setPicked] = useState<number[]>([]);
  const needsVerify = settings.data?.requireSecondVerification !== false;
  const ready = (rows.data ?? []).filter((row) => !row.releasedAt && row.compatibility === "compatible" && row.unitStatus === "crossmatched");

  const submit = () =>
    issue.mutate({ requestId: request.id, unitIds: picked }, {
      onSuccess: () => {
        toast.success(`${picked.length} unit(s) issued`, {
          action: { label: "Print slip", onClick: () => void printIssueSlip(request.id).catch((e: Error) => toast.error(e.message)) },
        });
        onClose();
      },
      onError: (error) => toast.error(error.message),
    });

  return (
    <Dialog open onOpenChange={(next) => !next && !issue.isPending && onClose()}>
      <DialogContent size="sm">
        <DialogHeader>
          <DialogTitle>Issue units — {request.patientName}</DialogTitle>
          <DialogDescription>Administer within 4 hours of issue. Do not refrigerate after issue.</DialogDescription>
        </DialogHeader>
        <DialogBody>
          <FormErrorBanner mutation={issue} />
          {rows.isPending && <Skeleton className="h-20 w-full" />}
          {rows.data && ready.length === 0 && <p className="text-sm text-muted-foreground">No cross-matched unit is waiting.</p>}
          <ul className="divide-y rounded-md border text-sm">
            {ready.map((row) => {
              const blocked = needsVerify && !row.verifiedAt;
              return (
                <li key={row.id} className="flex items-center gap-3 px-3 py-2">
                  <Checkbox disabled={blocked} checked={picked.includes(row.bloodUnitId)} aria-label={`Issue bag ${row.bagNumber}`}
                    onCheckedChange={(value) => setPicked((list) => value === true
                      ? [...list, row.bloodUnitId] : list.filter((id) => id !== row.bloodUnitId))} />
                  <span className="font-medium">Bag {row.bagNumber}</span>
                  <span>{row.unitBloodGroup} {componentLabel(row.component)}</span>
                  <span className="tabular text-muted-foreground">exp {formatDisplayDate(row.expiryOn)}</span>
                  {blocked && <span className="ml-auto text-xs text-destructive">Needs verification</span>}
                </li>
              );
            })}
          </ul>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>Cancel</Button>
          <Button disabled={picked.length === 0} loading={issue.isPending} onClick={submit}>Issue</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
