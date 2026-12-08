import { useEffect } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import { z } from "zod";

import { eventStreamUrl } from "@/shared/lib/http";
import { setNotificationListener } from "@/shared/lib/nativeNotification";
import { isAndroidApp } from "@/shared/lib/platform";

/** Root query key for the notification center; the stream invalidates it. */
export const NOTIFICATIONS_QUERY_KEY = ["notifications"] as const;

/** Desktop on local IPC talks to its own embedded LAN server. */
const LOCAL_SERVER = "http://127.0.0.1:3777";
/** Give up on SSE (polling continues) after this many failed first connects. */
const MAX_FAILED_CONNECTS = 3;

const notificationEventSchema = z.object({
  type: z.literal("notification"),
  userId: z.number(),
  notificationId: z.number(),
  title: z.string(),
  body: z.string(),
  kind: z.string(),
});

interface StreamHandlers {
  /** Query roots to refetch when a notification of this kind arrives. */
  staleKeys: (kind: string) => readonly (readonly string[])[];
  /** Opens the notification, or undefined when it leads nowhere. Must be stable. */
  opener: (kind: string, notificationId: number) => (() => void) | undefined;
  /**
   * Chat SSE events (`chat_message`, `chat_update`) and reconnects (`null`).
   * Chat never touches the bell: these events are not notifications. Must be stable.
   */
  onChat?: (event: string, data: unknown) => void;
}

/**
 * Opens `GET /api/events` once per signed-in session. Each push invalidates
 * the notification queries and shows a toast; the browser's native
 * EventSource reconnect handles drops. Polling in the notification hooks
 * stays on as a fallback when the stream cannot connect.
 */
export function useNotificationStream(enabled: boolean, { staleKeys, opener, onChat }: StreamHandlers) {
  const queryClient = useQueryClient();

  useEffect(() => {
    if (!enabled) return;
    setNotificationListener(true).catch((error: unknown) => {
      toast.error(error instanceof Error ? error.message : "Background notifications are off");
    });
  }, [enabled]);

  useEffect(() => {
    if (!enabled || typeof EventSource === "undefined") return;
    let source: EventSource | null = null;
    let cancelled = false;
    let opened = false;
    let failures = 0;

    const refresh = () => queryClient.invalidateQueries({ queryKey: NOTIFICATIONS_QUERY_KEY });

    void eventStreamUrl(LOCAL_SERVER).then((url) => {
      if (cancelled || !url) return;
      source = new EventSource(url);
      source.addEventListener("ready", () => {
        opened = true;
        failures = 0;
        void refresh();
        onChat?.("resync", null);
      });
      source.addEventListener("resync", () => {
        void refresh();
        onChat?.("resync", null);
      });
      for (const name of ["chat_message", "chat_update"]) {
        source.addEventListener(name, (message) => {
          let data: unknown = null;
          try {
            data = JSON.parse(String(message.data));
          } catch {
            // malformed push: the handler still refetches
          }
          onChat?.(name, data);
        });
      }
      // A station code was spent: that station shows a fresh one now, and
      // attendance views refetch. Not a notification (no bell, no toast).
      source.addEventListener("attendance_qr_used", (message) => {
        let deviceId: unknown = null;
        try {
          deviceId = (JSON.parse(String(message.data)) as { deviceId?: unknown }).deviceId;
        } catch {
          // malformed push: refresh every station below
        }
        void queryClient.invalidateQueries({
          queryKey: typeof deviceId === "string" ? ["attendance-qr", deviceId] : ["attendance-qr"],
        });
        void queryClient.invalidateQueries({ queryKey: ["attendance"] });
      });
      source.addEventListener("notification", (message) => {
        void refresh();
        let data: unknown = null;
        try {
          data = JSON.parse(String(message.data));
        } catch {
          return; // malformed push: the refetch above still updates the bell
        }
        const parsed = notificationEventSchema.safeParse(data);
        if (!parsed.success) return;
        const { kind, notificationId, title, body } = parsed.data;
        for (const queryKey of staleKeys(kind)) void queryClient.invalidateQueries({ queryKey });
        const onClick = opener(kind, notificationId);
        toast(title, { description: body, action: onClick && { label: "Open", onClick } });
        // Android's own listener rings and vibrates (StaffCallRingService).
        if (kind === "staff_call" && !isAndroidApp()) navigator.vibrate?.(200);
      });
      source.onerror = () => {
        if (opened) return; // native EventSource retries on its own
        failures += 1;
        if (failures >= MAX_FAILED_CONNECTS) source?.close();
      };
    });

    return () => {
      cancelled = true;
      source?.close();
    };
  }, [enabled, queryClient, staleKeys, opener, onChat]);
}
