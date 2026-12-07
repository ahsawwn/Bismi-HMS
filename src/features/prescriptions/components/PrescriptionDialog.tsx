import { useEffect, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { useConsultation } from "@/features/consultations/hooks/useConsultations";
import type { Consultation } from "@/features/consultations/schemas/consultationSchema";
import { useDoctors } from "@/features/doctors/hooks/useDoctors";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useGuardedClose } from "@/shared/hooks/useGuardedClose";
import { useKeepFocusVisible } from "@/shared/hooks/useKeepFocusVisible";
import { useCreatePrescription, useUpdatePrescription } from "../hooks/usePrescriptions";
import { prescriptionDefaults, toPrescriptionInput } from "../lib/prescriptionForm";
import { createPrescriptionSchema, type CreatePrescriptionInput, type Prescription } from "../schemas/prescriptionSchema";
import { PrescriptionItemsFields } from "./PrescriptionItemsFields";
import { PrescriptionNotesFields } from "./PrescriptionNotesFields";

const hasNotes = (c: Consultation | null | undefined): c is Consultation =>
  Boolean(c && (c.chiefComplaints || c.diagnosis || c.advice || c.followUpOn));

/**
 * Prescription form. The doctor is never re-asked: it comes from the visit's
 * token (`doctorId`) or the signed-in doctor. Notes already captured in the
 * consultation are shown read-only and copied in on save.
 */
export function PrescriptionDialog({
  visitId, prescription, patientName, doctorId: visitDoctorId, readOnly = false,
  open: controlledOpen, onOpenChange: controlledOnOpenChange,
}: {
  visitId: number;
  prescription?: Prescription;
  patientName?: string;
  doctorId?: number | null;
  readOnly?: boolean;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}) {
  const [internalOpen, setInternalOpen] = useState(false);
  const open = controlledOpen ?? internalOpen;
  const { user } = useAuth();
  const knownDoctorId = prescription?.doctorId ?? visitDoctorId ?? user?.doctorId ?? null;
  const showDoctorPicker = user?.role !== "doctor" && knownDoctorId === null;
  const doctors = useDoctors();
  const consultation = useConsultation(visitId, open);
  const consultNotes = hasNotes(consultation.data) ? consultation.data : null;
  const create = useCreatePrescription();
  const update = useUpdatePrescription();
  const saving = create.isPending || update.isPending;

  const form = useForm<CreatePrescriptionInput>({
    resolver: zodResolver(createPrescriptionSchema),
    defaultValues: prescriptionDefaults(visitId, knownDoctorId, prescription),
  });

  useEffect(() => {
    if (open) form.reset(prescriptionDefaults(visitId, knownDoctorId, prescription));
    // Reset only while opening so later auth refetches don't clobber the form.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, prescription, visitId, form]);

  function setOpen(next: boolean) {
    if (controlledOnOpenChange) controlledOnOpenChange(next);
    else setInternalOpen(next);
    if (!next) {
      create.reset();
      update.reset();
    }
  }
  useKeepFocusVisible(open);
  const guard = useGuardedClose(form.formState.isDirty, () => setOpen(false));

  const onSubmit = form.handleSubmit((values) => {
    const input = toPrescriptionInput(values, consultNotes);
    const onSuccess = () => {
      toast.success(prescription ? "Prescription updated" : "Prescription saved");
      setOpen(false);
    };
    const onError = (error: Error) => toast.error(error.message);
    if (prescription) update.mutate({ id: prescription.id, input }, { onSuccess, onError });
    else create.mutate({ ...input, visitId }, { onSuccess, onError });
  });

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? setOpen(true) : guard.requestClose())}>
        {controlledOpen === undefined && (
          <DialogTrigger asChild>
            <Button size="sm" variant={prescription ? "ghost" : "outline"} disabled={readOnly}>
              {prescription ? "Edit" : "Add prescription"}
            </Button>
          </DialogTrigger>
        )}
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>
              {prescription ? "Edit prescription" : "New prescription"}
              {patientName ? ` · ${patientName}` : ""}
            </DialogTitle>
            <DialogDescription>Medicines given during this visit.</DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={[create, update]} />
              <fieldset className="space-y-4" disabled={saving}>
                {showDoctorPicker && (
                  <div className="flex flex-col gap-1.5">
                    <Label>Doctor (optional)</Label>
                    <Controller
                      control={form.control}
                      name="doctorId"
                      render={({ field }) => (
                        <Select
                          value={field.value === null ? "none" : String(field.value)}
                          onValueChange={(value) => field.onChange(value === "none" ? null : Number(value))}
                        >
                          <SelectTrigger><SelectValue placeholder="Select" /></SelectTrigger>
                          <SelectContent>
                            <SelectItem value="none">Not specified</SelectItem>
                            {(doctors.data ?? []).filter((d) => d.active).map((d) => (
                              <SelectItem key={d.id} value={String(d.id)}>{d.name}</SelectItem>
                            ))}
                          </SelectContent>
                        </Select>
                      )}
                    />
                  </div>
                )}
                <PrescriptionNotesFields form={form} consultation={consultNotes} loading={consultation.isPending && consultation.fetchStatus !== "idle"} />
                <PrescriptionItemsFields form={form} visitId={visitId} />
              </fieldset>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" className="pointer-coarse:h-11" onClick={guard.requestClose} disabled={saving}>Cancel</Button>
              <Button type="submit" className="pointer-coarse:h-11" loading={saving}>{saving ? "Saving…" : "Save prescription"}</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
