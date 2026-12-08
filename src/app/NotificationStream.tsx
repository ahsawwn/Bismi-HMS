import { useCallback } from "react";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { chatKeys } from "@/features/chat/hooks/useChat";
import { chatEventSchema } from "@/features/chat/schemas/chatSchema";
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

/**
 * Chat pushes refetch the chat lists and, unless that thread is open, show a
 * quiet toast "Group · Sender: preview" that opens it. Never the bell.
 */
function onChat(event: string, data: unknown) {
  void queryClient.invalidateQueries({ queryKey: chatKeys.all });
  if (event !== "chat_message") return;
  const parsed = chatEventSchema.safeParse(data);
  if (!parsed.success) return;
  const { groupId, groupName, senderName, bodyPreview } = parsed.data;
  const location = router.state.location;
  const openGroup = new URLSearchParams(location.search).get("group");
  if (location.pathname === "/chat" && (openGroup === String(groupId) || openGroup === null)) return;
  toast(`${groupName} · ${senderName}`, {
    description: bodyPreview,
    action: { label: "Open", onClick: () => void router.navigate(`/chat?group=${groupId}`) },
  });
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
  useNotificationStream(user !== null, { staleKeys, opener, onChat });
  return null;
}
