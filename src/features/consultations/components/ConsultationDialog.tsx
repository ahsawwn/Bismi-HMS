import { useEffect, useRef, useState } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { toast } from "sonner";

import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useKeepFocusVisible } from "@/shared/hooks/useKeepFocusVisible";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { ObstetricSection } from "@/features/gynec/components/ObstetricSection";
import { ConsultVitalsCard } from "@/features/opd-vitals/components/ConsultVitalsCard";
import { VitalsWaiverDialog } from "@/features/opd-vitals/components/VitalsWaiverDialog";
import { useOpdVitalsRequirement, useVisitVitals } from "@/features/opd-vitals/hooks/useVisitVitals";
import { useVisit } from "@/features/visits/hooks/useVisits";
import { useConsultationAutosave } from "../hooks/useConsultationAutosave";
import { useConsultation, useSaveConsultation } from "../hooks/useConsultations";
import { fromConsultation, toConsultationInput } from "../lib/consultationForm";
import { saveConsultationSchema, type SaveConsultationInput } from "../schemas/consultationSchema";
import { ConsultActionBar } from "./ConsultActionBar";
import { ConsultationFields } from "./ConsultationFields";
import { ConsultPatientBlock } from "./ConsultPatientBlock";

/**
 * Doctor consult. The doctor comes from the visit's token (the signed-in
 * doctor's own queue) and the patient from reception — neither is re-asked.
 */
export function ConsultationDialog({
  visitId,
  patientName,
  doctorId,
  tokenLabel,
  open,
  onOpenChange,
  onCompleted,
}: {
  visitId: number;
  patientName: string;
  doctorId: number;
  tokenLabel?: string | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onCompleted?: () => void;
}) {
  const consultation = useConsultation(visitId, open);
  const save = useSaveConsultation();
  const form = useForm<SaveConsultationInput>({
    resolver: zodResolver(saveConsultationSchema),
    defaultValues: fromConsultation(null, visitId, doctorId),
  });
  const loadedFor = useRef<number | null>(null);
  // Manual saves lock the fields; silent autosaves must not steal focus.
  const [manualSaving, setManualSaving] = useState(false);

  // Load server values once per visit; later refetches (after autosave) must
  // not overwrite what the doctor is typing.
  useEffect(() => {
    if (!open || !consultation.isSuccess || loadedFor.current === visitId) return;
    loadedFor.current = visitId;
    form.reset(fromConsultation(consultation.data, visitId, doctorId));
  }, [open, consultation.isSuccess, consultation.data, visitId, doctorId, form]);

  const completedAt = consultation.data?.completedAt ?? null;
  const locked = Boolean(completedAt) || consultation.isError;
  const saving = save.isPending;

  const { user } = useAuth();
  const [waiverOpen, setWaiverOpen] = useState(false);
  const visit = useVisit(visitId);
  const vitalsRequirement = useOpdVitalsRequirement();
  const visitVitals = useVisitVitals(visitId, open);
  const opdVisit = visit.data != null && ["opd", "walkin_lab"].includes(visit.data.visitType ?? "opd");
  const vitalsMissing = opdVisit && visitVitals.isSuccess && visitVitals.data.length === 0;
  const vitalsRequired = Boolean(vitalsRequirement.data?.opdRequired) && vitalsMissing;
  const completeDisabledReason = vitalsRequired ? "Record vitals first (or ask the nurse)" : null;
  const canWaiveVitals =
    vitalsRequired && Boolean(user?.role && vitalsRequirement.data?.waiverRoles.includes(user.role));

  function submit(complete: boolean, silent = false, waiverReason?: string) {
    if (saving) return void (silent || autosave.queueTap(complete));
    void form.handleSubmit((values) => {
      const input = toConsultationInput(values, visitId, doctorId, complete, waiverReason);
      if (!silent) setManualSaving(true);
      save.mutate(input, {
        onSettled: () => setManualSaving(false),
        onSuccess: () => {
          autosave.markSaved();
          form.reset(values, { keepValues: true });
          if (!silent) toast.success(complete ? "Consultation completed" : "Draft saved");
          if (complete) {
            onOpenChange(false);
            onCompleted?.();
          }
        },
        onError: (error) => {
          autosave.retryLater();
          if (silent) toast.error(`Autosave failed: ${error.message}`, { id: "consult-autosave" });
          else toast.error(error.message);
        },
      });
    })();
  }

  function waiveVitalsAndComplete(reason: string) {
    // Closes itself only when the whole consult dialog closes on success;
    // left open on error so the reason is not retyped after a retry.
    submit(true, false, reason);
  }

  const autosave = useConsultationAutosave({
    form,
    enabled: open && !locked && consultation.isSuccess,
    saveDraft: (silent) => submit(false, silent),
    saving,
    replay: (complete) => submit(complete),
  });
  useKeepFocusVisible(open);
  const guard = useGuardedClose(form.formState.isDirty && !locked, () => onOpenChange(false));
  const suggestComplaint = (text: string) => {
    const current = form.getValues("chiefComplaints")?.trim();
    if (current?.includes(text)) return;
    form.setValue("chiefComplaints", current ? `${text}\n${current}` : text, { shouldDirty: true });
  };

  if (!open) return null;

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? onOpenChange(true) : guard.requestClose())}>
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Consultation · {patientName}</DialogTitle>
            <DialogDescription>
              Visit #{visitId} · {consultation.data?.doctorName ?? "Your consult"}
            </DialogDescription>
          </DialogHeader>

          <DialogBody>
            <ConsultPatientBlock visitId={visitId} />
            <ConsultVitalsCard visitId={visitId} patientName={patientName} tokenLabel={tokenLabel} />

            {consultation.isPending ? (
              <div className="space-y-2">
                <Skeleton className="h-20 w-full" />
                <Skeleton className="h-20 w-full" />
              </div>
            ) : consultation.isError ? (
              <p className="text-sm text-destructive">{consultation.error.message}</p>
            ) : (
              <form onSubmit={(event) => event.preventDefault()} onBlur={autosave.flushOnBlur}>
                {completedAt && (
                  <p className="mb-4 rounded-md bg-muted p-3 text-xs text-muted-foreground">
                    Completed {completedAt}. This consultation is read-only.
                  </p>
                )}
                <ConsultationFields
                  form={form}
                  disabled={locked || manualSaving}
                  beforeDiagnosis={
                    <ObstetricSection visitId={visitId} disabled={locked} onSuggestComplaint={suggestComplaint} />
                  }
                />
              </form>
            )}
          </DialogBody>
          <ConsultActionBar
            locked={locked}
            saving={manualSaving}
            savedLabel={autosave.label}
            completeDisabledReason={completeDisabledReason}
            onWaiveVitals={canWaiveVitals ? () => setWaiverOpen(true) : undefined}
            onCancel={guard.requestClose}
            onSaveDraft={() => submit(false)}
            onComplete={() => submit(true)}
          />
        </DialogContent>
      </Dialog>
      <VitalsWaiverDialog
        open={waiverOpen}
        pending={manualSaving}
        onConfirm={waiveVitalsAndComplete}
        onClose={() => setWaiverOpen(false)}
      />
      {guard.confirm}
    </>
  );
}
