import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FieldError, FormErrorBanner } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { reasonSchema, type ReasonInput } from "../schemas/bloodbankSchema";

interface Props {
  title: string;
  description: string;
  actionLabel: string;
  mutation: { isPending: boolean; isError: boolean; error: unknown; submittedAt: number };
  onSubmit: (reason: string) => Promise<unknown>;
  onClose: () => void;
}

/** Cancel a request, discard or return a unit: always with a written reason. */
export function ReasonDialog({ title, description, actionLabel, mutation, onSubmit, onClose }: Props) {
  const form = useForm<ReasonInput>({ resolver: zodResolver(reasonSchema), defaultValues: { reason: "" } });
  const guard = useGuardedClose(form.formState.isDirty, onClose);
  const submit = form.handleSubmit(async ({ reason }) => {
    try {
      await onSubmit(reason);
      toast.success(`${actionLabel}: done`);
      onClose();
    } catch (error) {
      toast.error((error as Error).message);
    }
  });

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent size="confirm" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>{title}</DialogTitle>
            <DialogDescription>{description}</DialogDescription>
          </DialogHeader>
          <form onSubmit={submit}>
            <DialogBody>
              <FormErrorBanner mutation={mutation} />
              <div className="grid gap-1.5">
                <Label htmlFor="blood-reason">Reason</Label>
                <Textarea id="blood-reason" rows={3} {...form.register("reason")} />
                <FieldError message={form.formState.errors.reason?.message} />
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Back</Button>
              <Button type="submit" variant="destructive" loading={mutation.isPending}>{actionLabel}</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
