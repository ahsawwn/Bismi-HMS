import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody,
  DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { useDiscardNightStock } from "../hooks/useNight";
import type { NightBatch } from "../schemas/nightSchema";

/** Disposes of the rest of an expired night batch. Not returned to the main pharmacy. */
export function DisposeBatchDialog({ batch, onClose }: { batch: NightBatch; onClose: () => void }) {
  const [notes, setNotes] = useState("");
  const discard = useDiscardNightStock();

  function submit() {
    discard.mutate(
      { nightStockId: batch.id, notes: notes.trim() },
      {
        onSuccess: () => {
          toast.success(`Disposed ${batch.qtyRemaining} from batch ${batch.batchNo}`);
          onClose();
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  return (
    <Dialog open onOpenChange={(next) => !next && !discard.isPending && onClose()}>
      <DialogContent size="confirm">
        <DialogHeader>
          <DialogTitle>Dispose expired {batch.itemName}</DialogTitle>
          <DialogDescription className="tabular">
            Batch {batch.batchNo} expired {formatDisplayDate(batch.expiryOn)} · {batch.qtyRemaining} left
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <div className="grid gap-1.5">
            <Label htmlFor="dispose-notes">Reason</Label>
            <Textarea id="dispose-notes" rows={2} maxLength={300} value={notes} onChange={(e) => setNotes(e.target.value)} />
          </div>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose} disabled={discard.isPending}>Cancel</Button>
          <Button variant="destructive" loading={discard.isPending} disabled={!notes.trim()} onClick={submit}>
            Dispose batch
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
