import { zodResolver } from "@hookform/resolvers/zod";
import { Controller, useForm } from "react-hook-form";

import { Button } from "@/shared/components/ui/button";
import { DatePicker } from "@/shared/components/ui/date-picker";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FieldError, FormErrorBanner, FormLabel } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Textarea } from "@/shared/components/ui/textarea";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { postponeSurgery } from "../../api/otApi";
import { useSurgeryMutation } from "../../hooks/useOtMutations";
import { postponeFormSchema, type PostponeForm } from "../../schemas/otForms";
import type { Surgery } from "../../schemas/otSchema";

/** New date and time with a reason; charges and checklist stay as they are. */
export function PostponeDialog({ surgery, onClose }: { surgery: Surgery; onClose: () => void }) {
  const form = useForm<PostponeForm>({
    resolver: zodResolver(postponeFormSchema),
    defaultValues: { date: "", start: surgery.scheduledStart ?? "09:00", reason: "" },
  });
  const mutation = useSurgeryMutation(
    (input: PostponeForm) => postponeSurgery(surgery.id, input.date, input.start, input.reason),
    "Surgery postponed",
  );
  const guard = useGuardedClose(form.formState.isDirty, onClose);
  const errors = form.formState.errors;

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent size="sm" preventClose={mutation.isPending} {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Postpone surgery</DialogTitle>
            <DialogDescription>The room is checked again for the new time. Charges are kept, not duplicated.</DialogDescription>
          </DialogHeader>
          <form onSubmit={form.handleSubmit((input) => mutation.mutate(input, { onSuccess: onClose }))}>
            <DialogBody>
              <FormErrorBanner mutation={mutation} />
              <div className="grid gap-3 sm:grid-cols-2">
                <div className="grid gap-1.5">
                  <FormLabel htmlFor="pp-date" required>New date</FormLabel>
                  <Controller control={form.control} name="date" render={({ field }) => (
                    <DatePicker id="pp-date" value={field.value || null} onChange={(v) => field.onChange(v ?? "")} minDate="today" />
                  )} />
                  <FieldError message={errors.date?.message} />
                </div>
                <div className="grid gap-1.5">
                  <FormLabel htmlFor="pp-start" required>Start</FormLabel>
                  <Input id="pp-start" type="time" className="tabular" {...form.register("start")} />
                  <FieldError message={errors.start?.message} />
                </div>
              </div>
              <div className="grid gap-1.5">
                <FormLabel htmlFor="pp-reason" required>Reason</FormLabel>
                <Textarea id="pp-reason" rows={2} {...form.register("reason")} />
                <FieldError message={errors.reason?.message} />
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={mutation.isPending}>Postpone</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
