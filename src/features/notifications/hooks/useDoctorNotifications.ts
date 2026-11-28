import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  listDoctorNotifications,
  markDoctorNotificationRead,
} from "../api/notificationApi";

export const doctorNotificationKeys = {
  all: ["doctor-notifications"] as const,
  list: () => [...doctorNotificationKeys.all, "list"] as const,
};

export function useDoctorNotifications(enabled = true) {
  return useQuery({
    queryKey: doctorNotificationKeys.list(),
    queryFn: listDoctorNotifications,
    enabled,
    refetchInterval: 15_000,
  });
}

export function useMarkDoctorNotificationRead() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: markDoctorNotificationRead,
    onSuccess: () =>
      queryClient.invalidateQueries({ queryKey: doctorNotificationKeys.all }),
  });
}
