import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  createPrescription,
  deletePrescription,
  listPatientPrescriptions,
  listVisitPrescriptions,
  updatePrescription,
} from "../api/prescriptionApi";
import type { UpdatePrescriptionInput } from "../schemas/prescriptionSchema";

export const prescriptionKeys = {
  all: ["prescriptions"] as const,
  visit: (visitId: number) => [...prescriptionKeys.all, "visit", visitId] as const,
  patient: (patientId: number) => [...prescriptionKeys.all, "patient", patientId] as const,
  detail: (id: number) => [...prescriptionKeys.all, "detail", id] as const,
};

export function useVisitPrescriptions(visitId: number) {
  return useQuery({
    queryKey: prescriptionKeys.visit(visitId),
    queryFn: () => listVisitPrescriptions(visitId),
    enabled: Number.isFinite(visitId) && visitId > 0,
  });
}

export function usePatientPrescriptions(patientId: number) {
  return useQuery({
    queryKey: prescriptionKeys.patient(patientId),
    queryFn: () => listPatientPrescriptions(patientId),
    enabled: Number.isFinite(patientId) && patientId > 0,
  });
}

export function useCreatePrescription() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: createPrescription,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: prescriptionKeys.all }),
  });
}

export function useUpdatePrescription() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (args: { id: number; input: UpdatePrescriptionInput }) =>
      updatePrescription(args.id, args.input),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: prescriptionKeys.all }),
  });
}

export function useDeletePrescription() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: deletePrescription,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: prescriptionKeys.all }),
  });
}
