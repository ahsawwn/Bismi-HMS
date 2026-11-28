import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { createIncome, deleteIncome, listIncomes } from "../api/incomeApi";
import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";

export const incomeKeys = {
  all: ["income"] as const,
  list: () => [...incomeKeys.all, "list"] as const,
};

export function useIncomes() {
  return useQuery({ queryKey: incomeKeys.list(), queryFn: listIncomes });
}

function useInvalidateIncome() {
  const queryClient = useQueryClient();
  return () => invalidateFinancialViews(queryClient);
}

export function useCreateIncome() {
  const invalidate = useInvalidateIncome();
  return useMutation({ mutationFn: createIncome, onSuccess: invalidate });
}

export function useDeleteIncome() {
  const invalidate = useInvalidateIncome();
  return useMutation({ mutationFn: deleteIncome, onSuccess: invalidate });
}
