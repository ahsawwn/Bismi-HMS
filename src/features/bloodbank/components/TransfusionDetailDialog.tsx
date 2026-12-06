import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { openTransfusionRecord } from "../api/bloodbankPrint";
import { useBloodAccess } from "../hooks/useBloodAccess";
import { useBloodSettings, useReviewReaction } from "../hooks/useBloodBank";
import { componentLabel, localStamp, REACTION_LABEL, vitalsText } from "../lib/bloodbank";
import type { Transfusion } from "../schemas/bloodbankSchema";

export function TransfusionDetailDialog({ transfusion: t, onClose }: { transfusion: Transfusion; onClose: () => void }) {
  const access = useBloodAccess();
  const settings = useBloodSettings();
  const review = useReviewReaction();
  const [notes, setNotes] = useState("");
  const canReview = access.isAdmin && settings.data?.requireReactionReview !== false && t.reaction && !t.reviewedAt;
  const rows: [string, string][] = [
    ["Unit", `Bag ${t.bagNumber} · ${t.bloodGroup} ${componentLabel(t.component)} · request #${t.bloodRequestId}`],
    ["Started", `${localStamp(t.startedAt)} · ${t.startedByName}`],
    ["Pre-vitals", vitalsText(t.preVitals)],
    ["Ended", t.endedAt ? `${localStamp(t.endedAt)} · ${t.endedByName ?? ""}` : "Still running"],
    ["Post-vitals", vitalsText(t.postVitals)],
    ["Reaction", t.reaction ? `${REACTION_LABEL[t.reaction] ?? t.reaction}: ${t.reactionDetails ?? ""}` : "None"],
    ...(t.notes ? [["Notes", t.notes] as [string, string]] : []),
    ...(t.reviewedAt ? [["Reviewed", `${t.reviewedByName ?? ""} · ${localStamp(t.reviewedAt)}${t.reviewNotes ? ` — ${t.reviewNotes}` : ""}`] as [string, string]] : []),
  ];

  const markReviewed = () =>
    review.mutate({ transfusionId: t.id, notes: notes.trim() || null }, {
      onSuccess: () => { toast.success("Reaction reviewed"); onClose(); },
      onError: (error) => toast.error(error.message),
    });
  const print = () => void openTransfusionRecord(t.id).catch((error: Error) => toast.error(error.message));

  return (
    <Dialog open onOpenChange={(next) => !next && !review.isPending && onClose()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Transfusion — {t.patientName}</DialogTitle>
          <DialogDescription>Visit #{t.visitId}</DialogDescription>
        </DialogHeader>
        <DialogBody>
          <FormErrorBanner mutation={review} />
          <dl className="grid grid-cols-[8rem_1fr] gap-y-1.5 text-sm">
            {rows.map(([key, value]) => (
              <div key={key} className="contents"><dt className="text-muted-foreground">{key}</dt><dd>{value}</dd></div>
            ))}
          </dl>
          {canReview && (
            <div className="grid gap-1.5">
              <Label htmlFor="review-notes">Review notes</Label>
              <Textarea id="review-notes" rows={2} value={notes} onChange={(event) => setNotes(event.target.value)}
                placeholder="Action taken, reported to the supplying bank…" />
            </div>
          )}
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={print}>Transfusion record (A4)</Button>
          {canReview
            ? <Button loading={review.isPending} onClick={markReviewed}>Mark reviewed</Button>
            : <Button onClick={onClose}>Close</Button>}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
