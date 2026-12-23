import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { NOTIFICATIONS_QUERY_KEY } from "@/shared/hooks/useNotificationStream";
import {
  callStaff,
  listCallTargets,
  listNotifications,
  markRead,
  unreadCount,
} from "../api/notificationCenterApi";

/** SSE (`useNotificationStream`) is primary; this polling is the safety net. */
const FALLBACK_POLL_MS = 30_000;

export const notificationKeys = {
  all: NOTIFICATIONS_QUERY_KEY,
  list: () => [...NOTIFICATIONS_QUERY_KEY, "list"] as const,
  unread: () => [...NOTIFICATIONS_QUERY_KEY, "unread"] as const,
  callTargets: () => [...NOTIFICATIONS_QUERY_KEY, "call-targets"] as const,
};

export function useNotifications(enabled = true) {
  return useQuery({
    queryKey: notificationKeys.list(),
    queryFn: () => listNotifications(),
    enabled,
    refetchInterval: FALLBACK_POLL_MS,
  });
}

export function useUnreadCount(enabled = true) {
  return useQuery({
    queryKey: notificationKeys.unread(),
    queryFn: unreadCount,
    enabled,
    refetchInterval: FALLBACK_POLL_MS,
  });
}

/** Unread rows of one kind, for a badge. The server lists unread rows first. */
export function useUnreadOfKind(kind: string, enabled: boolean) {
  const list = useNotifications(enabled);
  return (list.data ?? []).filter((row) => row.kind === kind && row.readAt === null).length;
}

export function useMarkNotificationRead() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: markRead,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: notificationKeys.all }),
  });
}

/** There is no bulk endpoint: each unread row is marked through the same call as a tap. */
export function useMarkAllNotificationsRead() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (ids: number[]) => {
      for (const id of ids) await markRead(id);
    },
    onSettled: () => queryClient.invalidateQueries({ queryKey: notificationKeys.all }),
  });
}

export function useCallTargets(enabled = true) {
  return useQuery({
    queryKey: notificationKeys.callTargets(),
    queryFn: listCallTargets,
    enabled,
    staleTime: 60_000,
  });
}

export function useCallStaff() {
  return useMutation({ mutationFn: callStaff });
}
