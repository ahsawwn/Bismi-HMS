import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  appNotificationSchema,
  callTargetSchema,
  type AppNotification,
  type CallStaffInput,
  type CallTarget,
} from "../schemas/notificationCenterSchema";

export function listNotifications(limit = 100): Promise<AppNotification[]> {
  return apiCall("GET", "/list_notifications", { limit }, z.array(appNotificationSchema));
}

export function unreadCount(): Promise<number> {
  return apiCall("GET", "/notification_unread_count", undefined, z.number().int().nonnegative());
}

export function markRead(id: number): Promise<boolean> {
  return apiCall("POST", "/mark_notification_read", { id }, z.boolean());
}

export function listCallTargets(): Promise<CallTarget[]> {
  return apiCall("GET", "/list_call_targets", undefined, z.array(callTargetSchema));
}

export function callStaff(input: CallStaffInput): Promise<AppNotification> {
  return apiCall("POST", "/call_staff", { input }, appNotificationSchema);
}
