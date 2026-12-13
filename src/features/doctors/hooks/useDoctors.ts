import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  createDoctor,
  deactivateDoctor,
  listAvailableDoctors,
  listDoctors,
  listOnDutyDoctors,
  setDoctorDuty,
  updateDoctor,
} from "../api/doctorApi";
import { searchKeys } from "@/features/search/hooks/useGlobalSearch";

export const doctorKeys = {
  all: ["doctors"] as const,
  list: () => [...doctorKeys.all, "list"] as const,
  onDuty: () => [...doctorKeys.all, "on-duty"] as const,
};

export function useDoctors() {
  return useQuery({ queryKey: doctorKeys.list(), queryFn: listDoctors });
}

/** Every active doctor with today's status (on duty, off duty, home visit). */
export function useAvailableDoctors() {
  return useQuery({
    queryKey: [...doctorKeys.onDuty(), "available"],
    queryFn: listAvailableDoctors,
    refetchInterval: 30_000,
  });
}

export function useOnDutyDoctors() {
  return useQuery({
    queryKey: doctorKeys.onDuty(),
    queryFn: listOnDutyDoctors,
    refetchInterval: 30_000,
  });
}

function useInvalidateDoctors() {
  const queryClient = useQueryClient();
  return () => {
    void Promise.all([
      queryClient.invalidateQueries({ queryKey: doctorKeys.all }),
      queryClient.invalidateQueries({ queryKey: searchKeys.all }),
    ]);
  };
}

export function useCreateDoctor() {
  const invalidate = useInvalidateDoctors();
  return useMutation({ mutationFn: createDoctor, onSuccess: invalidate });
}

export function useUpdateDoctor() {
  const invalidate = useInvalidateDoctors();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: Parameters<typeof updateDoctor>[1] }) =>
      updateDoctor(id, input),
    onSuccess: invalidate,
  });
}

export function useDeactivateDoctor() {
  const invalidate = useInvalidateDoctors();
  return useMutation({ mutationFn: deactivateDoctor, onSuccess: invalidate });
}

export function useSetDoctorDuty() {
  const invalidate = useInvalidateDoctors();
  return useMutation({
    mutationFn: ({ id, onDuty, reason }: { id: number; onDuty: boolean; reason?: string | null }) =>
      setDoctorDuty(id, onDuty, reason),
    onSuccess: invalidate,
  });
}
