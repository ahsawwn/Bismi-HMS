import { useEffect } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Textarea } from "@/shared/components/ui/textarea";
import { useConsultation, useSaveConsultation } from "../hooks/useConsultations";
import {
  saveConsultationSchema,
  type Consultation,
  type SaveConsultationInput,
} from "../schemas/consultationSchema";

const emptyToNull = (value: unknown) => (value === "" ? null : String(value));

function defaults(visitId: number, doctorId: number): SaveConsultationInput {
  return {
    visitId,
    doctorId,
    chiefComplaints: null,
    examinationNotes: null,
    diagnosis: null,
    advice: null,
    followUpOn: null,
    complete: false,
  };
}

function fromConsultation(
  consultation: Consultation | null | undefined,
  visitId: number,
  doctorId: number,
): SaveConsultationInput {
  if (!consultation) return defaults(visitId, doctorId);
  return {
    visitId,
    doctorId,
    chiefComplaints: consultation.chiefComplaints,
    examinationNotes: consultation.examinationNotes,
    diagnosis: consultation.diagnosis,
    advice: consultation.advice,
    followUpOn: consultation.followUpOn,
    complete: false,
  };
}

export function ConsultationDialog({
  visitId,
  patientName,
  doctorId,
  open,
  onOpenChange,
  onCompleted,
}: {
  visitId: number;
  patientName: string;
  doctorId: number;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onCompleted?: () => void;
}) {
  const consultation = useConsultation(visitId, open);
  const save = useSaveConsultation();
  const resetSave = save.reset;
  const form = useForm<SaveConsultationInput>({
    resolver: zodResolver(saveConsultationSchema),
    defaultValues: defaults(visitId, doctorId),
  });

  useEffect(() => {
    if (open) {
      form.reset(fromConsultation(consultation.data, visitId, doctorId));
      resetSave();
    }
  }, [open, consultation.data, visitId, doctorId, form, resetSave]);

  if (!open) return null;

  const completedAt = consultation.data?.completedAt ?? null;
  const locked = Boolean(completedAt) || consultation.isError;

  function submit(complete: boolean) {
    return form.handleSubmit((values) => {
      const input = saveConsultationSchema.parse({
        ...values,
        visitId,
        doctorId,
        chiefComplaints: values.chiefComplaints?.trim() || null,
        examinationNotes: values.examinationNotes?.trim() || null,
        diagnosis: values.diagnosis?.trim() || null,
        advice: values.advice?.trim() || null,
        complete,
      });
      save.mutate(input, {
        onSuccess: () => {
          toast.success(complete ? "Consultation completed" : "Consultation saved");
          if (complete) {
            onOpenChange(false);
            onCompleted?.();
          }
        },
        onError: (error) => toast.error(error.message),
      });
    })();
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-h-[90vh] overflow-y-auto">
        <DialogHeader>
          <DialogTitle>Consultation · {patientName}</DialogTitle>
          <DialogDescription>
            Visit #{visitId} · {consultation.data?.doctorName ?? "Assigned doctor"}
          </DialogDescription>
        </DialogHeader>

        {consultation.isPending ? (
          <div className="space-y-2">
            <Skeleton className="h-20 w-full" />
            <Skeleton className="h-20 w-full" />
          </div>
        ) : consultation.isError ? (
          <p className="text-sm text-destructive">{consultation.error.message}</p>
        ) : (
          <form className="space-y-4" onSubmit={(event) => event.preventDefault()}>
            {completedAt && (
              <p className="rounded-md bg-muted p-3 text-xs text-muted-foreground">
                Completed {completedAt}. This consultation is read-only.
              </p>
            )}
            <div className="space-y-1">
              <Label htmlFor="consultation-complaints">Chief complaints</Label>
              <Textarea
                id="consultation-complaints"
                {...form.register("chiefComplaints", { setValueAs: emptyToNull })}
                disabled={locked}
              />
            </div>
            <div className="space-y-1">
              <Label htmlFor="consultation-examination">Examination notes</Label>
              <Textarea
                id="consultation-examination"
                {...form.register("examinationNotes", { setValueAs: emptyToNull })}
                disabled={locked}
              />
            </div>
            <div className="space-y-1">
              <Label htmlFor="consultation-diagnosis">Diagnosis</Label>
              <Textarea
                id="consultation-diagnosis"
                {...form.register("diagnosis", { setValueAs: emptyToNull })}
                disabled={locked}
              />
            </div>
            <div className="space-y-1">
              <Label htmlFor="consultation-advice">Advice</Label>
              <Textarea
                id="consultation-advice"
                {...form.register("advice", { setValueAs: emptyToNull })}
                disabled={locked}
              />
            </div>
            <div className="space-y-1">
              <Label htmlFor="consultation-follow-up">Follow-up date</Label>
              <Input
                id="consultation-follow-up"
                type="date"
                {...form.register("followUpOn", { setValueAs: emptyToNull })}
                disabled={locked}
              />
              {form.formState.errors.followUpOn && (
                <p className="mt-1.5 text-sm text-destructive">
                  {form.formState.errors.followUpOn.message}
                </p>
              )}
            </div>
          </form>
        )}
        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            Close
          </Button>
          {!locked && (
            <>
              <Button
                variant="outline"
                loading={save.isPending}
                onClick={() => void submit(false)}
              >
                Save draft
              </Button>
              <Button loading={save.isPending} onClick={() => void submit(true)}>
                Save &amp; complete
              </Button>
            </>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
