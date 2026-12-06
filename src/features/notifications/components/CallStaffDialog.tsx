import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useCallStaff } from "../hooks/useNotificationCenter";
import { callStaffFormSchema, type CallStaffFormInput } from "../schemas/notificationCenterSchema";
import { CallTargetSelect } from "./CallTargetSelect";
import { FormMessage, FormErrorBanner } from "@/shared/components/ui/form";

const QUICK_MESSAGES = ["Come to room 3", "Patient ready for labs", "Need help with IV"];

interface CallStaffDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** The patient in consult, if any; the server adds their token to the message. */
  visitId?: number | null;
}

export function CallStaffDialog({ open, onOpenChange, visitId }: CallStaffDialogProps) {
  const callStaff = useCallStaff();
  const [custom, setCustom] = useState(false);
  const form = useForm<CallStaffFormInput>({
    resolver: zodResolver(callStaffFormSchema),
    defaultValues: { targetUserId: 0, message: "" },
  });
  const message = form.watch("message");
  const close = () => {
    form.reset();
    setCustom(false);
    onOpenChange(false);
  };
  const guard = useGuardedClose(form.formState.isDirty, close);

  function pickQuick(text: string | null) {
    setCustom(text === null);
    form.setValue("message", text ?? "", { shouldDirty: true, shouldValidate: text !== null });
  }

  const onSubmit = form.handleSubmit((values) =>
    callStaff.mutate(
      { ...values, visitId: visitId ?? null },
      {
        onSuccess: () => {
          toast.success("Staff notified");
          close();
        },
        onError: (error) => toast.error(error.message),
      },
    ),
  );

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? onOpenChange(true) : guard.requestClose())}>
        <DialogContent size="sm" {...guard.contentProps}>
          <form onSubmit={onSubmit}>
            <DialogHeader>
              <DialogTitle>Call staff</DialogTitle>
              <DialogDescription>They get an instant notification on their screen.</DialogDescription>
            </DialogHeader>
            <DialogBody>
              <FormErrorBanner mutation={callStaff} />
              <Controller
                control={form.control}
                name="targetUserId"
                render={({ field, fieldState }) => (
                  <CallTargetSelect
                    enabled={open}
                    value={field.value}
                    onChange={field.onChange}
                    error={fieldState.error?.message}
                  />
                )}
              />
              <div className="flex flex-col gap-1.5">
                <Label>Message</Label>
                <div className="flex flex-wrap gap-2">
                  {QUICK_MESSAGES.map((text) => (
                    <Button
                      key={text}
                      type="button"
                      size="sm"
                      variant={!custom && message === text ? "default" : "outline"}
                      onClick={() => pickQuick(text)}
                    >
                      {text}
                    </Button>
                  ))}
                  <Button
                    type="button"
                    size="sm"
                    variant={custom ? "default" : "outline"}
                    onClick={() => pickQuick(null)}
                  >
                    Custom…
                  </Button>
                </div>
                {custom && (
                  <Textarea
                    aria-label="Custom message"
                    rows={3}
                    maxLength={200}
                    autoFocus
                    placeholder="Type a short message"
                    {...form.register("message")}
                  />
                )}
                {form.formState.errors.message && (
                  <FormMessage>{form.formState.errors.message.message}</FormMessage>
                )}
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" className="pointer-coarse:h-11" onClick={guard.requestClose}>
                Cancel
              </Button>
              <Button type="submit" className="pointer-coarse:h-11" loading={callStaff.isPending}>
                {callStaff.isPending ? "Sending…" : "Send"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
