import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { createLabIntake } from "../api/labIntakeApi";
import {
  createLabOrder,
  createLabProfile,
  createLabTest,
  listLabOrders,
  listLabProfiles,
  listLabTests,
  listPatientLabOrders,
  listVisitLabOrders,
  clearLabResultOverride,
  recordLabResult,
  refuseLabItem,
  setLabOrderStatus,
  setLabTestPrice,
  updateLabProfile,
  updateLabTest,
} from "../api/labApi";
import type { LabIntakeInput, LabIntakeResult } from "../schemas/labIntakeSchema";
import type {
  RecordLabResultInput,
  RefuseLabItemInput,
  SetLabOrderStatusInput,
  SetLabTestPriceInput,
  UpdateLabProfileInput,
  UpdateLabTestInput,
} from "../schemas/labSchema";
import { consultationKeys } from "@/features/consultations/hooks/useConsultations";
import { patientKeys } from "@/features/patients/hooks/usePatients";
import { printRequestKeys } from "@/features/print-requests/hooks/usePrintRequests";
import { searchKeys } from "@/features/search/hooks/useGlobalSearch";
import { invalidateFinancialViews } from "@/shared/lib/query-invalidation";

export const labKeys = {
  all: ["labs"] as const,
  tests: () => [...labKeys.all, "tests"] as const,
  profiles: () => [...labKeys.all, "profiles"] as const,
  orders: () => [...labKeys.all, "orders"] as const,
  visitOrders: (visitId: number) => [...labKeys.all, "visit", visitId] as const,
  patientOrders: (patientId: number) => [...labKeys.all, "patient", patientId] as const,
};

/** Short polls keep lab desks and doctors in sync over the LAN. */
export function useLabTests() {
  return useQuery({
    queryKey: labKeys.tests(),
    queryFn: listLabTests,
    refetchInterval: 30_000,
  });
}

export function useLabProfiles() {
  return useQuery({
    queryKey: labKeys.profiles(),
    queryFn: listLabProfiles,
    refetchInterval: 30_000,
  });
}

export function useLabOrders() {
  return useQuery({
    queryKey: labKeys.orders(),
    queryFn: listLabOrders,
    refetchInterval: 10_000,
  });
}

export function useVisitLabOrders(visitId: number) {
  return useQuery({
    queryKey: labKeys.visitOrders(visitId),
    queryFn: () => listVisitLabOrders(visitId),
    enabled: Number.isFinite(visitId) && visitId > 0,
    refetchInterval: 10_000,
  });
}

export function usePatientLabOrders(patientId: number) {
  return useQuery({
    queryKey: labKeys.patientOrders(patientId),
    queryFn: () => listPatientLabOrders(patientId),
    enabled: Number.isFinite(patientId) && patientId > 0,
    refetchInterval: 15_000,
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

export function useSetLabTestPrice() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (args: { id: number; input: SetLabTestPriceInput }) =>
      setLabTestPrice(args.id, args.input),
    onSuccess: () => {
      void Promise.all([
        queryClient.invalidateQueries({ queryKey: labKeys.tests() }),
        queryClient.invalidateQueries({ queryKey: labKeys.profiles() }),
      ]);
    },
  });
}

function useInvalidateLabCatalog() {
  const queryClient = useQueryClient();
  return () =>
    void Promise.all([
      queryClient.invalidateQueries({ queryKey: labKeys.tests() }),
      queryClient.invalidateQueries({ queryKey: labKeys.profiles() }),
      queryClient.invalidateQueries({ queryKey: searchKeys.all }),
    ]);
}

export function useCreateLabProfile() {
  const invalidate = useInvalidateLabCatalog();
  return useMutation({
    mutationFn: createLabProfile,
    onSuccess: invalidate,
  });
}

export function useUpdateLabProfile() {
  const invalidate = useInvalidateLabCatalog();
  return useMutation({
    mutationFn: (args: { id: number; input: UpdateLabProfileInput }) =>
      updateLabProfile(args.id, args.input),
    onSuccess: invalidate,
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
        invalidateFinancialViews(queryClient),
      ]);
    },
  });
}

/** Lab intake writes an unpaid charge and a reception handoff; refresh both views. */
export function useCreateLabIntake() {
  const queryClient = useQueryClient();
  return useMutation<LabIntakeResult, Error, LabIntakeInput>({
    mutationFn: createLabIntake,
    onSuccess: () => {
      void Promise.all([
        queryClient.invalidateQueries({ queryKey: labKeys.all }),
        queryClient.invalidateQueries({ queryKey: patientKeys.all }),
        queryClient.invalidateQueries({ queryKey: printRequestKeys.inbox() }),
        invalidateFinancialViews(queryClient),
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

export function useClearLabResultOverride() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (args: { id: number }) => clearLabResultOverride(args.id),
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
        invalidateFinancialViews(queryClient),
      ]);
    },
  });
}
