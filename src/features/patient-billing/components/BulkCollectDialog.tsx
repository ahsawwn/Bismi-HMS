import { toast } from "sonner";

import { usePaymentPreferences } from "@/features/payments/hooks/usePayments";
import { useCashierConfirm } from "@/features/shifts/components/CashierConfirm";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { formatMoney } from "@/shared/lib/utils";
import { useBulkCollectForm } from "../hooks/useBulkCollectForm";
import { useCollectBulk } from "../hooks/usePatientBilling";
import type { BillingCharge } from "../schemas/patientBillingSchema";
import { BulkChargeList } from "./BulkChargeList";
import { SplitPayments } from "./SplitPayments";

/**
 * Collects several charges at once, optionally split across payment methods.
 * One server call: every payment is written, or none is.
 */
export function BulkCollectDialog({
  patientId, charges, onClose,
}: {
  patientId: number;
  charges: BillingCharge[];
  onClose: () => void;
}) {
  const preferences = usePaymentPreferences();
  const collect = useCollectBulk();
  const cashier = useCashierConfirm();
  const ordered = [...charges].sort(
    (a, b) => a.businessDate.localeCompare(b.businessDate) || a.id - b.id,
  );
  const form = useBulkCollectForm(ordered, preferences.data?.requireReferenceForNonCash ?? true);
  const guard = useGuardedClose(form.dirty, onClose);

  function submit(event: React.FormEvent) {
    event.preventDefault();
    if (!form.canSubmit) return;
    cashier.guard(() =>
      collect.mutate(form.payload(patientId), {
        onSuccess: (result) => {
          toast.success(
            `Collected ${formatMoney(result.collectedPaise)}. Outstanding ${formatMoney(result.summary.outstandingPaise)}`,
          );
          onClose();
        },
        onError: (error) => toast.error(error.message),
      }),
    );
  }

  return (
    <Dialog open onOpenChange={(open) => !open && guard.requestClose()}>
      <DialogContent size="complex" preventClose={collect.isPending} {...guard.contentProps}>
        <DialogHeader>
          <DialogTitle>Collect {ordered.length} charges</DialogTitle>
          <DialogDescription>
            Each payment pays the oldest charge first, then spills to the next.
          </DialogDescription>
        </DialogHeader>
        <form onSubmit={submit}>
          <DialogBody>
            <FormErrorBanner mutation={collect} />
            <BulkChargeList form={form} />
            <SplitPayments form={form} />
            <div className="grid gap-1.5">
              <Label htmlFor="bulk-notes">Notes (optional)</Label>
              <Input
                id="bulk-notes"
                maxLength={300}
                value={form.notes}
                onChange={(event) => form.setNotes(event.target.value)}
              />
            </div>
            {form.needsConfirm && (
              <Label className="flex items-center gap-2 font-normal">
                <Checkbox
                  checked={form.confirmed}
                  onCheckedChange={(checked) => form.setConfirmed(checked === true)}
                />
                I confirmed the patient&rsquo;s phone shows payment success
              </Label>
            )}
          </DialogBody>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
            <Button type="submit" disabled={!form.canSubmit} loading={collect.isPending}>
              Collect {formatMoney(form.total)}
            </Button>
          </DialogFooter>
        </form>
        {guard.confirm}
        {cashier.dialog}
      </DialogContent>
    </Dialog>
  );
}
