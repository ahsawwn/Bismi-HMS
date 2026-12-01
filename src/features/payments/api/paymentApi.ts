import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  chargeStateSchema, paymentFilterSchema, paymentPreferencesSchema, paymentRowSchema,
  raastQrSchema, reasonSchema, recordPaymentSchema, shiftCloseSummarySchema, voidChargeSchema,
  type PaymentFilter, type RecordPaymentInput, type VoidChargeInput,
} from "../schemas/paymentSchema";

export function recordPayment(input: RecordPaymentInput) {
  return apiCall(
    "POST", "/record_payment", { input: recordPaymentSchema.parse(input) }, chargeStateSchema,
  );
}

export function reversePayment(id: number, reason: string) {
  const input = { reason: reasonSchema.parse(reason) };
  return apiCall("POST", "/reverse_payment", { id, input }, chargeStateSchema);
}

export function voidCharge(id: number, input: VoidChargeInput) {
  return apiCall(
    "POST", "/void_visit_charge", { id, input: voidChargeSchema.parse(input) }, chargeStateSchema,
  );
}

export function getChargeState(id: number) {
  return apiCall("GET", "/get_charge_state", { id }, chargeStateSchema);
}

export function listPayments(filter: PaymentFilter) {
  const input = paymentFilterSchema.parse(filter);
  return apiCall("POST", "/list_payments", { input }, z.array(paymentRowSchema));
}

export function getShiftCloseSummary(shiftId: number) {
  return apiCall("GET", "/get_shift_close_summary", { shiftId }, shiftCloseSummarySchema);
}

export function getPaymentPreferences() {
  return apiCall("GET", "/get_payment_preferences", undefined, paymentPreferencesSchema);
}

export function generateRaastQr(amountPaise: number, billReference: string) {
  return apiCall(
    "POST", "/generate_raast_qr", { input: { amountPaise, billReference } }, raastQrSchema,
  );
}
