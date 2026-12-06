import { useEffect } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Droplets } from "lucide-react";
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
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Textarea } from "@/shared/components/ui/textarea";
import { FieldError } from "@/features/ipd/components/FormFields";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useCreateIvRecording } from "../hooks/useIv";
import {
  createIvRecordingSchema,
  type CreateIvRecordingInput,
} from "../schemas/ivSchema";

const emptyToNull = (value: string | null | undefined) => value?.trim() || null;

export function RecordIvDialog({
  visitId,
  patientName,
  open,
  onOpenChange,
}: {
  visitId: number;
  patientName: string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const create = useCreateIvRecording();
  const form = useForm<CreateIvRecordingInput>({
    resolver: zodResolver(createIvRecordingSchema),
    defaultValues: {
      visitId,
      medicineName: "",
      dosage: null,
      frequency: null,
      reason: null,
    },
  });

  useEffect(() => {
    if (open) {
      form.reset({
        visitId,
        medicineName: "",
        dosage: null,
        frequency: null,
        reason: null,
      });
    }
  }, [open, visitId, form]);

  const guard = useGuardedClose(form.formState.isDirty, () => onOpenChange(false));

  const onSubmit = form.handleSubmit((values) => {
    create.mutate(
      {
        ...values,
        medicineName: values.medicineName.trim(),
        dosage: emptyToNull(values.dosage),
        frequency: emptyToNull(values.frequency),
        reason: emptyToNull(values.reason),
      },
      {
        onSuccess: () => {
          toast.success("IV medication recorded and flagged for admission");
          onOpenChange(false);
        },
        onError: (error) => toast.error(error.message),
      },
    );
  });

  return (
    <>
    <Dialog open={open} onOpenChange={(next) => (next ? onOpenChange(true) : guard.requestClose())}>
      <DialogContent size="sm" {...guard.contentProps}>
        <DialogHeader>
          <DialogTitle>Record IV medication</DialogTitle>
          <DialogDescription>
            {patientName} · Visit #{visitId}. Flag the need for inpatient care so reception can assign a bed.
          </DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit}>
          <DialogBody>
            <FormErrorBanner mutation={create} />
            <fieldset className="space-y-4" disabled={create.isPending}>
            <div className="space-y-1.5">
              <Label htmlFor="iv-medicine">Medicine</Label>
              <Input id="iv-medicine" placeholder="e.g. Normal saline" {...form.register("medicineName")} />
              <FieldError message={form.formState.errors.medicineName?.message} />
            </div>
            <div className="grid gap-4 sm:grid-cols-2">
              <div className="space-y-1.5">
                <Label htmlFor="iv-dosage">Dosage</Label>
                <Controller
                  control={form.control}
                  name="dosage"
                  render={({ field }) => (
                    <Input id="iv-dosage" value={field.value ?? ""} onChange={(event) => field.onChange(event.target.value || null)} />
                  )}
                />
              </div>
              <div className="space-y-1.5">
                <Label htmlFor="iv-frequency">Frequency</Label>
                <Controller
                  control={form.control}
                  name="frequency"
                  render={({ field }) => (
                    <Input id="iv-frequency" value={field.value ?? ""} onChange={(event) => field.onChange(event.target.value || null)} />
                  )}
                />
              </div>
            </div>
            <div className="space-y-1.5">
              <Label htmlFor="iv-reason">Reason / indication</Label>
              <Controller
                control={form.control}
                name="reason"
                render={({ field }) => (
                  <Textarea id="iv-reason" rows={3} value={field.value ?? ""} onChange={(event) => field.onChange(event.target.value || null)} />
                )}
              />
              <FieldError message={form.formState.errors.reason?.message} />
            </div>
            </fieldset>
          </DialogBody>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={guard.requestClose} disabled={create.isPending}>
              Cancel
            </Button>
            <Button type="submit" loading={create.isPending}>
              <Droplets /> Record IV
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
    {guard.confirm}
    </>
  );
}
