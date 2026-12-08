import { useCallback } from "react";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { labKeys } from "@/features/labs/hooks/useLabs";
import { hasTarget } from "@/features/notifications/lib/notificationTarget";
import { openNotification } from "@/features/notifications/lib/openNotification";
import { printRequestKeys } from "@/features/print-requests/hooks/usePrintRequests";
import { taskKeys } from "@/features/tasks/hooks/useTasks";
import { useNotificationStream } from "@/shared/hooks/useNotificationStream";
import { queryClient } from "@/shared/lib/queryClient";
import { router } from "./router";

/** A lab hand-off also changes the lab and print lists; refetch them at once. */
function staleKeys(kind: string): readonly (readonly string[])[] {
  if (kind.startsWith("lab_")) return [labKeys.all, printRequestKeys.all];
  if (kind.startsWith("print_request_")) return [printRequestKeys.all];
  if (kind.startsWith("task_")) return [taskKeys.all];
  return [];
}

/** One SSE connection per signed-in session (see useNotificationStream). */
export function NotificationStream() {
  const { user } = useAuth();
  const role = user?.role;
  const opener = useCallback(
    (kind: string, id: number) =>
      hasTarget(kind)
        ? () => {
            openNotification(queryClient, id, role, (path) => void router.navigate(path)).catch(
              (error: unknown) =>
                toast.error(error instanceof Error ? error.message : "Could not open the notification"),
            );
          }
        : undefined,
    [role],
  );
  useNotificationStream(user !== null, { staleKeys, opener });
  return null;
}
