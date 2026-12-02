import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { dashboardKeys } from "@/features/dashboard/hooks/useDashboard";
import { ipdKeys } from "@/features/ipd/hooks/useIpd";
import { visitKeys } from "@/features/visits/hooks/useVisits";
import {
  convertIvToIpd,
  createIvRecording,
  listPatientIvRecordings,
  listPendingIvRecordings,
  listVisitIvRecordings,
} from "../api/ivApi";
import { getIvSlipData } from "../api/ivSlipApi";

export const ivKeys = {
  all: ["iv"] as const,
  pending: () => [...ivKeys.all, "pending"] as const,
  patient: (patientId: number) => [...ivKeys.all, "patient", patientId] as const,
  visit: (visitId: number) => [...ivKeys.all, "visit", visitId] as const,
  slip: (visitId: number) => [...ivKeys.all, "slip", visitId] as const,
};

export function usePendingIvRecordings(enabled = true) {
  return useQuery({
    queryKey: ivKeys.pending(),
    queryFn: listPendingIvRecordings,
    enabled,
  });
}

export function useVisitIvRecordings(visitId: number, enabled = true) {
  return useQuery({
    queryKey: ivKeys.visit(visitId),
    queryFn: () => listVisitIvRecordings(visitId),
    enabled: enabled && Number.isInteger(visitId) && visitId > 0,
  });
}

/** Slip contents, including the verification code the pharmacy checks against. */
export function useIvSlip(visitId: number, enabled = true) {
  return useQuery({
    queryKey: ivKeys.slip(visitId),
    queryFn: () => getIvSlipData(visitId),
    enabled: enabled && Number.isInteger(visitId) && visitId > 0,
  });
}

export function usePatientIvRecordings(patientId: number) {
  return useQuery({
    queryKey: ivKeys.patient(patientId),
    queryFn: () => listPatientIvRecordings(patientId),
    enabled: Number.isInteger(patientId) && patientId > 0,
  });
}

function useInvalidateIv() {
  const queryClient = useQueryClient();
  return () => {
    void Promise.all([
      queryClient.invalidateQueries({ queryKey: ivKeys.all }),
      queryClient.invalidateQueries({ queryKey: ipdKeys.all }),
      queryClient.invalidateQueries({ queryKey: visitKeys.all }),
      queryClient.invalidateQueries({ queryKey: dashboardKeys.all }),
    ]);
  };
}

export function useCreateIvRecording() {
  return useMutation({
    mutationFn: createIvRecording,
    onSuccess: useInvalidateIv(),
  });
}

export function useConvertIvToIpd() {
  return useMutation({
    mutationFn: convertIvToIpd,
    onSuccess: useInvalidateIv(),
  });
}
