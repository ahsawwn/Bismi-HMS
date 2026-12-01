import { useState } from "react";
import { toast } from "sonner";

import type { VisitCharge } from "@/features/visits/schemas/visitSchema";
import { Label } from "@/shared/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/shared/components/ui/radio-group";
import { formatMoney } from "@/shared/lib/utils";
import { useVoidCharge } from "../hooks/usePayments";
import { paymentMethodSchema, type PaymentMethod } from "../lib/methods";
import type { VoidChargeInput } from "../schemas/paymentSchema";
import { MethodSelect } from "./MethodSelect";
import { ReasonDialog } from "./ReasonDialog";

const CHOICES = [
  { value: "same_method", label: "Refund same method", hint: "Returned the way it was paid." },
  { value: "different_method", label: "Refund different method", hint: "Returned another way." },
  {
    value: "keep",
    label: "Void without refund",
    hint: "The hospital keeps the money. Be sure: it still counts as income.",
  },
] as const;

/** Money on a voided charge is never lost silently: staff choose its fate. */
export function VoidChargeDialog({
  charge, onClose,
}: {
  charge: VisitCharge;
  onClose: () => void;
}) {
  const voidCharge = useVoidCharge();
  const paid = charge.paidPaise > 0;
  const [refund, setRefund] = useState<NonNullable<VoidChargeInput["refund"]>>("same_method");
  const [method, setMethod] = useState<PaymentMethod>("cash");

  function confirm(reason: string) {
    const input: VoidChargeInput = {
      reason,
      refund: paid ? refund : null,
      refundMethod: paid && refund === "different_method" ? method : null,
    };
    voidCharge.mutate(
      { id: charge.id, input },
      {
        onSuccess: () => {
          toast.success("Charge voided");
          onClose();
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  return (
    <ReasonDialog
      title={`Void ${charge.description}?`}
      description={
        paid
          ? `This charge has ${formatMoney(charge.paidPaise)} paid. Choose how to handle:`
          : "The charge is taken off the bill and kept in the audit log."
      }
      confirmLabel="Void charge"
      pending={voidCharge.isPending}
      onConfirm={confirm}
      onClose={onClose}
    >
      {paid && (
        <RadioGroup
          value={refund}
          onValueChange={(value) => setRefund(value as typeof refund)}
          aria-label="How to handle the money"
        >
          {CHOICES.map((choice) => (
            <Label key={choice.value} className="flex items-start gap-2 font-normal">
              <RadioGroupItem value={choice.value} className="mt-0.5" />
              <span>
                {choice.label}
                <span className="block text-xs text-muted-foreground">{choice.hint}</span>
              </span>
            </Label>
          ))}
        </RadioGroup>
      )}
      {paid && refund === "different_method" && (
        <div className="grid gap-1.5">
          <Label htmlFor="refund-method">Refund by</Label>
          <MethodSelect
            id="refund-method"
            value={method}
            onChange={(value) => setMethod(paymentMethodSchema.parse(value))}
          />
        </div>
      )}
    </ReasonDialog>
  );
}
