import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  createPharmacyItem,
  listPharmacyItems,
  listPharmacyMovements,
  pharmacyLowStockCount,
  recordPharmacyMovement,
  updatePharmacyItem,
} from "../api/pharmacyApi";
import type {
  CreatePharmacyItemInput,
  CreatePharmacyMovementInput,
  UpdatePharmacyItemInput,
} from "../schemas/pharmacySchema";
import { dailyRecordKeys } from "@/features/daily-records/hooks/useDailyRecords";
import { dashboardKeys } from "@/features/dashboard/hooks/useDashboard";
import { expenseKeys } from "@/features/expenses/hooks/useExpenses";
import { incomeKeys } from "@/features/income/hooks/useIncome";
import { searchKeys } from "@/features/search/hooks/useGlobalSearch";

export const pharmacyKeys = {
  all: ["pharmacy"] as const,
  items: () => [...pharmacyKeys.all, "items"] as const,
  movements: (itemId?: number) => [...pharmacyKeys.all, "movements", itemId ?? null] as const,
  lowStock: () => [...pharmacyKeys.all, "low-stock"] as const,
};

export function usePharmacyItems() {
  return useQuery({ queryKey: pharmacyKeys.items(), queryFn: listPharmacyItems });
}

export function usePharmacyLowStock(enabled = true) {
  return useQuery({ queryKey: pharmacyKeys.lowStock(), queryFn: pharmacyLowStockCount, enabled });
}

export function usePharmacyMovements(itemId?: number) {
  return useQuery({
    queryKey: pharmacyKeys.movements(itemId),
    queryFn: () => listPharmacyMovements(itemId),
  });
}

function useInvalidatePharmacy() {
  const queryClient = useQueryClient();
  return () => {
    void Promise.all([
      queryClient.invalidateQueries({ queryKey: pharmacyKeys.all }),
      // Stock movements post income/expense rows used by the daily books.
      queryClient.invalidateQueries({ queryKey: incomeKeys.all }),
      queryClient.invalidateQueries({ queryKey: expenseKeys.all }),
      queryClient.invalidateQueries({ queryKey: dailyRecordKeys.all }),
      queryClient.invalidateQueries({ queryKey: dashboardKeys.all }),
      queryClient.invalidateQueries({ queryKey: searchKeys.all }),
    ]);
  };
}

export function useCreatePharmacyItem() {
  const invalidate = useInvalidatePharmacy();
  return useMutation({
    mutationFn: (input: CreatePharmacyItemInput) => createPharmacyItem(input),
    onSuccess: invalidate,
  });
}

export function useUpdatePharmacyItem() {
  const invalidate = useInvalidatePharmacy();
  return useMutation({
    mutationFn: (args: { id: number; input: UpdatePharmacyItemInput }) =>
      updatePharmacyItem(args.id, args.input),
    onSuccess: invalidate,
  });
}

export function useRecordPharmacyMovement() {
  const invalidate = useInvalidatePharmacy();
  return useMutation({
    mutationFn: (input: CreatePharmacyMovementInput) => recordPharmacyMovement(input),
    onSuccess: invalidate,
  });
}
