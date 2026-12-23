import { Plus, Users } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";
import { railTime } from "../lib/chatTime";
import type { ChatGroup } from "../schemas/chatSchema";

interface GroupRailProps {
  groups: ChatGroup[] | undefined;
  loading: boolean;
  selectedId: number | null;
  onSelect: (id: number) => void;
  onNewGroup: () => void;
}

/** Left rail: my groups, newest activity first, with unread badges. */
export function GroupRail({ groups, loading, selectedId, onSelect, onNewGroup }: GroupRailProps) {
  return (
    <aside className="flex min-h-0 flex-col md:border-r">
      <div className="flex items-center justify-between gap-2 px-4 pt-4 pb-3">
        <h2 className="text-lg font-semibold">Groups</h2>
        <Button size="sm" variant="outline" onClick={onNewGroup}>
          <Plus /> New group
        </Button>
      </div>
      <div className="min-h-0 flex-1 space-y-0.5 overflow-y-auto px-2 pb-2">
        {loading &&
          Array.from({ length: 5 }, (_, index) => (
            <div key={index} className="space-y-2 p-3">
              <Skeleton className="h-4 w-1/2" />
              <Skeleton className="h-3 w-3/4" />
            </div>
          ))}
        {groups?.map((group) => (
          <button
            key={group.id}
            type="button"
            onClick={() => onSelect(group.id)}
            className={cn(
              "flex w-full items-start gap-3 rounded-lg px-3 py-2.5 text-left transition-colors outline-none hover:bg-accent/60 focus-visible:ring-2 focus-visible:ring-ring",
              group.id === selectedId && "bg-primary/10 hover:bg-primary/10",
            )}
          >
            <span className="flex size-10 shrink-0 items-center justify-center rounded-full bg-primary/10 text-primary">
              <Users className="size-4" />
            </span>
            <span className="min-w-0 flex-1">
              <span className="flex items-baseline justify-between gap-2">
                <span className={cn("truncate text-sm", group.unreadCount > 0 ? "font-semibold" : "font-medium")}>
                  {group.name}
                </span>
                {group.lastMessageAt && (
                  <span className="shrink-0 text-xs text-muted-foreground tabular">{railTime(group.lastMessageAt)}</span>
                )}
              </span>
              <span className="flex items-center justify-between gap-2">
                <span className="truncate text-xs text-muted-foreground">
                  {group.lastMessagePreview
                    ? `${group.lastSenderName ?? ""}: ${group.lastMessagePreview}`
                    : `${group.memberCount} members · no messages yet`}
                </span>
                {group.unreadCount > 0 && (
                  <span className="min-w-5 shrink-0 rounded-full bg-primary px-1.5 text-center text-xs font-medium text-primary-foreground tabular">
                    {group.unreadCount > 99 ? "99+" : group.unreadCount}
                  </span>
                )}
              </span>
            </span>
          </button>
        ))}
      </div>
    </aside>
  );
}
