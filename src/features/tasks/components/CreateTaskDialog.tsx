import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";

import { IdSelect } from "@/features/ot/components/schedule/IdSelect";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FieldError, FormErrorBanner, FormLabel } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Textarea } from "@/shared/components/ui/textarea";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useCreateTask, useTaskTargets } from "../hooks/useTasks";
import { EXPIRY_CHOICES } from "../lib/taskLabels";
import { createTaskFormSchema, emptyTaskForm, type CreateTaskForm } from "../schemas/taskForms";
import { TaskTargetFields } from "./TaskTargetFields";

const NEVER = "never";

/** Title, priority, who gets it, optional visit/bed link and expiry. */
export function CreateTaskDialog({ onClose }: { onClose: () => void }) {
  const form = useForm<CreateTaskForm>({ resolver: zodResolver(createTaskFormSchema), defaultValues: emptyTaskForm });
  const targets = useTaskTargets(true);
  const mutation = useCreateTask();
  const guard = useGuardedClose(form.formState.isDirty, onClose);
  const errors = form.formState.errors;

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent preventClose={mutation.isPending} {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Create task</DialogTitle>
            <DialogDescription>
              Everyone it is sent to gets a notification; the first to accept takes it. Urgent tasks ring phones.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={form.handleSubmit((input) => mutation.mutate(input, { onSuccess: onClose }))}>
            <DialogBody>
              <FormErrorBanner mutation={mutation} />
              <div className="grid gap-1.5">
                <FormLabel htmlFor="task-title" required>Title</FormLabel>
                <Input id="task-title" placeholder="e.g. Clean Room 3" {...form.register("title")} />
                <FieldError message={errors.title?.message} />
              </div>
              <div className="grid gap-1.5">
                <FormLabel htmlFor="task-description">Description</FormLabel>
                <Textarea id="task-description" rows={2} {...form.register("description")} />
                <FieldError message={errors.description?.message} />
              </div>
              <div className="grid gap-3 sm:grid-cols-2">
                <div className="grid gap-1.5">
                  <FormLabel htmlFor="task-priority" required>Priority</FormLabel>
                  <Controller control={form.control} name="priority" render={({ field }) => (
                    <Select value={field.value} onValueChange={field.onChange}>
                      <SelectTrigger id="task-priority" className="w-full"><SelectValue /></SelectTrigger>
                      <SelectContent>
                        <SelectItem value="low">Low</SelectItem>
                        <SelectItem value="normal">Normal</SelectItem>
                        <SelectItem value="urgent">Urgent (rings phones)</SelectItem>
                      </SelectContent>
                    </Select>
                  )} />
                </div>
                <div className="grid gap-1.5">
                  <FormLabel htmlFor="task-expiry">Expires</FormLabel>
                  <Controller control={form.control} name="expiresInMinutes" render={({ field }) => (
                    <Select
                      value={field.value === null ? NEVER : String(field.value)}
                      onValueChange={(next) => field.onChange(next === NEVER ? null : Number(next))}
                    >
                      <SelectTrigger id="task-expiry" className="w-full"><SelectValue /></SelectTrigger>
                      <SelectContent>
                        <SelectItem value={NEVER}>Never</SelectItem>
                        {EXPIRY_CHOICES.map((choice) => (
                          <SelectItem key={choice.minutes} value={String(choice.minutes)}>In {choice.label}</SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  )} />
                </div>
              </div>
              <TaskTargetFields form={form} targets={targets.data} />
              <div className="grid gap-3 sm:grid-cols-2">
                <div className="grid gap-1.5">
                  <FormLabel htmlFor="task-visit">Link to visit</FormLabel>
                  <Controller control={form.control} name="targetVisitId" render={({ field }) => (
                    <IdSelect id="task-visit" optional value={field.value} onChange={field.onChange} options={targets.data?.visits ?? []} />
                  )} />
                </div>
                <div className="grid gap-1.5">
                  <FormLabel htmlFor="task-bed">Link to bed</FormLabel>
                  <Controller control={form.control} name="targetBedId" render={({ field }) => (
                    <IdSelect id="task-bed" optional value={field.value} onChange={field.onChange} options={targets.data?.beds ?? []} />
                  )} />
                </div>
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={mutation.isPending}>Send task</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
