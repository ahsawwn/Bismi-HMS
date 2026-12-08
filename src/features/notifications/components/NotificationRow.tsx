import { formatDistanceToNow } from "date-fns";
import { Bell, CalendarClock, FlaskConical, ListChecks, Megaphone, Printer, Siren, type LucideIcon } from "lucide-react";

import { parseUtcStamp } from "@/features/attendance/lib/time";
import { cn } from "@/shared/lib/utils";
import type { AppNotification } from "../schemas/notificationCenterSchema";

const KIND_ICONS: Record<string, LucideIcon> = {
  staff_call: Megaphone,
  staff_call_urgent: Siren,
  roster: CalendarClock,
  lab_order_new: FlaskConical,
  lab_report_ready: FlaskConical,
  print_request_pending: Printer,
  print_request_approved: Printer,
  print_request_rejected: Printer,
  task_broadcast: ListChecks,
  task_urgent: Siren,
  task_taken: ListChecks,
  task_update: ListChecks,
};

interface NotificationRowProps {
  notification: AppNotification;
  onSelect: (notification: AppNotification) => void;
}

export function NotificationRow({ notification, onSelect }: NotificationRowProps) {
  const Icon = KIND_ICONS[notification.kind] ?? Bell;
  const unread = notification.readAt === null;
  return (
    <button
      type="button"
      onClick={() => onSelect(notification)}
      className={cn(
        "flex w-full items-start gap-3 rounded-md px-3 py-2.5 text-left transition-colors duration-150 hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none",
        unread && "bg-primary/5",
      )}
    >
      <span
        className={cn(
          "mt-0.5 flex size-8 shrink-0 items-center justify-center rounded-full",
          unread ? "bg-primary/10 text-primary" : "bg-muted text-muted-foreground",
        )}
      >
        <Icon className="size-4" aria-hidden="true" />
      </span>
      <span className="min-w-0 flex-1">
        <span className="flex items-center gap-2">
          <span className={cn("truncate text-sm", unread ? "font-semibold" : "font-medium")}>
            {notification.title}
          </span>
          {unread && <span className="size-2 shrink-0 rounded-full bg-primary" aria-label="Unread" />}
        </span>
        <span className="mt-0.5 block text-sm text-muted-foreground">{notification.body}</span>
        <span className="mt-1 block text-xs text-muted-foreground">
          {formatDistanceToNow(parseUtcStamp(notification.scheduledFor), { addSuffix: true })}
        </span>
      </span>
    </button>
  );
}
