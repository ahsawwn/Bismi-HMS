import { toast } from "sonner";

import { MethodSelect } from "@/features/payments/components/MethodSelect";
import { PaymentInstructions } from "@/features/payments/components/PaymentInstructions";
import { usePaymentPreferences, useRecordPayment } from "@/features/payments/hooks/usePayments";
import { useDebounced } from "@/features/payments/hooks/useDebounced";
import { referencePlaceholder } from "@/features/payments/lib/methods";
import { useCashierConfirm } from "@/features/shifts/components/CashierConfirm";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { MoneyInput, paiseFromRupees } from "@/shared/components/ui/money-input";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { formatMoney } from "@/shared/lib/utils";
import { useCollectForm } from "../hooks/useCollectForm";
import type { VisitCharge } from "../schemas/visitSchema";
import { FieldError, FormErrorBanner } from "@/shared/components/ui/form";

/** Takes one full or part payment against a charge. */
export function CollectPaymentDialog({
  charge, onClose,
}: {
  charge: VisitCharge;
  onClose: () => void;
}) {
  const preferences = usePaymentPreferences();
  const record = useRecordPayment();
  const cashier = useCashierConfirm();
  const requireReference = preferences.data?.requireReferenceForNonCash ?? true;
  const { form, method, amountRupees, needsConfirm, confirmed, setMethod, setConfirmed } =
    useCollectForm(charge.balancePaise, requireReference);
  const { register, formState } = form;
  const errors = formState.errors;
  const guard = useGuardedClose(formState.isDirty, onClose);
  // The QR follows the amount once typing pauses.
  const qrPaise = useDebounced(paiseFromRupees(amountRupees), 400);

  const onSubmit = form.handleSubmit((values) => cashier.guard(() =>
    record.mutate(
      {
        chargeId: charge.id,
        amountPaise: paiseFromRupees(values.amountRupees),
        method: values.method,
        reference: values.reference.trim() || null,
        notes: values.notes.trim() || null,
      },
      {
        onSuccess: (state) => {
          toast.success(
            state.balancePaise > 0
              ? `Payment recorded. Balance ${formatMoney(state.balancePaise)}`
              : "Payment recorded. Charge is paid",
          );
          onClose();
        },
        onError: (error) => toast.error(error.message),
      },
    ),
  ));

  return (
    <Dialog open onOpenChange={(open) => !open && guard.requestClose()}>
      <DialogContent size="sm" {...guard.contentProps}>
        <DialogHeader>
          <DialogTitle>Collect payment</DialogTitle>
          <DialogDescription>{charge.description}</DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit}>
          <DialogBody>
            <FormErrorBanner mutation={record} />
            <dl className="grid grid-cols-3 gap-2 rounded-md border p-3 text-sm">
              <Figure label="Total" paise={charge.amountPaise} />
              <Figure label="Already paid" paise={charge.paidPaise} />
              <Figure label="Balance" paise={charge.balancePaise} />
            </dl>
            <div className="grid gap-4 sm:grid-cols-2">
              <div className="grid content-start gap-1.5">
                <Label htmlFor="pay-amount">Amount (PKR)</Label>
                <MoneyInput id="pay-amount" {...register("amountRupees")} />
                <FieldError message={errors.amountRupees?.message} />
              </div>
              <div className="grid content-start gap-1.5">
                <Label htmlFor="pay-method">Method</Label>
                <MethodSelect id="pay-method" value={method} onChange={setMethod} />
              </div>
            </div>
            {preferences.data && (
              <PaymentInstructions
                method={method}
                amountPaise={Number.isFinite(qrPaise) ? qrPaise : 0}
                reference={`V${charge.visitId}-C${charge.id}`}
                preferences={preferences.data}
              />
            )}
            {method !== "cash" && (
              <div className="grid gap-1.5">
                <Label htmlFor="pay-reference">
                  Reference{requireReference ? "" : " (optional)"}
                </Label>
                <Input
                  id="pay-reference"
                  maxLength={100}
                  placeholder={referencePlaceholder(method)}
                  {...register("reference")}
                />
                <FieldError message={errors.reference?.message} />
              </div>
            )}
            <div className="grid gap-1.5">
              <Label htmlFor="pay-notes">Notes (optional)</Label>
              <Input id="pay-notes" maxLength={300} {...register("notes")} />
            </div>
            {needsConfirm && (
              <Label className="flex items-center gap-2 font-normal">
                <Checkbox
                  checked={confirmed}
                  onCheckedChange={(checked) => setConfirmed(checked === true)}
                />
                I confirmed the patient&rsquo;s phone shows payment success
              </Label>
            )}
          </DialogBody>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
            <Button type="submit" disabled={needsConfirm && !confirmed} loading={record.isPending}>
              Record payment
            </Button>
          </DialogFooter>
        </form>
        {guard.confirm}
        {cashier.dialog}
      </DialogContent>
    </Dialog>
  );
}

function Figure({ label, paise }: { label: string; paise: number }) {
  return (
    <div>
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className="font-medium tabular">{formatMoney(paise)}</dd>
    </div>
  );
}
