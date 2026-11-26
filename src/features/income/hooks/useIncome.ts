import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { createIncome, deleteIncome, listIncomes } from "../api/incomeApi";
import { dailyRecordKeys } from "@/features/daily-records/hooks/useDailyRecords";
import { dashboardKeys } from "@/features/dashboard/hooks/useDashboard";

export const incomeKeys = {
  all: ["income"] as const,
  list: () => [...incomeKeys.all, "list"] as const,
};

export function useIncomes() {
  return useQuery({ queryKey: incomeKeys.list(), queryFn: listIncomes });
}

function useInvalidateIncome() {
  const queryClient = useQueryClient();
  return () => {
    void Promise.all([
      queryClient.invalidateQueries({ queryKey: incomeKeys.all }),
      queryClient.invalidateQueries({ queryKey: dailyRecordKeys.all }),
      queryClient.invalidateQueries({ queryKey: dashboardKeys.all }),
    ]);
  };
}

export function useCreateIncome() {
  const invalidate = useInvalidateIncome();
  return useMutation({ mutationFn: createIncome, onSuccess: invalidate });
}

export function useDeleteIncome() {
  const invalidate = useInvalidateIncome();
  return useMutation({ mutationFn: deleteIncome, onSuccess: invalidate });
}
