import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";
import {
  consumeFromTrolley,
  createTrolleyItem,
  disposeTrolleyStock,
  getTrolleyItem,
  getTrolleyStatus,
  listTrolleyActivity,
  listTrolleyExpiring,
  listTrolleyItems,
  listTrolleySources,
  listTrolleyVisitOptions,
  restockTrolley,
  seedTrolleyItems,
  updateTrolleyItem,
} from "../api/trolleyApi";
import type { ConsumeInput, DisposeInput, RestockInput, SaveTrolleyItemInput } from "../schemas/trolleySchema";

/** Under the pharmacy root, so `invalidateFinancialViews` refreshes the trolley too. */
export const trolleyKeys = {
  all: ["pharmacy", "trolley"] as const,
  items: () => [...trolleyKeys.all, "items"] as const,
  item: (id: number) => [...trolleyKeys.all, "item", id] as const,
  status: () => [...trolleyKeys.all, "status"] as const,
  expiring: () => [...trolleyKeys.all, "expiring"] as const,
  activity: (from: string | null, to: string | null, limit?: number) =>
    [...trolleyKeys.all, "activity", from, to, limit ?? null] as const,
  sources: () => [...trolleyKeys.all, "sources"] as const,
  visits: () => [...trolleyKeys.all, "visits"] as const,
};

export const useTrolleyItems = () =>
  useQuery({ queryKey: trolleyKeys.items(), queryFn: listTrolleyItems });

export const useTrolleyItem = (id: number | null) =>
  useQuery({
    queryKey: trolleyKeys.item(id ?? 0),
    queryFn: () => getTrolleyItem(id ?? 0),
    enabled: id !== null,
  });

export const useTrolleyStatus = (enabled = true) =>
  useQuery({ queryKey: trolleyKeys.status(), queryFn: getTrolleyStatus, enabled });

export const useTrolleyExpiring = () =>
  useQuery({ queryKey: trolleyKeys.expiring(), queryFn: listTrolleyExpiring });

export const useTrolleyActivity = (from: string | null, to: string | null, limit?: number) =>
  useQuery({
    queryKey: trolleyKeys.activity(from, to, limit),
    queryFn: () => listTrolleyActivity({ dateFrom: from, dateTo: to, limit }),
  });

export const useTrolleySources = (enabled: boolean) =>
  useQuery({ queryKey: trolleyKeys.sources(), queryFn: listTrolleySources, enabled });

export const useTrolleyVisitOptions = (enabled: boolean) =>
  useQuery({ queryKey: trolleyKeys.visits(), queryFn: listTrolleyVisitOptions, enabled });

function useInvalidate() {
  const queryClient = useQueryClient();
  // Restocks move main-pharmacy stock; visit-linked use adds a visit charge.
  return () => invalidateFinancialViews(queryClient);
}

export function useSaveTrolleyItem() {
  const invalidate = useInvalidate();
  return useMutation({
    mutationFn: (args: { id?: number; input: SaveTrolleyItemInput }) =>
      args.id ? updateTrolleyItem(args.id, args.input) : createTrolleyItem(args.input),
    onSuccess: invalidate,
  });
}

export function useRestockTrolley() {
  const invalidate = useInvalidate();
  return useMutation({ mutationFn: (input: RestockInput) => restockTrolley(input), onSuccess: invalidate });
}

export function useConsumeFromTrolley() {
  const invalidate = useInvalidate();
  return useMutation({ mutationFn: (input: ConsumeInput) => consumeFromTrolley(input), onSuccess: invalidate });
}

export function useDisposeTrolleyStock() {
  const invalidate = useInvalidate();
  return useMutation({ mutationFn: (input: DisposeInput) => disposeTrolleyStock(input), onSuccess: invalidate });
}

export function useSeedTrolleyItems() {
  const invalidate = useInvalidate();
  return useMutation({ mutationFn: seedTrolleyItems, onSuccess: invalidate });
}
