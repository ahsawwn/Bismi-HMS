import { useEffect, useState } from "react";
import { Controller, useFieldArray, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus, Trash2 } from "lucide-react";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { useDoctors } from "@/features/doctors/hooks/useDoctors";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Textarea } from "@/shared/components/ui/textarea";
import { useCreatePrescription, useUpdatePrescription } from "../hooks/usePrescriptions";
import {
  createPrescriptionSchema,
  type CreatePrescriptionInput,
  type Prescription,
  type UpdatePrescriptionInput,
} from "../schemas/prescriptionSchema";

const emptyItem: CreatePrescriptionInput["items"][number] = {
  medicineName: "",
  dosage: null,
  frequency: null,
  durationDays: null,
  instructions: null,
};

function defaults(visitId: number, doctorId: number | null): CreatePrescriptionInput {
  return {
    visitId,
    doctorId,
    complaints: null,
    diagnosis: null,
    advice: null,
    followUpOn: null,
    items: [{ ...emptyItem }],
  };
}

function fromPrescription(prescription: Prescription): CreatePrescriptionInput {
  return {
    visitId: prescription.visitId,
    doctorId: prescription.doctorId,
    complaints: prescription.complaints,
    diagnosis: prescription.diagnosis,
    advice: prescription.advice,
    followUpOn: prescription.followUpOn,
    items: prescription.items.map((item) => ({
      medicineName: item.medicineName,
      dosage: item.dosage,
      frequency: item.frequency,
      durationDays: item.durationDays,
      instructions: item.instructions,
    })),
  };
}

const emptyToNull = (value: unknown) => (value === "" ? null : String(value));
const numberOrNull = (value: unknown) =>
  value === "" || value === null || value === undefined ? null : Number(value);

