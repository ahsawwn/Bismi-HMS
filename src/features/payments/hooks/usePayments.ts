import { keepPreviousData, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";
import {
  generateRaastQr, getChargeState, getPaymentPreferences, getShiftCloseSummary, listPayments,
  recordPayment, reversePayment, voidCharge,
} from "../api/paymentApi";
import type { PaymentFilter, VoidChargeInput } from "../schemas/paymentSchema";

export const paymentKeys = {
  all: ["payments"] as const,
  charge: (id: number) => [...paymentKeys.all, "charge", id] as const,
  list: (filter: PaymentFilter) => [...paymentKeys.all, "list", filter] as const,
  shift: (id: number) => [...paymentKeys.all, "shift", id] as const,
  preferences: () => [...paymentKeys.all, "preferences"] as const,
  raast: (amountPaise: number, reference: string) =>
    [...paymentKeys.all, "raast", amountPaise, reference] as const,
};

/** Every payment and reversal of one charge; loaded when its row is opened. */
export function useChargeState(id: number, enabled: boolean) {
  return useQuery({
    queryKey: paymentKeys.charge(id),
    queryFn: () => getChargeState(id),
    enabled,
  });
}

export function usePayments(filter: PaymentFilter) {
  return useQuery({
    queryKey: paymentKeys.list(filter),
    queryFn: () => listPayments(filter),
    enabled: filter.from <= filter.to,
    placeholderData: keepPreviousData,
  });
}

export function useShiftCloseSummary(shiftId: number) {
  return useQuery({
    queryKey: paymentKeys.shift(shiftId),
    queryFn: () => getShiftCloseSummary(shiftId),
    refetchInterval: 10_000,
  });
}

export function usePaymentPreferences() {
  return useQuery({ queryKey: paymentKeys.preferences(), queryFn: getPaymentPreferences });
}

export function useRaastQr(amountPaise: number, reference: string, enabled: boolean) {
  return useQuery({
    queryKey: paymentKeys.raast(amountPaise, reference),
    queryFn: () => generateRaastQr(amountPaise, reference),
    enabled: enabled && amountPaise > 0,
  });
}

/** Settings → Test QR: always a fresh code, nothing cached. */
export function useTestRaastQr() {
  return useMutation({ mutationFn: () => generateRaastQr(100, "TEST") });
}

function useInvalidateMoney() {
  const queryClient = useQueryClient();
  return () => invalidateFinancialViews(queryClient);
}

export function useRecordPayment() {
  const invalidate = useInvalidateMoney();
  return useMutation({ mutationFn: recordPayment, onSuccess: invalidate });
}

export function useReversePayment() {
  const invalidate = useInvalidateMoney();
  return useMutation({
    mutationFn: ({ id, reason }: { id: number; reason: string }) => reversePayment(id, reason),
    onSuccess: invalidate,
  });
}

export function useVoidCharge() {
  const invalidate = useInvalidateMoney();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: VoidChargeInput }) => voidCharge(id, input),
    onSuccess: invalidate,
  });
}
