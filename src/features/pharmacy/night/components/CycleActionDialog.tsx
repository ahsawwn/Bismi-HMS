import { useState } from "react";
import { toast } from "sonner";

import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody,
  DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import type { CycleAction } from "../api/nightApi";
import { useCycleAction } from "../hooks/useNight";

const COPY: Record<CycleAction, { title: string; body: string; button: string; warn?: string }> = {
  open: {
    title: "Open tonight's night cycle",
    body: "Each night item is topped up to its par from the main pharmacy, batch and expiry included.",
    button: "Open cycle",
  },
  close: {
    title: "Close the night cycle",
    body: "Unused stock goes back to the main pharmacy. Expired batches are discarded, never returned.",
    button: "Close cycle",
  },
  force_open: {
    title: "Force open a night cycle",
    body: "Opens outside the usual window and moves stock out of the main pharmacy now.",
    button: "Force open",
    warn: "Use this only in an emergency. Dispensing is allowed while the main pharmacy is open.",
  },
  force_close: {
    title: "Force close the night cycle",
    body: "Returns all unused stock to the main pharmacy now, outside the usual window.",
    button: "Force close",
    warn: "The night pharmacy will have no stock until the next cycle opens.",
  },
};

export function CycleActionDialog({ action, onClose }: { action: CycleAction; onClose: () => void }) {
  const [notes, setNotes] = useState("");
  const run = useCycleAction();
  const copy = COPY[action];

  function submit() {
    run.mutate(
      { action, notes: notes.trim() || null },
      {
        onSuccess: (outcome) => {
          const verb = outcome.cycle.status === "open" ? "opened" : "closed";
          if (outcome.warnings.length > 0) {
            toast.warning(`Night cycle ${verb} with ${outcome.warnings.length} note(s)`, {
              description: outcome.warnings.join("\n"),
              duration: 15_000,
            });
          } else {
            toast.success(`Night cycle ${verb}`);
          }
          onClose();
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  return (
    <Dialog open onOpenChange={(next) => !next && !run.isPending && onClose()}>
      <DialogContent size="confirm">
        <DialogHeader>
          <DialogTitle>{copy.title}</DialogTitle>
          <DialogDescription>{copy.body}</DialogDescription>
        </DialogHeader>
        <DialogBody>
          {copy.warn && (
            <Alert variant="destructive">
              <AlertTitle>Outside the night window</AlertTitle>
              <AlertDescription>{copy.warn}</AlertDescription>
            </Alert>
          )}
          <div className="grid gap-1.5">
            <Label htmlFor="cycle-notes">Notes (optional)</Label>
            <Textarea id="cycle-notes" rows={2} maxLength={500} value={notes} onChange={(e) => setNotes(e.target.value)} />
          </div>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose} disabled={run.isPending}>Cancel</Button>
          <Button
            variant={action.startsWith("force") ? "destructive" : "default"}
            loading={run.isPending}
            onClick={submit}
          >
            {copy.button}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
