import { useEffect, useRef } from "react";
import { toast } from "sonner";

import {
  useDoctorNotifications,
  useMarkDoctorNotificationRead,
} from "./useDoctorNotifications";

/**
 * Surfaces new reception handoffs once, then acknowledges them on the server.
 * Doctors work on Chromebooks with other tabs/windows open: a handoff that
 * arrives while this tab is hidden keeps its toast on screen and puts
 * "(n) New patient" in the tab title until the doctor comes back.
 */
export function useDoctorHandoffNotifications(enabled = true) {
  const notifications = useDoctorNotifications(enabled);
  const markRead = useMarkDoctorNotificationRead();
  const seen = useRef<Set<number>>(new Set());
  const missed = useRef(0);

  useEffect(() => {
    for (const notification of notifications.data ?? []) {
      if (seen.current.has(notification.id)) continue;
      seen.current.add(notification.id);
      if (notification.readAt !== null) continue;
      const hidden = document.visibilityState === "hidden";
      toast(notification.title, {
        description: notification.body,
        duration: hidden ? Infinity : undefined,
        closeButton: hidden,
      });
      if (hidden) flagTitle(++missed.current);
      markRead.mutate(notification.id);
    }
  }, [notifications.data, markRead]);

  useEffect(() => {
    const onVisible = () => {
      if (document.visibilityState !== "visible" || missed.current === 0) return;
      missed.current = 0;
      flagTitle(0);
    };
    document.addEventListener("visibilitychange", onVisible);
    return () => {
      document.removeEventListener("visibilitychange", onVisible);
      flagTitle(0);
    };
  }, []);

  return notifications;
}

const TITLE_FLAG = /^\(\d+\) New patient · /;

function flagTitle(count: number) {
  const base = document.title.replace(TITLE_FLAG, "");
  document.title = count > 0 ? `(${count}) New patient · ${base}` : base;
}
