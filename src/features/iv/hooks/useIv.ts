import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { dashboardKeys } from "@/features/dashboard/hooks/useDashboard";
import { ipdKeys } from "@/features/ipd/hooks/useIpd";
import { visitKeys } from "@/features/visits/hooks/useVisits";
import {
  addIvNote,
  convertIvToIpd,
  createIvRecording,
  getIvVitals,
  listDoctorActiveIvOrders,
  listIvAdditives,
  listIvFluids,
  listIvNotes,
  listPatientIvRecordings,
  listPendingIvRecordings,
  listVisitIvRecordings,
  listWardIvOrders,
  pauseIvOrder,
  resumeIvOrder,
} from "../api/ivApi";
import { getIvSlipData } from "../api/ivSlipApi";

export const ivKeys = {
  all: ["iv"] as const,
  pending: () => [...ivKeys.all, "pending"] as const,
  patient: (patientId: number) => [...ivKeys.all, "patient", patientId] as const,
  visit: (visitId: number) => [...ivKeys.all, "visit", visitId] as const,
  slip: (visitId: number) => [...ivKeys.all, "slip", visitId] as const,
  fluids: () => [...ivKeys.all, "fluids"] as const,
  additives: () => [...ivKeys.all, "additives"] as const,
  ward: (wardId: number) => [...ivKeys.all, "ward", wardId] as const,
  doctorActive: () => [...ivKeys.all, "doctorActive"] as const,
  notes: (ivOrderId: number) => [...ivKeys.all, "notes", ivOrderId] as const,
  vitals: (ivOrderId: number) => [...ivKeys.all, "vitals", ivOrderId] as const,
};

/** IV fluid/additive catalog, for the doctor's ordering combobox. */
export function useIvFluids() {
  return useQuery({ queryKey: ivKeys.fluids(), queryFn: listIvFluids, staleTime: 5 * 60_000 });
}

export function useIvAdditives() {
  return useQuery({ queryKey: ivKeys.additives(), queryFn: listIvAdditives, staleTime: 5 * 60_000 });
}

export function useWardIvOrders(wardId: number, enabled = true) {
  return useQuery({
    queryKey: ivKeys.ward(wardId),
    queryFn: () => listWardIvOrders(wardId),
    enabled: enabled && Number.isInteger(wardId) && wardId > 0,
  });
}

export function useDoctorActiveIvOrders(enabled = true) {
  return useQuery({ queryKey: ivKeys.doctorActive(), queryFn: listDoctorActiveIvOrders, enabled });
}

export function useIvNotes(ivOrderId: number, enabled = true) {
  return useQuery({
    queryKey: ivKeys.notes(ivOrderId),
    queryFn: () => listIvNotes(ivOrderId),
    enabled: enabled && Number.isInteger(ivOrderId) && ivOrderId > 0,
  });
}

export function useIvVitals(ivOrderId: number, enabled = true) {
  return useQuery({
    queryKey: ivKeys.vitals(ivOrderId),
    queryFn: () => getIvVitals(ivOrderId),
    enabled: enabled && Number.isInteger(ivOrderId) && ivOrderId > 0,
  });
}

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

export function usePauseIvOrder() {
  return useMutation({
    mutationFn: ({ ivOrderId, reason }: { ivOrderId: number; reason: string | null }) =>
      pauseIvOrder(ivOrderId, reason),
    onSuccess: useInvalidateIv(),
  });
}

export function useResumeIvOrder() {
  return useMutation({
    mutationFn: resumeIvOrder,
    onSuccess: useInvalidateIv(),
  });
}

export function useAddIvNote() {
  const queryClient = useQueryClient();
  const invalidate = useInvalidateIv();
  return useMutation({
    mutationFn: ({ ivOrderId, note }: { ivOrderId: number; note: string }) =>
      addIvNote(ivOrderId, note),
    onSuccess: (_, { ivOrderId }) => {
      invalidate();
      void queryClient.invalidateQueries({ queryKey: ivKeys.notes(ivOrderId) });
    },
  });
}
