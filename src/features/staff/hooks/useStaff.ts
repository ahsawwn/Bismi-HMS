import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  createStaff,
  deactivateStaff,
  listStaff,
  reactivateStaff,
  updateStaff,
} from "../api/staffApi";
import type { UpdateStaffInput } from "../schemas/staffSchema";

export const staffKeys = {
  all: ["staff"] as const,
  list: () => [...staffKeys.all, "list"] as const,
};

export function useStaff() {
  return useQuery({ queryKey: staffKeys.list(), queryFn: listStaff });
}

function useStaffMutation<TArgs>(mutationFn: (args: TArgs) => Promise<unknown>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: staffKeys.all }),
  });
}

export function useCreateStaff() {
  return useStaffMutation(createStaff);
}

export function useUpdateStaff() {
  return useStaffMutation((args: { id: number; input: UpdateStaffInput }) =>
    updateStaff(args.id, args.input)
  );
}

export function useDeactivateStaff() {
  return useStaffMutation(deactivateStaff);
}

export function useReactivateStaff() {
  return useStaffMutation(reactivateStaff);
}
