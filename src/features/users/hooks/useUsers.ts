import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { createUser, deactivateUser, listUsers, resetUserPassword, updateUser } from "../api/userApi";

export const userKeys = {
  all: ["users"] as const,
  list: () => [...userKeys.all, "list"] as const,
};

export function useUsers() {
  return useQuery({ queryKey: userKeys.list(), queryFn: listUsers });
}

function useInvalidateUsers() {
  const queryClient = useQueryClient();
  return () => queryClient.invalidateQueries({ queryKey: userKeys.all });
}

export function useCreateUser() {
  const invalidate = useInvalidateUsers();
  return useMutation({ mutationFn: createUser, onSuccess: invalidate });
}

export function useUpdateUser() {
  const invalidate = useInvalidateUsers();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: Parameters<typeof updateUser>[1] }) =>
      updateUser(id, input),
    onSuccess: invalidate,
  });
}

export function useDeactivateUser() {
  const invalidate = useInvalidateUsers();
  return useMutation({ mutationFn: deactivateUser, onSuccess: invalidate });
}

export function useResetUserPassword() {
  const invalidate = useInvalidateUsers();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: Parameters<typeof resetUserPassword>[1] }) =>
      resetUserPassword(id, input),
    onSuccess: invalidate,
  });
}
