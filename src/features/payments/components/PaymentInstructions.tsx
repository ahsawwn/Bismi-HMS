import { Skeleton } from "@/shared/components/ui/skeleton";
import { formatMoney } from "@/shared/lib/utils";
import { useRaastQr } from "../hooks/usePayments";
import type { PaymentMethod } from "../lib/methods";
import type { PaymentPreferences } from "../schemas/paymentSchema";

/** What the patient needs to pay from a phone: a Raast QR or a wallet number. */
export function PaymentInstructions({
  method, amountPaise, reference, preferences,
}: {
  method: PaymentMethod;
  amountPaise: number;
  reference: string;
  preferences: PaymentPreferences;
}) {
  if (method === "raast" && preferences.raastEnabled && amountPaise > 0) {
    return <RaastPanel amountPaise={amountPaise} reference={reference} />;
  }
  const number =
    method === "jazzcash" && preferences.jazzcashEnabled
      ? preferences.jazzcashNumber
      : method === "easypaisa" && preferences.easypaisaEnabled
        ? preferences.easypaisaNumber
        : "";
  if (!number || amountPaise <= 0) return null;
  return (
    <div className="rounded-md border bg-muted/40 p-3 text-center text-sm">
      <p className="text-lg font-semibold tabular">{number}</p>
      <p>Send {formatMoney(amountPaise)} to this number from your wallet</p>
    </div>
  );
}

function RaastPanel({ amountPaise, reference }: { amountPaise: number; reference: string }) {
  const qr = useRaastQr(amountPaise, reference, true);
  return (
    <div className="space-y-2 rounded-md border bg-muted/40 p-3 text-center">
      {qr.isPending && <Skeleton className="mx-auto size-48" />}
      {qr.isError && <p className="text-sm text-destructive">{qr.error.message}</p>}
      {qr.data && (
        <img
          src={qr.data.qrDataUrl}
          alt={`Raast QR code for ${formatMoney(amountPaise)}`}
          className="mx-auto size-48 rounded"
        />
      )}
      <p className="text-sm font-semibold tabular">{formatMoney(amountPaise)}</p>
      <p className="text-sm font-semibold">
        Ask patient to scan and confirm. Only mark paid after seeing success on their phone.
      </p>
    </div>
  );
}
