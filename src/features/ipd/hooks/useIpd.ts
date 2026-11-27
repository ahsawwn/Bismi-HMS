import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  admitPatient,
  createBed,
  createWard,
  dischargePatient,
  getIpdSummary,
  listAdmissions,
  listBedTransfers,
  listBeds,
  listWards,
  transferPatient,
  updateBed,
  updateWard,
} from "../api/ipdApi";
import { dashboardKeys } from "@/features/dashboard/hooks/useDashboard";
import { searchKeys } from "@/features/search/hooks/useGlobalSearch";
import { visitKeys } from "@/features/visits/hooks/useVisits";

export const ipdKeys = {
  all: ["ipd"] as const,
  wards: () => [...ipdKeys.all, "wards"] as const,
  beds: () => [...ipdKeys.all, "beds"] as const,
  admissions: () => [...ipdKeys.all, "admissions"] as const,
  transfers: () => [...ipdKeys.all, "transfers"] as const,
  summary: () => [...ipdKeys.all, "summary"] as const,
};

export function useWards() {
  return useQuery({ queryKey: ipdKeys.wards(), queryFn: listWards });
}

export function useBeds() {
  return useQuery({ queryKey: ipdKeys.beds(), queryFn: listBeds });
}

export function useAdmissions() {
  return useQuery({ queryKey: ipdKeys.admissions(), queryFn: listAdmissions });
}

export function useBedTransfers() {
  return useQuery({ queryKey: ipdKeys.transfers(), queryFn: listBedTransfers });
}

export function useIpdSummary() {
  return useQuery({ queryKey: ipdKeys.summary(), queryFn: getIpdSummary });
}

function useInvalidateIpd() {
  const queryClient = useQueryClient();
  return () => {
    void Promise.all([
      queryClient.invalidateQueries({ queryKey: ipdKeys.all }),
      queryClient.invalidateQueries({ queryKey: visitKeys.all }),
      queryClient.invalidateQueries({ queryKey: dashboardKeys.all }),
      queryClient.invalidateQueries({ queryKey: searchKeys.all }),
    ]);
  };
}

export function useCreateWard() {
  return useMutation({ mutationFn: createWard, onSuccess: useInvalidateIpd() });
}

export function useUpdateWard() {
  const invalidate = useInvalidateIpd();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: Parameters<typeof updateWard>[1] }) =>
      updateWard(id, input),
    onSuccess: invalidate,
  });
}

export function useCreateBed() {
  return useMutation({ mutationFn: createBed, onSuccess: useInvalidateIpd() });
}

export function useUpdateBed() {
  const invalidate = useInvalidateIpd();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: Parameters<typeof updateBed>[1] }) =>
      updateBed(id, input),
    onSuccess: invalidate,
  });
}

export function useAdmitPatient() {
  return useMutation({ mutationFn: admitPatient, onSuccess: useInvalidateIpd() });
}

export function useDischargePatient() {
  const invalidate = useInvalidateIpd();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: Parameters<typeof dischargePatient>[1] }) =>
      dischargePatient(id, input),
    onSuccess: invalidate,
  });
}

export function useTransferPatient() {
  const invalidate = useInvalidateIpd();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: Parameters<typeof transferPatient>[1] }) =>
      transferPatient(id, input),
    onSuccess: invalidate,
  });
}
