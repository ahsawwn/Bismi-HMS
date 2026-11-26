import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  createSalaryPayment,
  deleteSalaryPayment,
  listPayroll,
} from "../api/payrollApi";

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

export function useCreateSalaryPayment() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: createSalaryPayment,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: payrollKeys.all }),
  });
}

export function useDeleteSalaryPayment() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: deleteSalaryPayment,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: payrollKeys.all }),
  });
}
