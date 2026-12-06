import { useState } from "react";
import { ChevronDown, ChevronRight } from "lucide-react";

import { methodLabel } from "@/features/payments/lib/methods";
import { Button } from "@/shared/components/ui/button";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { Skeleton } from "@/shared/components/ui/skeleton";
import {
  Table, TableBody, TableCell, TableHead, TableHeader, TableRow,
} from "@/shared/components/ui/table";
import { cn, formatMoney } from "@/shared/lib/utils";
import { usePatientPayments } from "../hooks/usePatientBilling";

/**
 * Every payment taken from the patient, oldest first. A reversed payment stays
 * in place, struck through in red with its reason; the reversal row itself is
 * not listed again.
 */
export function PaymentsTimeline({ patientId }: { patientId: number }) {
  const [open, setOpen] = useState(false);
  const payments = usePatientPayments(patientId);
  const rows = (payments.data ?? []).filter((row) => row.reversalOfPaymentId === null);

  return (
    <section className="space-y-2">
      <Button variant="ghost" size="sm" aria-expanded={open} onClick={() => setOpen(!open)}>
        {open ? <ChevronDown /> : <ChevronRight />} Payments timeline ({rows.length})
      </Button>
      {open && (payments.isPending ? (
        <Skeleton className="h-24 w-full" />
      ) : payments.isError ? (
        <p className="text-sm text-destructive">{payments.error.message}</p>
      ) : rows.length === 0 ? (
        <p className="text-sm text-muted-foreground">No payments yet.</p>
      ) : (
        <div className="overflow-x-auto rounded-md border">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Date</TableHead>
                <TableHead>Method</TableHead>
                <TableHead className="text-right">Amount</TableHead>
                <TableHead>Charge</TableHead>
                <TableHead>Received by</TableHead>
                <TableHead>Reference</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {rows.map((row) => {
                const reversed = row.reversedAt !== null;
                const struck = cn(reversed && "text-destructive line-through");
                return (
                  <TableRow key={row.id}>
                    <TableCell className={cn("whitespace-nowrap", struck)}>{formatDisplayDate(row.businessDate)}</TableCell>
                    <TableCell className={struck}>{methodLabel(row.method)}</TableCell>
                    <TableCell className={cn("text-right tabular", struck)}>{formatMoney(row.amountPaise)}</TableCell>
                    <TableCell>
                      <span className={struck}>{row.chargeDescription}</span>
                      {reversed && (
                        <span className="block text-xs text-destructive">
                          Reversed: {row.reversedReason ?? "no reason given"}
                        </span>
                      )}
                    </TableCell>
                    <TableCell className={struck}>{row.receivedByName ?? "—"}</TableCell>
                    <TableCell className={struck}>{row.reference ?? "—"}</TableCell>
                  </TableRow>
                );
              })}
            </TableBody>
          </Table>
        </div>
      ))}
    </section>
  );
}
