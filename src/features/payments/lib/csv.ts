import { format } from "date-fns";

import { parseUtcStamp } from "@/features/attendance/lib/time";
import { rupeesFromPaise } from "@/shared/components/ui/money-input";
import { toCsv } from "@/shared/lib/csv";
import type { PaymentRow } from "../schemas/paymentSchema";
import { methodLabel } from "./methods";

export function paymentsCsv(rows: PaymentRow[]): string {
  const header = [
    "Business date", "Received at", "Patient", "Visit", "Charge", "Amount (PKR)", "Method",
    "Reference", "Received by", "Type", "Notes",
  ];
  return toCsv([
    header,
    ...rows.map((row) => [
      row.businessDate,
      format(parseUtcStamp(row.receivedAt), "yyyy-MM-dd HH:mm"),
      row.patientName,
      String(row.visitId),
      row.chargeDescription,
      rupeesFromPaise(row.amountPaise),
      methodLabel(row.method),
      row.reference ?? "",
      row.receivedByName ?? "",
      row.reversalOfPaymentId !== null ? "Reversal" : row.reversedAt ? "Reversed" : "Payment",
      row.notes ?? "",
    ]),
  ]);
}
