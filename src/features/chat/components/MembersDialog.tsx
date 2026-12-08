import { UserMinus } from "lucide-react";
import { useState } from "react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { IdSelect } from "@/features/ot/components/schedule/IdSelect";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormLabel } from "@/shared/components/ui/form";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useAddMember, useChatMembers, useChatUsers, useRemoveMember } from "../hooks/useChat";
import type { ChatGroup } from "../schemas/chatSchema";

/** Who is in the group; its creator or an admin adds and removes people. */
export function MembersDialog({ group, onClose }: { group: ChatGroup; onClose: () => void }) {
  const { user } = useAuth();
  const members = useChatMembers(group.id);
  const users = useChatUsers(group.canManage);
  const add = useAddMember();
  const remove = useRemoveMember();
  const [picked, setPicked] = useState<number | null>(null);
  const inGroup = new Set((members.data ?? []).map((member) => member.userId));
  const options = (users.data ?? [])
    .filter((candidate) => !inGroup.has(candidate.id))
    .map((candidate) => ({ id: candidate.id, label: `${candidate.fullName} · ${candidate.roleLabel}` }));
  const description =
    group.groupType === "role"
      ? "Everyone with this role is a member automatically."
      : group.canManage
        ? "You can add and remove members."
        : "Only the group's creator or an admin changes members.";

  return (
    <Dialog open onOpenChange={(next) => !next && onClose()}>
      <DialogContent size="sm">
        <DialogHeader>
          <DialogTitle>{group.name} · {members.data?.length ?? group.memberCount} members</DialogTitle>
          <DialogDescription>{description}</DialogDescription>
        </DialogHeader>
        <DialogBody>
          {group.canManage && (
            <div className="grid gap-1.5">
              <FormLabel htmlFor="add-member">Add member</FormLabel>
              <div className="flex gap-2">
                <IdSelect id="add-member" value={picked} onChange={setPicked} options={options} />
                <Button
                  disabled={picked === null}
                  loading={add.isPending}
                  onClick={() => picked !== null && add.mutate({ groupId: group.id, userId: picked }, { onSuccess: () => setPicked(null) })}
                >
                  Add
                </Button>
              </div>
            </div>
          )}
          <ul className="divide-y rounded-md border">
            {members.isPending && <li className="p-3"><Skeleton className="h-4 w-1/2" /></li>}
            {members.data?.map((member) => (
              <li key={member.userId} className="flex items-center gap-3 px-3 py-2 text-sm">
                <span className="flex-1">{member.fullName}{member.userId === user?.id && " (you)"}</span>
                <span className="text-xs text-muted-foreground">{member.roleLabel}</span>
                {group.canManage && member.userId !== user?.id && (
                  <Button
                    size="icon"
                    variant="ghost"
                    className="size-7"
                    aria-label={`Remove ${member.fullName}`}
                    disabled={remove.isPending}
                    onClick={() => remove.mutate({ groupId: group.id, userId: member.userId })}
                  >
                    <UserMinus />
                  </Button>
                )}
              </li>
            ))}
          </ul>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>Close</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
