import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  addVisitCharge,
  createVisit,
  deleteVisit,
  deleteVisitCharge,
  getVisit,
  listVisits,
  setVisitStatus,
} from "../api/visitApi";
import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";

export const visitKeys = {
  all: ["visits"] as const,
  list: (shiftId?: number) => [...visitKeys.all, "list", shiftId ?? "all"] as const,
  detail: (id: number) => [...visitKeys.all, "detail", id] as const,
};

export function useVisits(shiftId?: number) {
  return useQuery({
    queryKey: visitKeys.list(shiftId),
    queryFn: () => listVisits(shiftId),
    refetchInterval: 20_000,
  });
}

export function useVisit(id: number) {
  return useQuery({
    queryKey: visitKeys.detail(id),
    queryFn: () => getVisit(id),
    enabled: Number.isFinite(id) && id > 0,
    refetchInterval: 20_000,
  });
}

function useInvalidateVisits() {
  const queryClient = useQueryClient();
  return () => invalidateFinancialViews(queryClient);
}

export function useCreateVisit() {
  const invalidate = useInvalidateVisits();
  return useMutation({ mutationFn: createVisit, onSuccess: invalidate });
}

export function useSetVisitStatus() {
  const invalidate = useInvalidateVisits();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: Parameters<typeof setVisitStatus>[1] }) =>
      setVisitStatus(id, input),
    onSuccess: invalidate,
  });
}

export function useAddVisitCharge() {
  const invalidate = useInvalidateVisits();
  return useMutation({ mutationFn: addVisitCharge, onSuccess: invalidate });
}

export function useDeleteVisitCharge() {
  const invalidate = useInvalidateVisits();
  return useMutation({ mutationFn: deleteVisitCharge, onSuccess: invalidate });
}

export function useDeleteVisit() {
  const invalidate = useInvalidateVisits();
  return useMutation({ mutationFn: deleteVisit, onSuccess: invalidate });
}
