import { useMemo, useState } from "react";
import { Bell, BellOff, CheckCheck } from "lucide-react";
import { useNavigate } from "react-router-dom";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Button } from "@/shared/components/ui/button";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@/shared/components/ui/sheet";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";
import {
  useMarkAllNotificationsRead,
  useMarkNotificationRead,
  useNotifications,
  useUnreadCount,
} from "../hooks/useNotificationCenter";
import { notificationTarget } from "../lib/notificationTarget";
import type { AppNotification } from "../schemas/notificationCenterSchema";
import { NotificationRow } from "./NotificationRow";

const READ_HISTORY = 20;

/** Top-bar bell with unread badge; opens the notification center drawer. */
export function NotificationBell({ className }: { className?: string }) {
  const [open, setOpen] = useState(false);
  const { user } = useAuth();
  const navigate = useNavigate();
  const unread = useUnreadCount();
  const list = useNotifications(open);
  const markRead = useMarkNotificationRead();
  const markAll = useMarkAllNotificationsRead();
  const count = unread.data ?? 0;
  const unreadIds = (list.data ?? []).filter((row) => row.readAt === null).map((row) => row.id);

  const rows = useMemo(() => {
    const all = list.data ?? [];
    const unreadRows = all.filter((row) => row.readAt === null);
    const readRows = all.filter((row) => row.readAt !== null).slice(0, READ_HISTORY);
    return [...unreadRows, ...readRows];
  }, [list.data]);

  function handleSelect(notification: AppNotification) {
    const path = notificationTarget(notification, user?.role);
    if (path) {
      setOpen(false);
      navigate(path);
    }
    if (notification.readAt !== null) return;
    markRead.mutate(notification.id, { onError: (error) => toast.error(error.message) });
  }

  return (
    <>
      <Button
        variant="ghost"
        size="icon-sm"
        className={cn("relative", className)}
        aria-label={count > 0 ? `Notifications, ${count} unread` : "Notifications"}
        title="Notifications"
        onClick={() => setOpen(true)}
      >
        <Bell />
        {count > 0 && (
          <span className="tabular absolute -top-1 -right-1 flex h-4 min-w-4 items-center justify-center rounded-full bg-destructive px-1 text-[10px] font-semibold text-white">
            {count > 99 ? "99+" : count}
          </span>
        )}
      </Button>
      <Sheet open={open} onOpenChange={setOpen}>
        <SheetContent side="right" className="w-96 gap-0 p-0">
          <SheetHeader className="border-b">
            <SheetTitle>Notifications</SheetTitle>
            <SheetDescription>
              {count > 0 ? `${count} unread` : "You're all caught up"}
            </SheetDescription>
            {unreadIds.length > 0 && (
              <Button
                variant="ghost"
                size="sm"
                className="-ml-3 w-fit text-primary"
                loading={markAll.isPending}
                onClick={() => markAll.mutate(unreadIds, { onError: (error) => toast.error(error.message) })}
              >
                <CheckCheck /> Mark all as read
              </Button>
            )}
          </SheetHeader>
          <div className="sidebar-scroll flex-1 space-y-1 overflow-y-auto p-2">
            {list.isPending ? (
              Array.from({ length: 4 }, (_, index) => (
                <Skeleton key={index} className="h-16 w-full" />
              ))
            ) : list.isError ? (
              <EmptyState icon={BellOff} title="Could not load notifications" description={list.error.message} />
            ) : rows.length === 0 ? (
              <EmptyState icon={BellOff} title="No notifications" description="Calls and reminders show up here." />
            ) : (
              rows.map((row) => (
                <NotificationRow key={row.id} notification={row} onSelect={handleSelect} />
              ))
            )}
          </div>
        </SheetContent>
      </Sheet>
    </>
  );
}
