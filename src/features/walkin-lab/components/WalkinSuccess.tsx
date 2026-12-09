import { useState } from "react";
import { CheckCircle2, FileText, Printer, UserPlus } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { DialogBody, DialogFooter } from "@/shared/components/ui/dialog";
import { formatMoney } from "@/shared/lib/utils";
import { openWalkinReceipt, printWalkinReceipt } from "../api/walkinLabApi";
import type { WalkinLabResult } from "../schemas/walkinLabSchema";

export function WalkinSuccess({
  result, onNext, onClose,
}: { result: WalkinLabResult; onNext: () => void; onClose: () => void }) {
  const [busy, setBusy] = useState<"print" | "open" | null>(null);

  async function run(kind: "print" | "open") {
    setBusy(kind);
    try {
      await (kind === "print" ? printWalkinReceipt(result.visitId) : openWalkinReceipt(result.visitId));
      if (kind === "print") toast.success("Receipt sent to the printer");
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not print the receipt");
    } finally {
      setBusy(null);
    }
  }

  return (
    <>
      <DialogBody className="space-y-4">
        <div className="space-y-1 text-center">
          <CheckCircle2 className="mx-auto size-10 text-emerald-600" aria-hidden="true" />
          <p className="font-medium">{result.patientName}</p>
          <p className="text-xs text-muted-foreground">Visit #{result.visitId} · no token (lab only)</p>
        </div>
        <div className="rounded-lg border bg-muted/40 p-4 text-center">
          <p className="text-xs font-medium tracking-wide text-muted-foreground uppercase">Results ready</p>
          <p className="text-2xl font-semibold">{result.reportingTime}</p>
        </div>
        <dl className="grid grid-cols-2 gap-1.5 text-sm">
          <dt className="text-muted-foreground">Total</dt>
          <dd className="text-right tabular">{formatMoney(result.totalPaise)}</dd>
          <dt className="text-muted-foreground">Paid</dt>
          <dd className="text-right tabular">{formatMoney(result.paidPaise)}</dd>
          {result.balancePaise > 0 && (
            <>
              <dt className="font-medium text-destructive">Balance due</dt>
              <dd className="text-right font-medium text-destructive tabular">{formatMoney(result.balancePaise)}</dd>
            </>
          )}
        </dl>
      </DialogBody>
      <DialogFooter className="flex-wrap">
        <Button variant="outline" onClick={onClose}>Close</Button>
        <Button variant="outline" onClick={onNext}><UserPlus /> Next patient</Button>
        <Button variant="outline" loading={busy === "open"} onClick={() => void run("open")}>
          <FileText /> Open PDF
        </Button>
        <Button loading={busy === "print"} onClick={() => void run("print")}>
          <Printer /> Print slip again
        </Button>
      </DialogFooter>
    </>
  );
}
