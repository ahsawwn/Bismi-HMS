import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  createExpense,
  deleteExpense,
  listExpensePeople,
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

/** Staff and doctors an expense can name (names only, no salaries). */
export function useExpensePeople(enabled = true) {
  return useQuery({
    queryKey: [...expenseKeys.all, "people"],
    queryFn: listExpensePeople,
    enabled,
    staleTime: 5 * 60_000,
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
