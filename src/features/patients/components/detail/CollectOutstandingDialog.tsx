import { useState } from "react";

import { ChargeBalance } from "@/features/payments/components/ChargeBalance";
import { CollectPaymentDialog } from "@/features/visits/components/CollectPaymentDialog";
import type { VisitCharge } from "@/features/visits/schemas/visitSchema";
import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogBody, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";

/**
 * Every unpaid charge of the patient. Each one is its own payment in the
 * ledger, so they are collected one by one; the list shrinks as they are paid.
 */
export function CollectOutstandingDialog({
  charges,
  onClose,
}: {
  charges: VisitCharge[];
  onClose: () => void;
}) {
  const [collecting, setCollecting] = useState<VisitCharge | null>(null);
  return (
    <>
      <Dialog open onOpenChange={(next) => !next && onClose()}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Collect outstanding</DialogTitle>
            <DialogDescription>Payments are taken per charge, in the open shift.</DialogDescription>
          </DialogHeader>
          <DialogBody>
            {charges.length === 0 ? (
              <p className="text-sm text-muted-foreground">Nothing is outstanding.</p>
            ) : (
              <ul className="space-y-2">
                {charges.map((charge) => (
                  <li key={charge.id} className="flex flex-wrap items-center gap-3 rounded-md border p-3 text-sm">
                    <div className="min-w-0 flex-1">
                      <p className="font-medium">{charge.description}</p>
                      <p className="text-xs text-muted-foreground">Visit #{charge.visitId}</p>
                    </div>
                    <ChargeBalance charge={charge} />
                    <Button size="sm" onClick={() => setCollecting(charge)}>
                      Collect
                    </Button>
                  </li>
                ))}
              </ul>
            )}
          </DialogBody>
        </DialogContent>
      </Dialog>
      {collecting && (
        <CollectPaymentDialog charge={collecting} onClose={() => setCollecting(null)} />
      )}
    </>
  );
}
