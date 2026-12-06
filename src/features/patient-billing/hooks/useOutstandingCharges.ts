import { usePatientCharges } from "./usePatientBilling";
import { isCollectable } from "../lib/billing";
import type { BillingCharge, ChargeFilter } from "../schemas/patientBillingSchema";

const ALL_UNPAID: ChargeFilter = { status: "unpaid", from: null, to: null, includeVoided: false };

/** Every charge still owing, any date: what "Pay all outstanding" collects. */
export function useOutstandingCharges(patientId: number, enabled: boolean): () => BillingCharge[] {
  const query = usePatientCharges(patientId, ALL_UNPAID);
  return () => (enabled ? (query.data ?? []).filter(isCollectable) : []);
}
