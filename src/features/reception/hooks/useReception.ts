import { useMutation, useQueryClient } from "@tanstack/react-query";

import { dashboardKeys } from "@/features/dashboard/hooks/useDashboard";
import { queueKeys } from "@/features/queue/hooks/useQueue";
import { visitKeys } from "@/features/visits/hooks/useVisits";
import { createReceptionVisit } from "../api/receptionApi";

export function useCreateReceptionVisit() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: createReceptionVisit,
    onSuccess: () =>
      Promise.all([
        queryClient.invalidateQueries({ queryKey: visitKeys.all }),
        queryClient.invalidateQueries({ queryKey: queueKeys.all }),
        queryClient.invalidateQueries({ queryKey: dashboardKeys.all }),
      ]),
  });
}
