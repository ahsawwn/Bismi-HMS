import { useState } from "react";
import { format, parseISO } from "date-fns";
import { Printer } from "lucide-react";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { ChargeBalance } from "@/features/payments/components/ChargeBalance";
import { PaymentHistory } from "@/features/payments/components/PaymentHistory";
import { CollectPaymentDialog } from "@/features/visits/components/CollectPaymentDialog";
import type { VisitCharge } from "@/features/visits/schemas/visitSchema";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { renderAndSavePdf } from "@/shared/lib/pdf";
import { formatMoney } from "@/shared/lib/utils";
import { generateInvoicePdf } from "../api/invoiceApi";
import { useInvoice } from "../hooks/useInvoices";
import type { Invoice } from "../schemas/invoiceSchema";

export function InvoiceDialog({
  invoice,
  open,
  onOpenChange,
}: {
  invoice: Invoice | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const [printing, setPrinting] = useState(false);
  const [collecting, setCollecting] = useState<VisitCharge | null>(null);
  const { canCollect } = usePermissions();
  const detail = useInvoice(invoice?.id ?? 0);

  if (!invoice) return null;

  async function print() {
    if (!invoice) return;
    setPrinting(true);
    try {
      const doc = { kind: "invoice_a4", refTable: "visit", refId: invoice.id } as const;
      await renderAndSavePdf("invoice_a4", { visitId: invoice.id }, doc, () =>
        generateInvoicePdf(invoice.id),
      );
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not open invoice");
    } finally {
      setPrinting(false);
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent size="complex">
        <DialogHeader>
          <DialogTitle>{invoice.invoiceNumber}</DialogTitle>
          <DialogDescription>
            Issued {format(parseISO(invoice.invoiceGeneratedAt), "dd MMM yyyy, h:mm a")}
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <div className="space-y-4">
            <div className="grid gap-3 text-sm sm:grid-cols-2">
              <Info label="Patient" value={invoice.patientName} />
              <Info label="Doctor" value={invoice.doctorName ?? "—"} />
              <Info label="Visit" value={`#${invoice.id}`} />
              <Info label="Status" value={invoice.status} />
            </div>

            {detail.isPending ? (
              <Skeleton className="h-32 w-full" />
            ) : detail.isError ? (
              <p className="text-sm text-destructive">{detail.error.message}</p>
            ) : (
              <div className="overflow-hidden rounded-md border">
                <table className="w-full text-sm">
                  <thead className="bg-muted/50 text-xs text-muted-foreground">
                    <tr>
                      <th className="px-3 py-2 text-left">Category</th>
                      <th className="px-3 py-2 text-left">Description</th>
                      <th className="px-3 py-2 text-right">Payment</th>
                    </tr>
                  </thead>
                  <tbody>
                    {detail.data.charges.map((charge) => (
                      <tr key={charge.id} className="border-t">
                        <td className="px-3 py-2">{charge.category}</td>
                        <td className="px-3 py-2">{charge.description}</td>
                        <td className="px-3 py-2 text-right">
                          <ChargeBalance charge={charge} />
                          {canCollect && charge.balancePaise > 0 && (
                            <Button
                              size="sm"
                              variant="outline"
                              className="ml-2"
                              onClick={() => setCollecting(charge)}
                            >
                              {charge.paidPaise > 0 ? "+ Add Payment" : "Collect Payment"}
                            </Button>
                          )}
                          <div className="mt-2 text-left">
                            <PaymentHistory chargeId={charge.id} />
                          </div>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                  <tfoot className="border-t bg-muted/30">
                    <tr>
                      <td className="px-3 py-2 font-medium" colSpan={2}>
                        Total
                      </td>
                      <td className="px-3 py-2 text-right font-semibold tabular-nums">
                        {formatMoney(detail.data.totalPaise)} · Balance{" "}
                        {formatMoney(detail.data.charges.reduce((sum, c) => sum + c.balancePaise, 0))}
                      </td>
                    </tr>
                  </tfoot>
                </table>
              </div>
            )}
          </div>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>Close</Button>
          <Button onClick={() => void print()} disabled={printing}>
            <Printer /> {printing ? "Opening…" : "Print / PDF"}
          </Button>
        </DialogFooter>
      </DialogContent>
      {collecting && (
        <CollectPaymentDialog charge={collecting} onClose={() => setCollecting(null)} />
      )}
    </Dialog>
  );
}

function Info({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <p className="text-xs text-muted-foreground">{label}</p>
      <p className="font-medium capitalize">{value}</p>
    </div>
  );
}
