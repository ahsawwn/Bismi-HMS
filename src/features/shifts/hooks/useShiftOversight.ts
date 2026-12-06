import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";
import {
  forceShift,
  getCashierShift,
  listActiveShifts,
  listShiftsRange,
  type ForceKind,
} from "../api/oversightApi";
import type { ForceShiftAction, ShiftRangeQuery } from "../schemas/oversightSchema";
import { shiftKeys } from "./useShifts";

export const oversightKeys = {
  cashier: () => [...shiftKeys.all, "cashier"] as const,
  active: () => [...shiftKeys.all, "oversight", "active"] as const,
  range: (query: ShiftRangeQuery) => [...shiftKeys.all, "oversight", "range", query] as const,
};

export function useCashierShift(enabled = true) {
  return useQuery({
    queryKey: oversightKeys.cashier(),
    queryFn: getCashierShift,
    enabled,
    refetchInterval: 30_000,
  });
}

export function useActiveShifts() {
  return useQuery({
    queryKey: oversightKeys.active(),
    queryFn: listActiveShifts,
    refetchInterval: 30_000,
  });
}

export function useShiftsRange(query: ShiftRangeQuery) {
  return useQuery({
    queryKey: oversightKeys.range(query),
    queryFn: () => listShiftsRange(query),
    enabled: query.fromDate <= query.toDate,
    refetchInterval: 60_000,
  });
}

export function useForceShift() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ kind, input }: { kind: ForceKind; input: ForceShiftAction }) =>
      forceShift(kind, input),
    onSuccess: () => invalidateFinancialViews(queryClient),
  });
}
