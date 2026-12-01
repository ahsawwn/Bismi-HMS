import { z } from "zod";

/** Codes and order match `METHODS` in `src-tauri/src/models/payment.rs`. */
export const PAYMENT_METHODS = [
  { value: "cash", label: "Cash", reference: "" },
  { value: "card", label: "Card", reference: "Approval code" },
  { value: "jazzcash", label: "JazzCash", reference: "Txn ID" },
  { value: "easypaisa", label: "Easypaisa", reference: "Txn ID" },
  { value: "raast", label: "Raast", reference: "TX ID from bank app" },
  { value: "bank_transfer", label: "Bank Transfer", reference: "Transfer reference" },
  { value: "cheque", label: "Cheque", reference: "Cheque no." },
  { value: "other", label: "Other", reference: "Reference" },
] as const;

export const paymentMethodSchema = z.enum([
  "cash", "card", "jazzcash", "easypaisa", "raast", "bank_transfer", "cheque", "other",
]);
export type PaymentMethod = z.infer<typeof paymentMethodSchema>;

export function methodLabel(method: string): string {
  return PAYMENT_METHODS.find((item) => item.value === method)?.label ?? method;
}

export function referencePlaceholder(method: PaymentMethod): string {
  return PAYMENT_METHODS.find((item) => item.value === method)?.reference ?? "";
}

/** Money that arrives on the patient's phone: staff must see it succeed first. */
export function needsPhoneConfirmation(method: PaymentMethod): boolean {
  return method === "raast" || method === "jazzcash" || method === "easypaisa";
}
