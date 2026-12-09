import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { getSeedStatus, seedBismiDefaults } from "../api/seedApi";

export const seedKeys = {
  status: () => ["setup", "seed-status"] as const,
};

export function useSeedStatus(enabled = true) {
  return useQuery({ queryKey: seedKeys.status(), queryFn: getSeedStatus, enabled });
}

export function useSeedBismiDefaults() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: seedBismiDefaults,
    // The seed adds doctors, wards, beds, staff and users: refetch everything.
    onSuccess: () => queryClient.invalidateQueries(),
  });
}
