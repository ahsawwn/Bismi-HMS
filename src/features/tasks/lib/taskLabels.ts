import type { StatusKind } from "@/shared/components/ui/status-badge";
import type { StaffTask, TaskStatus } from "../schemas/taskSchema";

const ROLE_LABELS: Record<string, string> = {
  nurse: "All nurses",
  cleaner: "All cleaners",
  lab: "All lab techs",
  reception: "All receptionists",
};

export const roleLabel = (role: string) => ROLE_LABELS[role] ?? role;

/** "Bilal", "All cleaners", "Group: Night staff", "Everyone". */
export function targetLabel(task: StaffTask): string {
  switch (task.targetType) {
    case "user":
      return task.targetUserName ?? "One person";
    case "role":
      return roleLabel(task.targetRole ?? "");
    case "group":
      return `Group: ${task.targetGroupName ?? "?"}`;
    case "broadcast":
      return "Everyone";
  }
}

/** "Bed 12 · Ward A · Patient: Fatima" or null. */
export function contextLabel(task: StaffTask): string | null {
  const parts = [
    task.bedNumber && task.wardName ? `Bed ${task.bedNumber} · ${task.wardName}` : null,
    task.patientName ? `Patient: ${task.patientName}` : null,
  ].filter(Boolean);
  return parts.length ? parts.join(" · ") : null;
}

export const STATUS_LABELS: Record<TaskStatus, string> = {
  open: "Open",
  assigned: "Accepted",
  in_progress: "In progress",
  completed: "Completed",
  cancelled: "Cancelled",
  expired: "Expired",
};

export const STATUS_KIND: Record<TaskStatus, StatusKind> = {
  open: "pending",
  assigned: "active",
  in_progress: "active",
  completed: "finalized",
  cancelled: "voided",
  expired: "inactive",
};

/** Stored stamps are UTC "YYYY-MM-DD HH:MM:SS"; shown in local time. */
export function formatStamp(stamp: string | null): string {
  if (!stamp) return "—";
  const date = new Date(`${stamp.replace(" ", "T")}Z`);
  return Number.isNaN(date.getTime())
    ? stamp
    : date.toLocaleString(undefined, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
}

export const EXPIRY_CHOICES = [
  { minutes: 30, label: "30 minutes" },
  { minutes: 60, label: "1 hour" },
  { minutes: 120, label: "2 hours" },
  { minutes: 240, label: "4 hours" },
  { minutes: 720, label: "12 hours" },
  { minutes: 1440, label: "1 day" },
] as const;
