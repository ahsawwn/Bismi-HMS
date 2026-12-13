import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";

import * as api from "../api/vialApi";

export const vialKeys = {
  all: ["vials"] as const,
  types: (all: boolean) => [...vialKeys.all, "types", all] as const,
  test: (id: number) => [...vialKeys.all, "test", id] as const,
  visit: (id: number) => [...vialKeys.all, "visit", id] as const,
  awaiting: () => [...vialKeys.all, "awaiting"] as const,
  dispatches: () => [...vialKeys.all, "dispatches"] as const,
  costs: () => [...vialKeys.all, "costs"] as const,
};

function useVialMutation<TArgs, TResult>(mutationFn: (args: TArgs) => Promise<TResult>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: vialKeys.all }),
  });
}

export const useVialTypes = (includeInactive = false) =>
  useQuery({ queryKey: vialKeys.types(includeInactive), queryFn: () => api.listVialTypes(includeInactive) });

export const useSaveVialType = () =>
  useVialMutation(({ id, input }: { id: number | null; input: api.SaveVialTypeInput }) => api.saveVialType(id, input));

export const useTestVials = (labTestId: number | null) =>
  useQuery({
    queryKey: vialKeys.test(labTestId ?? 0),
    queryFn: () => api.getLabTestVials(labTestId ?? 0),
    enabled: labTestId !== null,
  });

export const useSetTestVials = () =>
  useVialMutation(({ labTestId, vials }: { labTestId: number; vials: api.TestVial[] }) =>
    api.setLabTestVials(labTestId, vials));

export const useVialRequirements = (visitId: number, enabled = true) =>
  useQuery({ queryKey: vialKeys.visit(visitId), queryFn: () => api.getVialRequirements(visitId), enabled });

export const useRecordCollection = () =>
  useVialMutation(({ visitId, vials }: { visitId: number; vials: api.CollectVialInput[] }) =>
    api.recordVialCollection(visitId, vials));

export const useRejectVial = () =>
  useVialMutation(({ id, reason }: { id: number; reason: string }) => api.rejectVial(id, reason));

export const useAwaitingDispatch = () =>
  useQuery({ queryKey: vialKeys.awaiting(), queryFn: api.listVialsAwaitingDispatch, refetchInterval: 30_000 });

export const useExternalDispatches = () =>
  useQuery({ queryKey: vialKeys.dispatches(), queryFn: () => api.listExternalDispatches() });

export const useCreateDispatch = () =>
  useVialMutation(({ ids, notes }: { ids: number[]; notes: string | null }) => api.createExternalDispatch(ids, notes));

export const useFinishDispatch = () =>
  useVialMutation(({ id, to }: { id: number; to: "received" | "cancelled" }) =>
    to === "received" ? api.markDispatchReceived(id) : api.cancelExternalDispatch(id));

export function usePayDispatch() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, costPaise, receipt }: { id: number; costPaise: number; receipt: string | null }) =>
      api.recordDispatchPayment(id, costPaise, receipt),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: vialKeys.all });
      await invalidateFinancialViews(queryClient);
    },
  });
}

export const useExternalCosts = () => useQuery({ queryKey: vialKeys.costs(), queryFn: api.listLabExternalCosts });

export const useSetExternalCost = () =>
  useVialMutation(({ labTestId, paise }: { labTestId: number; paise: number }) =>
    api.setLabTestExternalCost(labTestId, paise));
