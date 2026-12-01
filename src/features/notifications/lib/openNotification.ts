import type { QueryClient } from "@tanstack/react-query";

import type { Role } from "@/features/auth/schemas/authSchema";
import { listNotifications, markRead } from "../api/notificationCenterApi";
import { notificationKeys } from "../hooks/useNotificationCenter";
import { notificationTarget } from "./notificationTarget";

/**
 * Opens a pushed notification from its toast. The push carries no payload, so
 * the row is read first; it is marked read once its page is known.
 */
export async function openNotification(
  queryClient: QueryClient,
  id: number,
  role: Role | undefined,
  navigate: (path: string) => void,
): Promise<void> {
  const rows = await queryClient.fetchQuery({
    queryKey: notificationKeys.list(),
    queryFn: () => listNotifications(),
    staleTime: 0,
  });
  const row = rows.find((candidate) => candidate.id === id);
  const path = row ? notificationTarget(row, role) : null;
  if (!row || !path) throw new Error("This notification can no longer be opened");
  navigate(path);
  if (row.readAt === null) {
    await markRead(row.id);
    await queryClient.invalidateQueries({ queryKey: notificationKeys.all });
  }
}
