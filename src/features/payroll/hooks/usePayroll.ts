import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  createSalaryPayment,
  deleteSalaryPayment,
  listPayroll,
} from "../api/payrollApi";
import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";

export const payrollKeys = {
  all: ["payroll"] as const,
  list: (month: string) => [...payrollKeys.all, "list", month] as const,
};

export function usePayroll(month: string) {
  return useQuery({
    queryKey: payrollKeys.list(month),
    queryFn: () => listPayroll(month),
  });
}

function useInvalidatePayroll() {
  const queryClient = useQueryClient();
  return () => invalidateFinancialViews(queryClient);
}

export function useCreateSalaryPayment() {
  const invalidate = useInvalidatePayroll();
  return useMutation({ mutationFn: createSalaryPayment, onSuccess: invalidate });
}

export function useDeleteSalaryPayment() {
  const invalidate = useInvalidatePayroll();
  return useMutation({ mutationFn: deleteSalaryPayment, onSuccess: invalidate });
}
