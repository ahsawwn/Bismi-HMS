import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody,
  DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useDisposeTrolleyStock } from "../hooks/useTrolley";
import { formatQty } from "../lib/trolley-status";
import { disposeSchema, type DisposeInput, type TrolleyBatch } from "../schemas/trolleySchema";
import { FieldError } from "./FieldError";

/** Removes everything left in an expired batch. Nobody is billed. */
export function DisposeExpiredDialog({
  batch, unit, onClose,
}: { batch: TrolleyBatch; unit: string; onClose: () => void }) {
  const dispose = useDisposeTrolleyStock();
  const form = useForm<DisposeInput>({
    resolver: zodResolver(disposeSchema),
    defaultValues: { trolleyStockId: batch.id, notes: "" },
  });
  const guard = useGuardedClose(form.formState.isDirty, onClose);

  const onSubmit = form.handleSubmit((input) =>
    dispose.mutate(input, {
      onSuccess: () => {
        toast.success(`Batch ${batch.batchNo} disposed`);
        onClose();
      },
      onError: (error) => toast.error(error.message),
    }),
  );

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent size="confirm" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Dispose expired {batch.itemName}</DialogTitle>
            <DialogDescription className="tabular">
              Batch {batch.batchNo} expired on {formatDisplayDate(batch.expiryOn)}. All {formatQty(batch.qty, unit)} will be
              removed from the trolley. This cannot be undone.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={dispose} />
              <div className="grid gap-1.5">
                <Label htmlFor="dispose-notes">Notes</Label>
                <Textarea id="dispose-notes" rows={3} placeholder="How it was disposed, witnessed by…"
                  {...form.register("notes")} />
                <FieldError message={form.formState.errors.notes?.message} />
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" variant="destructive" loading={dispose.isPending}>Dispose batch</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