export function PrescriptionDialog({
  visitId,
  prescription,
  patientName,
  readOnly = false,
  open: controlledOpen,
  onOpenChange: controlledOnOpenChange,
}: {
  visitId: number;
  prescription?: Prescription;
  patientName?: string;
  readOnly?: boolean;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
}) {
  const [internalOpen, setInternalOpen] = useState(false);
  const open = controlledOpen ?? internalOpen;
  const { user } = useAuth();
  const doctors = useDoctors();
  const create = useCreatePrescription();
  const update = useUpdatePrescription();

  function freshDefaults(): CreatePrescriptionInput {
    return prescription
      ? fromPrescription(prescription)
      : defaults(visitId, user?.doctorId ?? null);
  }

  const form = useForm<CreatePrescriptionInput>({
    resolver: zodResolver(createPrescriptionSchema),
    defaultValues: freshDefaults(),
  });
  const { fields, append, remove } = useFieldArray({ control: form.control, name: "items" });
  const availableDoctors = (doctors.data ?? []).filter((doctor) => doctor.active);

  useEffect(() => {
    if (open) form.reset(freshDefaults());
    // The signed-in doctor's id is the default; resetting only while the
    // dialog opens keeps later auth refetches from overwriting the form.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, prescription, visitId, form]);

  function handleOpenChange(next: boolean) {
    if (controlledOnOpenChange) controlledOnOpenChange(next);
    else setInternalOpen(next);
    if (!next) {
      create.reset();
      update.reset();
    }
  }

  const onSubmit = form.handleSubmit((values) => {
    const input: UpdatePrescriptionInput = {
      doctorId: values.doctorId,
      complaints: values.complaints?.trim() || null,
      diagnosis: values.diagnosis?.trim() || null,
      advice: values.advice?.trim() || null,
      followUpOn: values.followUpOn || null,
      items: values.items.map((item) => ({
        medicineName: item.medicineName.trim(),
        dosage: item.dosage?.trim() || null,
        frequency: item.frequency?.trim() || null,
        durationDays: item.durationDays,
        instructions: item.instructions?.trim() || null,
      })),
    };

    const onSuccess = () => {
      toast.success(prescription ? "Prescription updated" : "Prescription saved");
      handleOpenChange(false);
    };
    const onError = (error: Error) => toast.error(error.message);

    if (prescription) {
      update.mutate({ id: prescription.id, input }, { onSuccess, onError });
    } else {
      create.mutate({ ...input, visitId }, { onSuccess, onError });
    }
  });

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      {controlledOpen === undefined && (
        <DialogTrigger asChild>
          <Button size="sm" variant={prescription ? "ghost" : "outline"} disabled={readOnly}>
            {prescription ? "Edit" : "Add prescription"}
          </Button>
        </DialogTrigger>
      )}
      <DialogContent className="max-h-[90vh] overflow-y-auto">
        <DialogHeader>
          <DialogTitle>
            {prescription ? "Edit prescription" : "New prescription"}
            {patientName ? ` · ${patientName}` : ""}
          </DialogTitle>
          <DialogDescription>
            Record the diagnosis and medicines given during this visit.
          </DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="space-y-2">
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
                    {availableDoctors.map((doctor) => (
                      <SelectItem key={doctor.id} value={String(doctor.id)}>{doctor.name}</SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="presc-complaints">Complaints</Label>
              <Textarea id="presc-complaints" rows={2} {...form.register("complaints", { setValueAs: emptyToNull })} />
            </div>
            <div className="space-y-2">
              <Label htmlFor="presc-diagnosis">Diagnosis</Label>
              <Textarea id="presc-diagnosis" rows={2} {...form.register("diagnosis", { setValueAs: emptyToNull })} />
            </div>
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="presc-advice">Advice</Label>
              <Textarea id="presc-advice" rows={2} {...form.register("advice", { setValueAs: emptyToNull })} />
            </div>
            <div className="space-y-2">
              <Label htmlFor="presc-followup">Follow-up date</Label>
              <Input id="presc-followup" type="date" {...form.register("followUpOn", { setValueAs: emptyToNull })} />
              {form.formState.errors.followUpOn && (
                <p role="alert" className="mt-1.5 text-sm text-destructive">
                  {form.formState.errors.followUpOn.message}
                </p>
              )}
            </div>
          </div>

          <div className="space-y-2">
            <div className="flex items-center justify-between">
              <Label>Medicines</Label>
              <Button
                type="button"
                size="sm"
                variant="ghost"
                onClick={() => append({ ...emptyItem })}
                disabled={fields.length >= 100}
              >
                <Plus /> Add medicine
              </Button>
            </div>
            {fields.map((field, index) => (
              <div key={field.id} className="space-y-2 rounded-md border p-3">
                <div className="flex items-center justify-between gap-2">
                  <span className="text-xs font-medium text-muted-foreground">Medicine {index + 1}</span>
                  <Button
                    type="button"
                    size="icon-sm"
                    variant="ghost"
                    aria-label={`Remove medicine ${index + 1}`}
                    onClick={() => remove(index)}
                    disabled={fields.length === 1}
                  >
                    <Trash2 />
                  </Button>
                </div>
                <div className="grid gap-3 sm:grid-cols-2">
                  <div className="space-y-1">
                    <Input
                      placeholder="Medicine name"
                      aria-label={`Medicine ${index + 1} name`}
                      {...form.register(`items.${index}.medicineName`)}
                    />
                    {form.formState.errors.items?.[index]?.medicineName && (
                      <p role="alert" className="mt-1.5 text-sm text-destructive">
                        {form.formState.errors.items[index]?.medicineName?.message}
                      </p>
                    )}
                  </div>
                  <div className="space-y-1">
                    <Input placeholder="Dosage (e.g. 1-0-1)" aria-label={`Medicine ${index + 1} dosage`} {...form.register(`items.${index}.dosage`, { setValueAs: emptyToNull })} />
                  </div>
                  <div className="space-y-1">
                    <Input placeholder="Frequency" aria-label={`Medicine ${index + 1} frequency`} {...form.register(`items.${index}.frequency`, { setValueAs: emptyToNull })} />
                  </div>
                  <div className="space-y-1">
                    <Input type="number" min={0} placeholder="Duration (days)" aria-label={`Medicine ${index + 1} duration`} {...form.register(`items.${index}.durationDays`, { setValueAs: numberOrNull })} />
                  </div>
                </div>
                <Input placeholder="Instructions" aria-label={`Medicine ${index + 1} instructions`} {...form.register(`items.${index}.instructions`, { setValueAs: emptyToNull })} />
              </div>
            ))}
          </div>

          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => handleOpenChange(false)}>Cancel</Button>
            <Button type="submit" loading={create.isPending || update.isPending}>
              {create.isPending || update.isPending ? "Saving…" : "Save prescription"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
