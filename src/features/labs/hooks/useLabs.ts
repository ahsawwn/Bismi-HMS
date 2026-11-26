import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  createLabOrder,
  createLabTest,
  listLabOrders,
  listLabTests,
  listPatientLabOrders,
  listVisitLabOrders,
  recordLabResult,
  setLabOrderStatus,
  updateLabTest,
} from "../api/labApi";
import type {
  RecordLabResultInput,
  SetLabOrderStatusInput,
  UpdateLabTestInput,
} from "../schemas/labSchema";

export const labKeys = {
  all: ["labs"] as const,
  tests: () => [...labKeys.all, "tests"] as const,
  orders: () => [...labKeys.all, "orders"] as const,
  visitOrders: (visitId: number) => [...labKeys.all, "visit", visitId] as const,
  patientOrders: (patientId: number) => [...labKeys.all, "patient", patientId] as const,
};

export function useLabTests() {
  return useQuery({ queryKey: labKeys.tests(), queryFn: listLabTests });
}

export function useLabOrders() {
  return useQuery({ queryKey: labKeys.orders(), queryFn: listLabOrders });
}

export function useVisitLabOrders(visitId: number) {
  return useQuery({
    queryKey: labKeys.visitOrders(visitId),
    queryFn: () => listVisitLabOrders(visitId),
    enabled: Number.isFinite(visitId) && visitId > 0,
  });
}

export function usePatientLabOrders(patientId: number) {
  return useQuery({
    queryKey: labKeys.patientOrders(patientId),
    queryFn: () => listPatientLabOrders(patientId),
    enabled: Number.isFinite(patientId) && patientId > 0,
  });
}

export function useCreateLabTest() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: createLabTest,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: labKeys.tests() }),
  });
}

export function useUpdateLabTest() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (args: { id: number; input: UpdateLabTestInput }) =>
      updateLabTest(args.id, args.input),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: labKeys.tests() }),
  });
}

export function useCreateLabOrder() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: createLabOrder,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: labKeys.all });
      // Ordering a test adds an unpaid charge, so billing views must refresh too.
      queryClient.invalidateQueries({ queryKey: ["visits"] });
      queryClient.invalidateQueries({ queryKey: ["daily-records"] });
      queryClient.invalidateQueries({ queryKey: ["dashboard"] });
      queryClient.invalidateQueries({ queryKey: ["shifts"] });
    },
  });
}

export function useSetLabOrderStatus() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (args: { id: number; input: SetLabOrderStatusInput }) =>
      setLabOrderStatus(args.id, args.input),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: labKeys.all }),
  });
}

export function useRecordLabResult() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (args: { id: number; input: RecordLabResultInput }) =>
      recordLabResult(args.id, args.input),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: labKeys.all }),
  });
}
