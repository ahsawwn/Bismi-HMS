import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { useActiveShift } from "@/features/shifts/hooks/useShifts";
import { useDoctors } from "@/features/doctors/hooks/useDoctors";
import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useCreateVisit } from "../hooks/useVisits";
import { createVisitSchema, type CreateVisitInput } from "../schemas/visitSchema";

const defaults: CreateVisitInput = {
  shiftId: 0,
  patientName: "",
  patientPhone: null,
  patientAge: null,
  patientGender: null,
  doctorId: null,
  notes: null,
};

export function NewVisitDialog() {
  const [open, setOpen] = useState(false);
  const activeShift = useActiveShift();
  const doctors = useDoctors();
  const createVisit = useCreateVisit();
  const form = useForm<CreateVisitInput>({
    resolver: zodResolver(createVisitSchema),
    defaultValues: defaults,
  });
  const { register, control, formState } = form;

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      form.reset(defaults);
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
          <DialogDescription>Patient details cannot be edited after the visit is created.</DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="visit-patient">Patient name</Label>
            <Input id="visit-patient" placeholder="Patient name" {...register("patientName")} />
            {formState.errors.patientName && <p role="alert" className="text-xs text-destructive">{formState.errors.patientName.message}</p>}
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="visit-phone">Phone (optional)</Label>
              <Input id="visit-phone" inputMode="tel" {...register("patientPhone", { setValueAs: (value) => value === "" ? null : String(value) })} />
            </div>
            <div className="space-y-2">
              <Label htmlFor="visit-age">Age (optional)</Label>
              <Input id="visit-age" type="number" min="0" max="120" {...register("patientAge", { setValueAs: (value) => value === "" ? null : Number(value) })} />
              {formState.errors.patientAge && <p role="alert" className="text-xs text-destructive">{formState.errors.patientAge.message}</p>}
            </div>
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label>Gender (optional)</Label>
              <Controller
                control={control}
                name="patientGender"
                render={({ field }) => (
                  <Select value={field.value ?? "none"} onValueChange={(value) => field.onChange(value === "none" ? null : value)}>
                    <SelectTrigger><SelectValue placeholder="Select" /></SelectTrigger>
                    <SelectContent>
                      <SelectItem value="none">Not specified</SelectItem>
                      <SelectItem value="male">Male</SelectItem>
                      <SelectItem value="female">Female</SelectItem>
                      <SelectItem value="other">Other</SelectItem>
                    </SelectContent>
                  </Select>
                )}
              />
            </div>
            <div className="space-y-2">
              <Label>Doctor (optional)</Label>
              <Controller
                control={control}
                name="doctorId"
                render={({ field }) => (
                  <Select value={field.value === null ? "none" : String(field.value)} onValueChange={(value) => field.onChange(value === "none" ? null : Number(value))}>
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
          </div>
          <div className="space-y-2">
            <Label htmlFor="visit-notes">Notes (optional)</Label>
            <Input id="visit-notes" {...register("notes", { setValueAs: (value) => value === "" ? null : String(value) })} />
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => handleOpenChange(false)}>Cancel</Button>
            <Button type="submit" disabled={createVisit.isPending}>{createVisit.isPending ? "Saving…" : "Create visit"}</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
