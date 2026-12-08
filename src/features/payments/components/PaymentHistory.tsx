import { useState } from "react";
import { format } from "date-fns";
import { Undo2 } from "lucide-react";

import { parseUtcStamp } from "@/features/attendance/lib/time";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn, formatMoney } from "@/shared/lib/utils";
import { useChargeState } from "../hooks/usePayments";
import { methodLabel } from "../lib/methods";
import type { Payment } from "../schemas/paymentSchema";
import { ReversePaymentDialog } from "./ReversePaymentDialog";
import { RequirePermission } from "@/features/permissions/components/RequirePermission";

/** All payments and reversals of one charge, with who and when. */
export function PaymentHistory({ chargeId }: { chargeId: number }) {
  const state = useChargeState(chargeId, true);
  const { canCollect } = usePermissions();
  const [reversing, setReversing] = useState<Payment | null>(null);

  if (state.isPending) return <Skeleton className="h-10 w-full" />;
  if (state.isError) return <p className="text-sm text-destructive">{state.error.message}</p>;
  if (state.data.payments.length === 0) {
    return <p className="text-xs text-muted-foreground">No payments yet.</p>;
  }
  return (
    <ul className="space-y-1.5">
      {state.data.payments.map((payment) => {
        const reversal = payment.reversalOfPaymentId !== null;
        return (
          <li key={payment.id} className="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs">
            <span
              className={cn(
                "tabular font-medium",
                reversal && "text-destructive",
                payment.reversedAt && "line-through",
              )}
            >
              {formatMoney(payment.amountPaise)}
            </span>
            <span>
              {reversal ? "Reversal · " : ""}
              {methodLabel(payment.method)}
              {payment.reference ? ` · ${payment.reference}` : ""}
            </span>
            <span className="text-muted-foreground">
              {format(parseUtcStamp(payment.receivedAt), "dd MMM yyyy, h:mm a")} ·{" "}
              {payment.receivedByName ?? "—"}
              {payment.notes ? ` · ${payment.notes}` : ""}
            </span>
            {payment.reversedReason && (
              <span className="text-destructive">Reversed: {payment.reversedReason}</span>
            )}
            {canCollect && !reversal && !payment.reversedAt && (
              <span className="ml-auto">
                <RequirePermission permission="reverse_payment" action="reverse a payment">
                  <Button size="sm" variant="ghost" className="h-7" onClick={() => setReversing(payment)}>
                    <Undo2 /> Reverse
                  </Button>
                </RequirePermission>
              </span>
            )}
          </li>
        );
      })}
      {reversing && (
        <ReversePaymentDialog payment={reversing} onClose={() => setReversing(null)} />
      )}
    </ul>
  );
}
