import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  createDoctor,
  deactivateDoctor,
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
    mutationFn: ({ id, onDuty }: { id: number; onDuty: boolean }) => setDoctorDuty(id, onDuty),
    onSuccess: invalidate,
  });
}
