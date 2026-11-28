import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  createExpense,
  deleteExpense,
  listExpenses,
} from "../api/expenseApi";
import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";

export const expenseKeys = {
  all: ["expenses"] as const,
  list: () => [...expenseKeys.all, "list"] as const,
};

export function useExpenses() {
  return useQuery({
    queryKey: expenseKeys.list(),
    queryFn: listExpenses,
  });
}

function useInvalidateExpenses() {
  const queryClient = useQueryClient();
  return () => invalidateFinancialViews(queryClient);
}

export function useCreateExpense() {
  const invalidate = useInvalidateExpenses();
  return useMutation({ mutationFn: createExpense, onSuccess: invalidate });
}

export function useDeleteExpense() {
  const invalidate = useInvalidateExpenses();
  return useMutation({ mutationFn: deleteExpense, onSuccess: invalidate });
}
