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

export const pharmacyKeys = {
  all: ["pharmacy"] as const,
  items: () => [...pharmacyKeys.all, "items"] as const,
  movements: (itemId?: number) => [...pharmacyKeys.all, "movements", itemId ?? null] as const,
  lowStock: () => [...pharmacyKeys.all, "low-stock"] as const,
};

export function usePharmacyItems() {
  return useQuery({ queryKey: pharmacyKeys.items(), queryFn: listPharmacyItems });
}

export function usePharmacyLowStock() {
  return useQuery({ queryKey: pharmacyKeys.lowStock(), queryFn: pharmacyLowStockCount });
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
    queryClient.invalidateQueries({ queryKey: pharmacyKeys.all });
    // Stock movements post income/expense rows used by the daily books.
    queryClient.invalidateQueries({ queryKey: ["income"] });
    queryClient.invalidateQueries({ queryKey: ["expense"] });
    queryClient.invalidateQueries({ queryKey: ["daily-records"] });
    queryClient.invalidateQueries({ queryKey: ["dashboard"] });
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
