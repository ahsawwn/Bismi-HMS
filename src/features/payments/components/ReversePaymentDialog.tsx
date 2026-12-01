import { toast } from "sonner";

import { formatMoney } from "@/shared/lib/utils";
import { useReversePayment } from "../hooks/usePayments";
import { methodLabel } from "../lib/methods";
import type { Payment } from "../schemas/paymentSchema";
import { ReasonDialog } from "./ReasonDialog";

/** The only correction there is: a payment is never edited or deleted. */
export function ReversePaymentDialog({
  payment, onClose,
}: {
  payment: Payment;
  onClose: () => void;
}) {
  const reverse = useReversePayment();
  return (
    <ReasonDialog
      title="Reverse this payment?"
      description={`${formatMoney(payment.amountPaise)} by ${methodLabel(payment.method)} will be
        taken off in the shift that is open now. The original entry stays in the history.`}
      confirmLabel="Reverse payment"
      pending={reverse.isPending}
      onClose={onClose}
      onConfirm={(reason) =>
        reverse.mutate(
          { id: payment.id, reason },
          {
            onSuccess: () => {
              toast.success("Payment reversed");
              onClose();
            },
            onError: (error) => toast.error(error.message),
          },
        )
      }
    />
  );
}
