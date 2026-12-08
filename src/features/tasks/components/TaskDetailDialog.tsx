import { Dialog, DialogBody, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { useTaskDetail } from "../hooks/useTasks";
import { STATUS_KIND, STATUS_LABELS, contextLabel, formatStamp, targetLabel } from "../lib/taskLabels";
import { PriorityBadge } from "./taskColumns";

const EVENT_LABELS: Record<string, string> = {
  created: "Created",
  broadcast: "Sent",
  accepted: "Accepted",
  started: "Started",
  completed: "Completed",
  cancelled: "Cancelled",
  expired: "Expired",
  reassigned: "Reassigned",
};

/** Read-only: the task, where it happens, and its history. */
export function TaskDetailDialog({ taskId, onClose }: { taskId: number; onClose: () => void }) {
  const detail = useTaskDetail(taskId);
  const task = detail.data?.task;
  return (
    <Dialog open onOpenChange={(next) => !next && onClose()}>
      <DialogContent size="sm">
        <DialogHeader>
          <DialogTitle>{task?.title ?? "Task"}</DialogTitle>
          <DialogDescription>{task ? `To ${targetLabel(task)} · by ${task.createdByName}` : "Loading…"}</DialogDescription>
        </DialogHeader>
        <DialogBody>
          {detail.isError && <p className="text-sm text-destructive">{detail.error.message}</p>}
          {!task && !detail.isError && <Skeleton className="h-32 w-full" />}
          {task && (
            <div className="space-y-4">
              <div className="flex flex-wrap items-center gap-2">
                <PriorityBadge priority={task.priority} />
                <StatusBadge status={STATUS_KIND[task.status]} label={STATUS_LABELS[task.status]} />
                {task.expiresAt && task.status === "open" && (
                  <span className="text-xs text-muted-foreground">Expires {formatStamp(task.expiresAt)}</span>
                )}
              </div>
              {task.description && <p className="text-sm whitespace-pre-wrap">{task.description}</p>}
              {contextLabel(task) && <p className="text-sm text-muted-foreground">{contextLabel(task)}</p>}
              {task.completedNotes && (
                <div className="rounded-md border bg-muted/40 p-3 text-sm">
                  <span className="font-medium">Completion notes: </span>{task.completedNotes}
                </div>
              )}
              <ol className="space-y-2 border-l pl-4">
                {(detail.data?.events ?? []).map((event) => (
                  <li key={event.id} className="text-sm">
                    <span className="font-medium">{EVENT_LABELS[event.eventType] ?? event.eventType}</span>
                    {" · "}{event.actorName}
                    <span className="tabular text-muted-foreground"> · {formatStamp(event.createdAt)}</span>
                    {event.notes && <div className="text-muted-foreground">{event.notes}</div>}
                  </li>
                ))}
              </ol>
            </div>
          )}
        </DialogBody>
      </DialogContent>
    </Dialog>
  );
}
