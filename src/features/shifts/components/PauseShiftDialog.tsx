import { Controller, useForm, useWatch } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody,
  DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { Label } from "@/shared/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/shared/components/ui/radio-group";
import { Textarea } from "@/shared/components/ui/textarea";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { usePauseShift } from "../hooks/useShifts";
import { PAUSE_REASONS, pauseShiftSchema, type PauseShiftInput } from "../schemas/shiftSchema";
import { FormMessage, FormErrorBanner } from "@/shared/components/ui/form";

interface PauseShiftDialogProps {
  shiftId: number;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Set when an admin pauses someone else's shift. */
  ownerName?: string;
}

/** Pausing needs no code: the shift stays open, money and stock actions stop. */
export function PauseShiftDialog({ shiftId, open, onOpenChange, ownerName }: PauseShiftDialogProps) {
  const pause = usePauseShift();
  const form = useForm<PauseShiftInput>({
    resolver: zodResolver(pauseShiftSchema),
    defaultValues: { shiftId, reason: "break", notes: null },
  });
  const reason = useWatch({ control: form.control, name: "reason" });
  const close = () => {
    form.reset();
    onOpenChange(false);
  };
  const guard = useGuardedClose(form.formState.isDirty, close);

  const onSubmit = form.handleSubmit((values) =>
    pause.mutate(
      { ...values, notes: values.notes?.trim() ? values.notes.trim() : null },
      {
        onSuccess: () => {
          toast.success(ownerName ? `${ownerName}'s shift is paused` : "Shift paused");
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
              <DialogTitle>{ownerName ? `Pause ${ownerName}'s shift` : "Pause shift"}</DialogTitle>
              <DialogDescription>
                No code needed. Reads keep working; payments, visits and stock wait until you resume.
              </DialogDescription>
            </DialogHeader>
            <DialogBody>
              <FormErrorBanner mutation={pause} />
              <Controller
                control={form.control}
                name="reason"
                render={({ field }) => (
                  <RadioGroup value={field.value} onValueChange={field.onChange} className="gap-2">
                    {PAUSE_REASONS.map((option) => (
                      <div key={option.value} className="flex items-center gap-2">
                        <RadioGroupItem id={`pause-${option.value}`} value={option.value} />
                        <Label htmlFor={`pause-${option.value}`}>{option.label}</Label>
                      </div>
                    ))}
                  </RadioGroup>
                )}
              />
              <div className="grid gap-1.5">
                <Label htmlFor="pause-notes">Notes{reason === "other" ? "" : " (optional)"}</Label>
                <Textarea id="pause-notes" rows={2} maxLength={300} {...form.register("notes")} />
                {form.formState.errors.notes && (
                  <FormMessage>
                    {form.formState.errors.notes.message}
                  </FormMessage>
                )}
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>
                Cancel
              </Button>
              <Button type="submit" loading={pause.isPending}>
                {pause.isPending ? "Pausing…" : "Pause shift"}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
