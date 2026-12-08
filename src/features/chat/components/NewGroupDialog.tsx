import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FieldError, FormErrorBanner, FormLabel } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useChatUsers, useCreateGroup } from "../hooks/useChat";
import { createGroupFormSchema, type ChatGroup, type CreateGroupForm } from "../schemas/chatSchema";
import { MemberPicker } from "./MemberPicker";
import { WardSelect } from "./WardSelect";

const ROLE_CHOICES = ["admin", "reception", "doctor", "lab", "pharmacy", "accountant", "nurse", "cleaner"];
const EMPTY: CreateGroupForm = { name: "", groupType: "custom", role: null, wardId: null, memberIds: [] };

/** Anyone creates a custom group (and manages it); admins may also make role or ward groups. */
export function NewGroupDialog({ onClose, onCreated }: { onClose: () => void; onCreated: (group: ChatGroup) => void }) {
  const { user } = useAuth();
  const isAdmin = user?.role === "admin";
  const form = useForm<CreateGroupForm>({ resolver: zodResolver(createGroupFormSchema), defaultValues: EMPTY });
  const users = useChatUsers(true);
  const mutation = useCreateGroup();
  const guard = useGuardedClose(form.formState.isDirty, onClose);
  const groupType = form.watch("groupType");
  const errors = form.formState.errors;
  const submit = form.handleSubmit((input) => {
    if (input.groupType === "role" && !input.role) return form.setError("role", { message: "Pick a role" });
    if (input.groupType === "ward" && input.wardId === null) return form.setError("wardId", { message: "Pick a ward" });
    mutation.mutate(input, { onSuccess: (group) => { onCreated(group); onClose(); } });
  });

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent preventClose={mutation.isPending} {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>New group</DialogTitle>
            <DialogDescription>Members see the group in Chat at once. You can add or remove people later.</DialogDescription>
          </DialogHeader>
          <form onSubmit={submit}>
            <DialogBody>
              <FormErrorBanner mutation={mutation} />
              <div className="grid gap-1.5">
                <FormLabel htmlFor="group-name" required>Name</FormLabel>
                <Input id="group-name" placeholder="e.g. Night Shift" {...form.register("name")} />
                <FieldError message={errors.name?.message} />
              </div>
              {isAdmin && (
                <div className="grid gap-1.5">
                  <FormLabel htmlFor="group-type">Type</FormLabel>
                  <Controller control={form.control} name="groupType" render={({ field }) => (
                    <Select value={field.value} onValueChange={field.onChange}>
                      <SelectTrigger id="group-type" className="w-full"><SelectValue /></SelectTrigger>
                      <SelectContent>
                        <SelectItem value="custom">Custom — the people you pick</SelectItem>
                        <SelectItem value="role">Role — everyone with a role, kept up to date</SelectItem>
                        <SelectItem value="ward">Ward — the people you pick, for one ward</SelectItem>
                      </SelectContent>
                    </Select>
                  )} />
                </div>
              )}
              {groupType === "role" && (
                <div className="grid gap-1.5">
                  <FormLabel htmlFor="group-role" required>Role</FormLabel>
                  <Controller control={form.control} name="role" render={({ field }) => (
                    <Select value={field.value ?? ""} onValueChange={field.onChange}>
                      <SelectTrigger id="group-role" className="w-full"><SelectValue placeholder="Choose…" /></SelectTrigger>
                      <SelectContent>
                        {ROLE_CHOICES.map((role) => <SelectItem key={role} value={role} className="capitalize">{role}</SelectItem>)}
                      </SelectContent>
                    </Select>
                  )} />
                  <FieldError message={errors.role?.message} />
                </div>
              )}
              {groupType === "ward" && (
                <div className="grid gap-1.5">
                  <FormLabel htmlFor="group-ward" required>Ward</FormLabel>
                  <Controller control={form.control} name="wardId" render={({ field }) => (
                    <WardSelect id="group-ward" value={field.value} onChange={field.onChange} />
                  )} />
                  <FieldError message={errors.wardId?.message} />
                </div>
              )}
              {groupType !== "role" && (
                <div className="grid gap-1.5">
                  <FormLabel>Members</FormLabel>
                  <Controller control={form.control} name="memberIds" render={({ field }) => (
                    <MemberPicker users={users.data ?? []} value={field.value} onChange={field.onChange} lockedId={user?.id} />
                  )} />
                </div>
              )}
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={mutation.isPending}>Create group</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
