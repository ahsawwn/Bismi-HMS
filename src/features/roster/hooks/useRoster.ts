import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  bulkAssignRoster,
  deleteRosterEntry,
  getMyRoster,
  listRoster,
  saveRosterEntry,
} from "../api/rosterApi";

export const rosterKeys = {
  all: ["roster"] as const,
  range: (from: string, to: string) => [...rosterKeys.all, "range", from, to] as const,
  mine: (from: string, to: string) => [...rosterKeys.all, "mine", from, to] as const,
};

export function useRosterRange(from: string, to: string) {
  return useQuery({ queryKey: rosterKeys.range(from, to), queryFn: () => listRoster(from, to) });
}

export function useMyRoster(from: string, to: string) {
  return useQuery({ queryKey: rosterKeys.mine(from, to), queryFn: () => getMyRoster(from, to) });
}

function useRosterMutation<TArgs, TResult>(mutationFn: (args: TArgs) => Promise<TResult>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: rosterKeys.all }),
  });
}

export const useSaveRosterEntry = () => useRosterMutation(saveRosterEntry);
export const useBulkAssignRoster = () => useRosterMutation(bulkAssignRoster);
export const useDeleteRosterEntry = () => useRosterMutation(deleteRosterEntry);
