import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { queueKeys } from "@/features/queue/hooks/useQueue";
import { visitKeys } from "@/features/visits/hooks/useVisits";
import {
  getConsultation,
  getPrintReadiness,
  saveConsultation,
} from "../api/consultationApi";

export const consultationKeys = {
  all: ["consultations"] as const,
  detail: (visitId: number) => [...consultationKeys.all, "detail", visitId] as const,
  readiness: (visitId: number) => [...consultationKeys.all, "readiness", visitId] as const,
};

export function useConsultation(visitId: number, enabled = true) {
  return useQuery({
    queryKey: consultationKeys.detail(visitId),
    queryFn: () => getConsultation(visitId),
    enabled: enabled && Number.isFinite(visitId) && visitId > 0,
  });
}

export function usePrintReadiness(visitId: number, enabled = true) {
  return useQuery({
    queryKey: consultationKeys.readiness(visitId),
    queryFn: () => getPrintReadiness(visitId),
    enabled: enabled && Number.isFinite(visitId) && visitId > 0,
  });
}

export function useSaveConsultation() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: saveConsultation,
    onSuccess: (consultation) => {
      const visitId = consultation.visitId;
      void Promise.all([
        queryClient.invalidateQueries({ queryKey: consultationKeys.detail(visitId) }),
        queryClient.invalidateQueries({ queryKey: consultationKeys.readiness(visitId) }),
        queryClient.invalidateQueries({ queryKey: visitKeys.all }),
        queryClient.invalidateQueries({ queryKey: queueKeys.all }),
      ]);
    },
  });
}
