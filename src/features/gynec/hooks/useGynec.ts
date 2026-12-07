import { keepPreviousData, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import * as api from "../api/gynecApi";

export const gynecKeys = {
  all: ["gynec"] as const,
  context: (visitId: number) => [...gynecKeys.all, "context", visitId] as const,
  record: (patientId: number) => [...gynecKeys.all, "record", patientId] as const,
  pregnancies: (patientId: number) => [...gynecKeys.all, "pregnancies", patientId] as const,
  drugs: (names: string[], weeks: number | null) => [...gynecKeys.all, "drugs", weeks, ...names] as const,
  image: (reportId: number, index: number) => [...gynecKeys.all, "image", reportId, index] as const,
};

export function useGynecContext(visitId: number, enabled = true) {
  return useQuery({
    queryKey: gynecKeys.context(visitId),
    queryFn: () => api.getGynecContext(visitId),
    enabled: enabled && visitId > 0,
  });
}

export function useObstetricRecord(patientId: number, enabled = true) {
  return useQuery({
    queryKey: gynecKeys.record(patientId),
    queryFn: () => api.getObstetricRecord(patientId),
    enabled: enabled && patientId > 0,
  });
}

export function usePregnancies(patientId: number, enabled = true) {
  return useQuery({
    queryKey: gynecKeys.pregnancies(patientId),
    queryFn: () => api.listPregnancies(patientId),
    enabled: enabled && patientId > 0,
  });
}

/** Advice for every medicine row at once; blank rows are skipped. */
export function useDrugChecks(names: string[], weeks: number | null, enabled: boolean) {
  const typed = names.map((name) => name.trim()).filter((name) => name.length >= 3);
  return useQuery({
    queryKey: gynecKeys.drugs(typed, weeks),
    queryFn: () => api.checkDrugs(typed, weeks),
    enabled: enabled && typed.length > 0,
    placeholderData: keepPreviousData,
    staleTime: 60_000,
  });
}

export function useUltrasoundImage(reportId: number, index: number) {
  return useQuery({
    queryKey: gynecKeys.image(reportId, index),
    queryFn: () => api.getUltrasoundImage(reportId, index),
    staleTime: Infinity,
  });
}

/** Every gynec write refreshes all gynec reads (context, record, lists). */
export function useGynecMutation<TArgs, TResult>(fn: (args: TArgs) => Promise<TResult>) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: fn,
    onSuccess: () => void client.invalidateQueries({ queryKey: gynecKeys.all }),
  });
}
