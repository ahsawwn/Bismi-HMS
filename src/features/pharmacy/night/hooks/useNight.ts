import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";
import {
  discardNightStock,
  dispenseNight,
  getNightCycle,
  getNightStatus,
  importNightItems,
  listNightCandidates,
  listNightCycles,
  listNightDiscrepancies,
  listNightItems,
  listNightStock,
  runCycleAction,
  saveNightItem,
  type CycleAction,
} from "../api/nightApi";
import type { DiscardInput, DispenseInput, SaveNightItemInput } from "../schemas/nightSchema";

/** Under the pharmacy root, so `invalidateFinancialViews` refreshes night views too. */
export const nightKeys = {
  all: ["pharmacy", "night"] as const,
  status: () => [...nightKeys.all, "status"] as const,
  stock: () => [...nightKeys.all, "stock"] as const,
  items: () => [...nightKeys.all, "items"] as const,
  candidates: () => [...nightKeys.all, "candidates"] as const,
  cycles: (from: string, to: string) => [...nightKeys.all, "cycles", from, to] as const,
  cycle: (id: number) => [...nightKeys.all, "cycle", id] as const,
  discrepancies: (from: string, to: string) => [...nightKeys.all, "discrepancies", from, to] as const,
};

/** The status follows the clock (windows, auto open/close), so it refreshes each minute. */
export const useNightStatus = () =>
  useQuery({ queryKey: nightKeys.status(), queryFn: getNightStatus, refetchInterval: 60_000 });

export const useNightStock = () =>
  useQuery({ queryKey: nightKeys.stock(), queryFn: listNightStock, refetchInterval: 60_000 });

export const useNightItems = () => useQuery({ queryKey: nightKeys.items(), queryFn: listNightItems });

export const useNightCandidates = (enabled: boolean) =>
  useQuery({ queryKey: nightKeys.candidates(), queryFn: listNightCandidates, enabled });

export const useNightCycles = (from: string, to: string) =>
  useQuery({ queryKey: nightKeys.cycles(from, to), queryFn: () => listNightCycles(from, to) });

export const useNightCycle = (id: number | null) =>
  useQuery({
    queryKey: nightKeys.cycle(id ?? 0),
    queryFn: () => getNightCycle(id ?? 0),
    enabled: id !== null,
  });

export const useNightDiscrepancies = (from: string, to: string) =>
  useQuery({
    queryKey: nightKeys.discrepancies(from, to),
    queryFn: () => listNightDiscrepancies(from, to),
  });

function useInvalidate() {
  const queryClient = useQueryClient();
  // Cycles move main-pharmacy stock; dispensing adds charges or income.
  return () => invalidateFinancialViews(queryClient);
}

export function useCycleAction() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: (args: { action: CycleAction; notes: string | null }) => runCycleAction(args.action, args.notes),
    onSuccess: invalidate,
  });
}

export function useDispenseNight() {
  const invalidate = useInvalidate();
  return useMutation({ mutationFn: (input: DispenseInput) => dispenseNight(input), onSuccess: invalidate });
}

export function useDiscardNightStock() {
  const invalidate = useInvalidate();
  return useMutation({ mutationFn: (input: DiscardInput) => discardNightStock(input), onSuccess: invalidate });
}

export function useSaveNightItem() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: (args: { id?: number; input: SaveNightItemInput }) => saveNightItem(args.id, args.input),
    onSuccess: invalidate,
  });
}

export function useImportNightItems() {
  const invalidate = useInvalidate();
  return useMutation({ mutationFn: (ids: number[]) => importNightItems(ids), onSuccess: invalidate });
}
