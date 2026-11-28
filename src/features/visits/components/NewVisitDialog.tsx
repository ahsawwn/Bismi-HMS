import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { PatientPicker } from "@/shared/components/ui/patient-picker";
import type { Patient } from "@/features/patients/schemas/patientSchema";
import { useActiveShift } from "@/features/shifts/hooks/useShifts";
import { useDoctors } from "@/features/doctors/hooks/useDoctors";
import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useCreateVisit } from "../hooks/useVisits";
import { createVisitFormSchema, type CreateVisitFormValues } from "../schemas/visitSchema";

const defaults: CreateVisitFormValues = {
  patientId: 0,
  doctorId: null,
  notes: null,
};

export function NewVisitDialog() {
  const [open, setOpen] = useState(false);
  const [patient, setPatient] = useState<Patient | null>(null);
  const activeShift = useActiveShift();
  const doctors = useDoctors();
  const createVisit = useCreateVisit();
  const form = useForm<CreateVisitFormValues>({
    resolver: zodResolver(createVisitFormSchema),
    defaultValues: defaults,
  });
  const { control, formState } = form;

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      form.reset(defaults);
      setPatient(null);
      createVisit.reset();
    }
  }

  const availableDoctors = (doctors.data ?? []).filter((doctor) => doctor.active);

  const onSubmit = form.handleSubmit((values) => {
    const shiftId = activeShift.data?.id;
    if (!shiftId) {
      toast.error("Open a shift before recording a visit");
      return;
    }
    createVisit.mutate(
      { ...values, shiftId },
      {
        onSuccess: () => {
          toast.success("Visit recorded");
          handleOpenChange(false);
        },
        onError: (error) => toast.error(error.message),
      }
    );
  });

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger asChild>
        <Button size="sm" disabled={!activeShift.data}><Plus /> New visit</Button>
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>New visit</DialogTitle>
          <DialogDescription>Select a registered patient. Patient details cannot be edited after the visit is created.</DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="space-y-2">
            <Label>Patient</Label>
            <PatientPicker
              value={patient}
              onChange={(selected) => {
                setPatient(selected);
                form.setValue("patientId", selected?.id ?? 0, { shouldValidate: true });
              }}
            />
            {formState.errors.patientId && (
              <p role="alert" className="mt-1.5 text-sm text-destructive">
                Select a patient before creating the visit
              </p>
            )}
          </div>
          <div className="space-y-2">
            <Label>Doctor (optional)</Label>
            <Controller
              control={control}
              name="doctorId"
              render={({ field }) => (
                <Select
                  value={field.value === null ? "none" : String(field.value)}
                  onValueChange={(value) => field.onChange(value === "none" ? null : Number(value))}
                >
                  <SelectTrigger><SelectValue placeholder="Select" /></SelectTrigger>
                  <SelectContent>
                    <SelectItem value="none">No doctor</SelectItem>
                    {availableDoctors.map((doctor) => (
                      <SelectItem key={doctor.id} value={String(doctor.id)}>{doctor.name}</SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              )}
            />
          </div>
          <div className="space-y-2">
            <Label htmlFor="visit-notes">Notes (optional)</Label>
            <Input
              id="visit-notes"
              {...form.register("notes", {
                setValueAs: (value) => (value === "" ? null : String(value)),
              })}
            />
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => handleOpenChange(false)}>Cancel</Button>
            <Button type="submit" loading={createVisit.isPending}>
              {createVisit.isPending ? "Saving…" : "Create visit"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
