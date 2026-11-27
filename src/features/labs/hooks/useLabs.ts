import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  createLabOrder,
  createLabTest,
  listLabOrders,
  listLabTests,
  listPatientLabOrders,
  listVisitLabOrders,
  recordLabResult,
  refuseLabItem,
  setLabOrderStatus,
  updateLabTest,
} from "../api/labApi";
import type {
  RecordLabResultInput,
  RefuseLabItemInput,
  SetLabOrderStatusInput,
  UpdateLabTestInput,
} from "../schemas/labSchema";
import { consultationKeys } from "@/features/consultations/hooks/useConsultations";
import { dailyRecordKeys } from "@/features/daily-records/hooks/useDailyRecords";
import { dashboardKeys } from "@/features/dashboard/hooks/useDashboard";
import { searchKeys } from "@/features/search/hooks/useGlobalSearch";
import { shiftKeys } from "@/features/shifts/hooks/useShifts";
import { visitKeys } from "@/features/visits/hooks/useVisits";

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
    onSuccess: () => {
      void Promise.all([
        queryClient.invalidateQueries({ queryKey: labKeys.tests() }),
        queryClient.invalidateQueries({ queryKey: searchKeys.all }),
      ]);
    },
  });
}

export function useUpdateLabTest() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (args: { id: number; input: UpdateLabTestInput }) =>
      updateLabTest(args.id, args.input),
    onSuccess: () => {
      void Promise.all([
        queryClient.invalidateQueries({ queryKey: labKeys.tests() }),
        queryClient.invalidateQueries({ queryKey: searchKeys.all }),
      ]);
    },
  });
}

export function useCreateLabOrder() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: createLabOrder,
    onSuccess: () => {
      void Promise.all([
        queryClient.invalidateQueries({ queryKey: labKeys.all }),
        // Ordering a test adds an unpaid charge, so billing views must refresh too.
        queryClient.invalidateQueries({ queryKey: visitKeys.all }),
        queryClient.invalidateQueries({ queryKey: dailyRecordKeys.all }),
        queryClient.invalidateQueries({ queryKey: dashboardKeys.all }),
        queryClient.invalidateQueries({ queryKey: shiftKeys.all }),
      ]);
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

export function useRefuseLabItem() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (args: { id: number; visitId: number; input: RefuseLabItemInput }) =>
      refuseLabItem(args.id, args.input),
    onSuccess: (_item, args) => {
      void Promise.all([
        queryClient.invalidateQueries({ queryKey: labKeys.all }),
        queryClient.invalidateQueries({
          queryKey: consultationKeys.readiness(args.visitId),
        }),
        queryClient.invalidateQueries({ queryKey: visitKeys.all }),
        queryClient.invalidateQueries({ queryKey: dailyRecordKeys.all }),
        queryClient.invalidateQueries({ queryKey: dashboardKeys.all }),
        queryClient.invalidateQueries({ queryKey: shiftKeys.all }),
      ]);
    },
  });
}
