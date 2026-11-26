import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { createIncome, deleteIncome, listIncomes } from "../api/incomeApi";

export const incomeKeys = {
  all: ["income"] as const,
  list: () => [...incomeKeys.all, "list"] as const,
};

export function useIncomes() {
  return useQuery({ queryKey: incomeKeys.list(), queryFn: listIncomes });
}

export function useCreateIncome() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: createIncome,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: incomeKeys.all }),
  });
}

export function useDeleteIncome() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: deleteIncome,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: incomeKeys.all }),
  });
}
