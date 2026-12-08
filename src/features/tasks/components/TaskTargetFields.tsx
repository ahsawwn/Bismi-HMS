import { Controller, type UseFormReturn } from "react-hook-form";

import { IdSelect } from "@/features/ot/components/schedule/IdSelect";
import { FieldError, FormLabel } from "@/shared/components/ui/form";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { roleLabel } from "../lib/taskLabels";
import type { CreateTaskForm } from "../schemas/taskForms";
import type { TaskTargets } from "../schemas/taskSchema";

const TARGET_TYPES = [
  { value: "role", label: "All users with a role" },
  { value: "user", label: "Specific person" },
  { value: "group", label: "Group" },
  { value: "broadcast", label: "Everyone (not admins)" },
] as const;

/** Target type plus the one picker that matches it. */
export function TaskTargetFields({ form, targets }: { form: UseFormReturn<CreateTaskForm>; targets?: TaskTargets }) {
  const type = form.watch("targetType");
  const errors = form.formState.errors;
  return (
    <div className="grid gap-3 sm:grid-cols-2">
      <div className="grid gap-1.5">
        <FormLabel htmlFor="task-target-type" required>Send to</FormLabel>
        <Controller control={form.control} name="targetType" render={({ field }) => (
          <Select value={field.value} onValueChange={field.onChange}>
            <SelectTrigger id="task-target-type" className="w-full"><SelectValue /></SelectTrigger>
            <SelectContent>
              {TARGET_TYPES.map((option) => <SelectItem key={option.value} value={option.value}>{option.label}</SelectItem>)}
            </SelectContent>
          </Select>
        )} />
      </div>
      {type === "role" && (
        <div className="grid gap-1.5">
          <FormLabel htmlFor="task-role" required>Role</FormLabel>
          <Controller control={form.control} name="targetRole" render={({ field }) => (
            <Select value={field.value ?? ""} onValueChange={field.onChange}>
              <SelectTrigger id="task-role" className="w-full"><SelectValue placeholder="Choose…" /></SelectTrigger>
              <SelectContent>
                {(targets?.roles ?? []).map((role) => <SelectItem key={role} value={role}>{roleLabel(role)}</SelectItem>)}
              </SelectContent>
            </Select>
          )} />
          <FieldError message={errors.targetRole?.message} />
        </div>
      )}
      {type === "user" && (
        <div className="grid gap-1.5">
          <FormLabel htmlFor="task-user" required>Person</FormLabel>
          <Controller control={form.control} name="targetUserId" render={({ field }) => (
            <IdSelect
              id="task-user"
              value={field.value}
              onChange={field.onChange}
              options={(targets?.users ?? []).map((user) => ({ id: user.id, label: `${user.fullName} · ${user.roleLabel}` }))}
            />
          )} />
          <FieldError message={errors.targetUserId?.message} />
        </div>
      )}
      {type === "group" && (
        <div className="grid gap-1.5">
          <FormLabel htmlFor="task-group" required>Group</FormLabel>
          <Controller control={form.control} name="targetGroupId" render={({ field }) => (
            <IdSelect
              id="task-group"
              value={field.value}
              onChange={field.onChange}
              options={(targets?.groups ?? []).map((group) => ({ id: group.id, label: `${group.name} (${group.memberCount})` }))}
            />
          )} />
          <FieldError message={errors.targetGroupId?.message} />
        </div>
      )}
    </div>
  );
}
