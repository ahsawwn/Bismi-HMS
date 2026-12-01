import { QrCode } from "lucide-react";
import { toast } from "sonner";

import { useTestRaastQr } from "@/features/payments/hooks/usePayments";
import { Button } from "@/shared/components/ui/button";

/** A Rs 1 code from the saved settings, to scan with a bank app. */
export function RaastTestQr({ unsaved }: { unsaved: boolean }) {
  const test = useTestRaastQr();
  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center gap-3">
        <Button
          type="button"
          variant="outline"
          disabled={unsaved}
          loading={test.isPending}
          onClick={() => test.mutate(undefined, { onError: (error) => toast.error(error.message) })}
        >
          <QrCode /> Test QR
        </Button>
        <p className="text-xs text-muted-foreground">
          {unsaved ? "Save your changes first." : "Makes a Rs 1 code. Scan it with your bank's app."}
        </p>
      </div>
      {test.data && (
        <div className="space-y-2">
          <img src={test.data.qrDataUrl} alt="Raast test QR code" className="size-56 rounded border" />
          <p className="font-mono text-xs break-all text-muted-foreground">{test.data.payload}</p>
        </div>
      )}
    </div>
  );
}
