import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useMatchCandidates, useMatchUnits } from "../hooks/useBloodBank";
import { componentLabel, METHOD_LABEL } from "../lib/bloodbank";
import { BLOOD_GROUPS, METHODS, type BloodRequest, type MatchUnitsInput } from "../schemas/bloodbankSchema";
import { CandidateList, type Picks } from "./CandidateList";

/** The server filters by the ABO/Rh matrix and refuses incompatible units again on submit. */
export function MatchUnitsDialog({ request, onClose }: { request: BloodRequest; onClose: () => void }) {
  const [tested, setTested] = useState<string | null>(null);
  const [method, setMethod] = useState<MatchUnitsInput["method"]>("immediate_spin");
  const [picks, setPicks] = useState<Picks>({});
  const candidates = useMatchCandidates(request.id, request.patientBloodGroup ? null : tested);
  const match = useMatchUnits();
  const remaining = request.unitsRequested - request.matchedCount;
  const recorded = request.patientBloodGroup;
  const group = recorded ?? tested;

  const submit = () => {
    const units = Object.entries(picks).map(([unitId, result]) => ({ unitId: Number(unitId), result }));
    match.mutate(
      { requestId: request.id, units, method, patientBloodGroup: recorded ? null : tested },
      {
        onSuccess: () => { toast.success(`${units.length} unit(s) cross-matched`); onClose(); },
        onError: (error) => toast.error(error.message),
      },
    );
  };

  return (
    <Dialog open onOpenChange={(next) => !next && !match.isPending && onClose()}>
      <DialogContent size="complex" onInteractOutside={(event) => event.preventDefault()}>
        <DialogHeader>
          <DialogTitle>Match units — {request.patientName}</DialogTitle>
          <DialogDescription>
            {request.unitsRequested} × {componentLabel(request.component)} ({request.urgency}) · {remaining} still to match
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <FormErrorBanner mutation={match} />
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="grid gap-1.5">
              <Label htmlFor="patient-group">Patient blood group</Label>
              {recorded ? (
                <p id="patient-group" className="text-lg font-semibold">{recorded}</p>
              ) : (
                <Select value={tested ?? ""} onValueChange={(value) => { setTested(value); setPicks({}); }}>
                  <SelectTrigger id="patient-group"><SelectValue placeholder="From the grouping test" /></SelectTrigger>
                  <SelectContent>{BLOOD_GROUPS.map((g) => <SelectItem key={g} value={g}>{g}</SelectItem>)}</SelectContent>
                </Select>
              )}
            </div>
            <div className="grid gap-1.5">
              <Label htmlFor="match-method">Method</Label>
              <Select value={method} onValueChange={(value) => setMethod(value as MatchUnitsInput["method"])}>
                <SelectTrigger id="match-method"><SelectValue /></SelectTrigger>
                <SelectContent>{METHODS.map((m) => <SelectItem key={m} value={m}>{METHOD_LABEL[m]}</SelectItem>)}</SelectContent>
              </Select>
            </div>
          </div>
          {candidates.isPending && <Skeleton className="h-40 w-full" />}
          {candidates.isError && <p className="text-sm text-destructive">{candidates.error.message}</p>}
          {candidates.data && (
            <CandidateList candidates={candidates.data.candidates} picks={picks} onChange={setPicks}
              limit={remaining} groupKnown={group !== null} />
          )}
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>Cancel</Button>
          <Button disabled={Object.keys(picks).length === 0 || group === null} loading={match.isPending} onClick={submit}>
            Record cross-match
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
