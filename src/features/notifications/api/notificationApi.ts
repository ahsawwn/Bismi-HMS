import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  doctorNotificationSchema,
  type DoctorNotification,
} from "../schemas/notificationSchema";

export function listDoctorNotifications(): Promise<DoctorNotification[]> {
  return apiCall(
    "GET",
    "/list_doctor_notifications",
    undefined,
    z.array(doctorNotificationSchema),
  );
}

export function markDoctorNotificationRead(id: number): Promise<boolean> {
  return apiCall("POST", "/mark_doctor_notification_read", { id }, z.boolean());
}
