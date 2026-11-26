import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  createPatient,
  getPatient,
  listPatients,
  searchPatients,
  updatePatient,
} from "../api/patientApi";
import type { UpdatePatientInput } from "../schemas/patientSchema";
import { searchKeys } from "@/features/search/hooks/useGlobalSearch";

export const patientKeys = {
  all: ["patients"] as const,
  list: () => [...patientKeys.all, "list"] as const,
  search: (query: string) => [...patientKeys.all, "search", query] as const,
  detail: (id: number) => [...patientKeys.all, "detail", id] as const,
};

export function usePatients() {
  return useQuery({ queryKey: patientKeys.list(), queryFn: listPatients });
}

export function useSearchPatients(query: string) {
  return useQuery({
    queryKey: patientKeys.search(query),
    queryFn: () => searchPatients(query),
    enabled: query.trim().length >= 2,
  });
}

export function usePatient(id: number) {
  return useQuery({
    queryKey: patientKeys.detail(id),
    queryFn: () => getPatient(id),
    enabled: Number.isFinite(id) && id > 0,
  });
}

function useInvalidatePatients() {
  const queryClient = useQueryClient();
  return () => {
    void Promise.all([
      queryClient.invalidateQueries({ queryKey: patientKeys.all }),
      queryClient.invalidateQueries({ queryKey: searchKeys.all }),
    ]);
  };
}

export function useCreatePatient() {
  const invalidate = useInvalidatePatients();
  return useMutation({ mutationFn: createPatient, onSuccess: invalidate });
}

export function useUpdatePatient() {
  const invalidate = useInvalidatePatients();
  return useMutation({
    mutationFn: (args: { id: number; input: UpdatePatientInput }) =>
      updatePatient(args.id, args.input),
    onSuccess: invalidate,
  });
}
