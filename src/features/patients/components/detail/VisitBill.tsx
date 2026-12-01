import { useState } from "react";
import { FileText } from "lucide-react";

import { InvoiceDialog } from "@/features/invoices/components/InvoiceDialog";
import type { Invoice } from "@/features/invoices/schemas/invoiceSchema";
import { ChargeRow } from "@/features/visits/components/ChargeRow";
import { useVisit } from "@/features/visits/hooks/useVisits";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";

/** The charges of one visit; each opens its own payment history. */
export function VisitBill({ visitId }: { visitId: number }) {
  const visit = useVisit(visitId);
  const [invoice, setInvoice] = useState<Invoice | null>(null);
  if (visit.isPending) return <Skeleton className="h-16 w-full" />;
  if (visit.isError) return <p className="text-sm text-destructive">{visit.error.message}</p>;

  const { invoiceNumber, invoiceGeneratedAt, totalPaise = 0 } = visit.data;
  const charges = visit.data.charges ?? [];
  return (
    <div className="space-y-2">
      {charges.length === 0 && <p className="text-sm text-muted-foreground">No charges.</p>}
      {charges.map((charge) => (
        <ChargeRow
          key={charge.id}
          charge={charge}
          canEdit={false}
          canPay={visit.data.status !== "cancelled"}
        />
      ))}
      {invoiceNumber && invoiceGeneratedAt && (
        <Button
          size="sm"
          variant="outline"
          onClick={() => setInvoice({ ...visit.data, invoiceNumber, invoiceGeneratedAt, totalPaise })}
        >
          <FileText /> Open invoice
        </Button>
      )}
      <InvoiceDialog
        invoice={invoice}
        open={invoice !== null}
        onOpenChange={(open) => !open && setInvoice(null)}
      />
    </div>
  );
}
