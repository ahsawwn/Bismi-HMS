import { formatMoney } from "@/shared/lib/utils";
import type { WalkinReceipt } from "../schemas/walkinLabSchema";

/** Field values for the `walkin_lab_receipt_80mm` pdfme template. Same wording
 *  as the Rust receipt (`walkin_lab_service/receipt_print.rs`); change both. */
export function walkinReceiptInput(receipt: WalkinReceipt): Record<string, string> {
  const patient = [`Patient: ${receipt.patientName}`];
  if (receipt.cnic) patient.push(`CNIC: ${receipt.cnic}`);
  if (receipt.phone) patient.push(`Phone: ${receipt.phone}`);
  const labels = ["TOTAL", receipt.paymentMethod ? `PAID (${receipt.paymentMethod})` : "PAID"];
  const values = [formatMoney(receipt.totalPaise), formatMoney(receipt.paidPaise)];
  if (receipt.balancePaise > 0) {
    labels.push("BALANCE");
    values.push(formatMoney(receipt.balancePaise));
  }
  return {
    hospitalName: receipt.hospitalName,
    hospitalPhone: receipt.hospitalPhone ?? "",
    meta: `Date: ${receipt.date}    Time: ${receipt.time}`,
    patient: patient.join("\n"),
    testNames: receipt.items.map((item) => item.description).join("\n"),
    testPrices: receipt.items.map((item) => formatMoney(item.amountPaise)).join("\n"),
    totalsLabels: labels.join("\n"),
    totalsValues: values.join("\n"),
    balanceNote: receipt.balancePaise > 0 ? "Balance must be paid before collecting results" : "",
    reportingTime: receipt.reportingTime,
  };
}
