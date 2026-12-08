import { useState } from "react";

import { IdSelect } from "@/features/ot/components/schedule/IdSelect";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner, FormLabel } from "@/shared/components/ui/form";
import { useReassignTask, useTaskTargets } from "../hooks/useTasks";
import type { StaffTask } from "../schemas/taskSchema";

/** Admin hands the task to one person; the old assignee is told. */
export function ReassignTaskDialog({ task, onClose }: { task: StaffTask; onClose: () => void }) {
  const [userId, setUserId] = useState<number | null>(null);
  const targets = useTaskTargets(true);
  const mutation = useReassignTask();
  const options = (targets.data?.users ?? [])
    .filter((user) => user.id !== task.assignedToUserId)
    .map((user) => ({ id: user.id, label: `${user.fullName} · ${user.roleLabel}` }));

  return (
    <Dialog open onOpenChange={(next) => !next && !mutation.isPending && onClose()}>
      <DialogContent size="sm" preventClose={mutation.isPending}>
        <DialogHeader>
          <DialogTitle>Reassign “{task.title}”</DialogTitle>
          <DialogDescription>
            {task.assignedToName ? `${task.assignedToName} is told it was taken off them. ` : ""}
            The new person gets it as accepted.
          </DialogDescription>
        </DialogHeader>
        <DialogBody>
          <FormErrorBanner mutation={mutation} />
          <div className="grid gap-1.5">
            <FormLabel htmlFor="reassign-user" required>New assignee</FormLabel>
            <IdSelect id="reassign-user" value={userId} onChange={setUserId} options={options} />
          </div>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>Cancel</Button>
          <Button
            disabled={userId === null}
            loading={mutation.isPending}
            onClick={() => userId !== null && mutation.mutate({ id: task.id, userId }, { onSuccess: onClose })}
          >
            Reassign
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
