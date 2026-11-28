import { useEffect, useRef } from "react";
import { toast } from "sonner";

import {
  useDoctorNotifications,
  useMarkDoctorNotificationRead,
} from "./useDoctorNotifications";

/** Surfaces new reception handoffs once, then acknowledges them on the server. */
export function useDoctorHandoffNotifications(enabled = true) {
  const notifications = useDoctorNotifications(enabled);
  const markRead = useMarkDoctorNotificationRead();
  const seen = useRef<Set<number>>(new Set());

  useEffect(() => {
    for (const notification of notifications.data ?? []) {
      if (seen.current.has(notification.id)) continue;
      seen.current.add(notification.id);
      if (notification.readAt !== null) continue;
      toast(notification.title, { description: notification.body });
      markRead.mutate(notification.id);
    }
  }, [notifications.data, markRead]);

  return notifications;
}
