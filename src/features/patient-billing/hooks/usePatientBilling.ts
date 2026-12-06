import { keepPreviousData, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";
import {
  collectBulkPayments, getBillingSummary, listOutstandingPatients, listPatientCharges,
  listPatientPayments,
} from "../api/patientBillingApi";
import type { ChargeFilter } from "../schemas/patientBillingSchema";

/** Root is listed in `FINANCIAL_VIEW_QUERY_KEYS`, so every payment refreshes it. */
export const billingKeys = {
  all: ["patient-billing"] as const,
  summary: (patientId: number) => [...billingKeys.all, "summary", patientId] as const,
  charges: (patientId: number, filter: ChargeFilter) =>
    [...billingKeys.all, "charges", patientId, filter] as const,
  payments: (patientId: number) => [...billingKeys.all, "payments", patientId] as const,
  outstanding: (since: string | null) => [...billingKeys.all, "outstanding", since] as const,
};

export function useBillingSummary(patientId: number, enabled = true) {
  return useQuery({
    queryKey: billingKeys.summary(patientId),
    queryFn: () => getBillingSummary(patientId),
    enabled,
  });
}

export function usePatientCharges(patientId: number, filter: ChargeFilter) {
  return useQuery({
    queryKey: billingKeys.charges(patientId, filter),
    queryFn: () => listPatientCharges(patientId, filter),
    placeholderData: keepPreviousData,
  });
}

export function usePatientPayments(patientId: number) {
  return useQuery({
    queryKey: billingKeys.payments(patientId),
    queryFn: () => listPatientPayments(patientId),
  });
}

export function useOutstandingPatients(since: string | null, enabled = true) {
  return useQuery({
    queryKey: billingKeys.outstanding(since),
    queryFn: () => listOutstandingPatients(since),
    enabled,
  });
}

export function useCollectBulk() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: collectBulkPayments,
    onSuccess: () => invalidateFinancialViews(queryClient),
  });
}
