import { useState } from "react";
import { CheckCircle2, ShieldAlert } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { updateChecklist } from "../../api/otApi";
import { useSurgeryMutation } from "../../hooks/useOtMutations";
import { ITEM_LABEL, localStamp, PHASE_TITLE } from "../../lib/ot";
import { CHECKLIST_ITEMS, checklistKey, type Checklist, type Phase } from "../../schemas/otSchema";

interface Props {
  surgeryId: number;
  phase: Phase;
  checklist: Checklist;
  editable: boolean;
  canOverride: boolean;
}

/** One WHO phase: ticks save as they change; Complete stamps who/when and locks it. */
export function ChecklistPhase({ surgeryId, phase, checklist, editable, canOverride }: Props) {
  const items = CHECKLIST_ITEMS[phase];
  const completedAt = checklist[checklistKey(phase, "completed_at")] as string | null;
  const completedBy = checklist[checklistKey(phase, "completed_by_name")] as string | null;
  const override = checklist[checklistKey(phase, "override_reason")] as string | null;
  const ticked = (item: string) => checklist[checklistKey(phase, item)] === true;
  const [reason, setReason] = useState<string | null>(null);
  const save = useSurgeryMutation(
    (input: { items: Record<string, boolean>; complete: boolean; overrideReason?: string }) =>
      updateChecklist(surgeryId, phase, input),
  );
  const locked = completedAt !== null || !editable;
  const allTicked = items.every(ticked);

  return (
    <div className="space-y-3 rounded-lg border p-4">
      <div className="flex items-center justify-between gap-2">
        <p className="text-sm font-medium">{PHASE_TITLE[phase]}</p>
        {completedAt && <CheckCircle2 className="size-4 text-primary" aria-label="Completed" />}
      </div>
      <div className="grid gap-1.5">
        {items.map((item) => (
          <Label key={item} className="flex items-center gap-2 font-normal">
            <Checkbox checked={ticked(item)} disabled={locked || save.isPending}
              onCheckedChange={(checked) => save.mutate({ items: { [item]: checked === true }, complete: false })} />
            {ITEM_LABEL[item]}
          </Label>
        ))}
      </div>
      {completedAt ? (
        <p className="text-xs text-muted-foreground">Completed {localStamp(completedAt)} by {completedBy ?? "—"}</p>
      ) : (
        editable && (
          <div className="flex flex-wrap items-center gap-2 pt-1">
            <Button size="sm" disabled={!allTicked} loading={save.isPending}
              onClick={() => save.mutate({ items: {}, complete: true })}>
              Complete {phase === "signin" ? "sign-in" : phase === "timeout" ? "time-out" : "sign-out"}
            </Button>
            {canOverride && !allTicked && reason === null && (
              <Button size="sm" variant="ghost" onClick={() => setReason("")}><ShieldAlert /> Emergency override</Button>
            )}
          </div>
        )
      )}
      {reason !== null && !completedAt && (
        <div className="grid gap-1.5 rounded-md bg-muted/40 p-2">
          <Label htmlFor={`override-${phase}`}>Override reason (audited)</Label>
          <Input id={`override-${phase}`} value={reason} onChange={(event) => setReason(event.target.value)} />
          <div className="flex gap-2">
            <Button size="sm" variant="destructive" disabled={reason.trim() === ""} loading={save.isPending}
              onClick={() => save.mutate({ items: {}, complete: true, overrideReason: reason }, { onSuccess: () => setReason(null) })}>
              Complete without every item
            </Button>
            <Button size="sm" variant="outline" onClick={() => setReason(null)}>Cancel</Button>
          </div>
        </div>
      )}
      {override && <p className="text-xs text-destructive">Emergency override: {override}</p>}
    </div>
  );
}
