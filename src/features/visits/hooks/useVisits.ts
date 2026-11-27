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
import { dailyRecordKeys } from "@/features/daily-records/hooks/useDailyRecords";
import { dashboardKeys } from "@/features/dashboard/hooks/useDashboard";
import { invoiceKeys } from "@/features/invoices/hooks/useInvoices";
import { searchKeys } from "@/features/search/hooks/useGlobalSearch";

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
    refetchInterval: 20_000,
  });
}

function useInvalidateVisits() {
  const queryClient = useQueryClient();
  return () => {
    void Promise.all([
      queryClient.invalidateQueries({ queryKey: visitKeys.all }),
      queryClient.invalidateQueries({ queryKey: invoiceKeys.all }),
      queryClient.invalidateQueries({ queryKey: dailyRecordKeys.all }),
      queryClient.invalidateQueries({ queryKey: dashboardKeys.all }),
      queryClient.invalidateQueries({ queryKey: searchKeys.all }),
    ]);
  };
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
