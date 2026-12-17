import { z } from "zod";

import { canAccess, rolesForPath } from "@/features/auth/lib/roles";
import type { Role } from "@/features/auth/schemas/authSchema";
import type { AppNotification } from "../schemas/notificationCenterSchema";

export const LAB_REPORT_READY = "lab_report_ready";
export const LAB_RESULTS_FOR_DOCTOR = "lab_result_ready_for_doctor";
export const LAB_CRITICAL_VALUE = "lab_critical_value";

const PAGES: Record<string, string> = {
  [LAB_REPORT_READY]: "/print-inbox",
  print_request_approved: "/print-inbox",
  print_request_rejected: "/print-inbox",
  print_request_pending: "/lab/print-approvals",
  lab_order_new: "/labs",
  night_pharmacy: "/pharmacy/night",
  shift_recovered: "/shifts",
  attendance_override_request: "/attendance",
  blood_request: "/blood-bank/requests",
  transfusion_reaction: "/blood-bank/reactions",
  surgery_completed: "/ot",
  task_broadcast: "/tasks",
  task_urgent: "/tasks",
  task_taken: "/tasks",
  task_update: "/tasks",
};

/** Kinds that open the visit itself, where the Labs card shows the results. */
const VISIT_KINDS = new Set([LAB_RESULTS_FOR_DOCTOR, LAB_CRITICAL_VALUE]);

const visitPayloadSchema = z.object({ visit_id: z.number().int().positive() });

/** Whether clicking this kind of notification leads somewhere. */
export function hasTarget(kind: string): boolean {
  return kind in PAGES || VISIT_KINDS.has(kind);
}

/** Where a notification leads, or null when this role cannot open it. */
export function notificationTarget(notification: AppNotification, role: Role | undefined): string | null {
  const payload = visitPayloadSchema.safeParse(notification.payload);
  if (VISIT_KINDS.has(notification.kind)) {
    if (!payload.success) return null;
    const visit = `/visits/${payload.data.visit_id}`;
    return canAccess(role, rolesForPath(visit)) ? visit : null;
  }
  const page = PAGES[notification.kind];
  if (!page || !canAccess(role, rolesForPath(page))) return null;
  return payload.success ? `${page}?visit=${payload.data.visit_id}` : page;
}
