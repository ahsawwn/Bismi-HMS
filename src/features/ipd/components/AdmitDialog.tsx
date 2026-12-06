import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { useDoctors } from "@/features/doctors/hooks/useDoctors";
import { PatientPicker } from "@/shared/components/ui/patient-picker";
import type { Patient } from "@/features/patients/schemas/patientSchema";
import { useVisits } from "@/features/visits/hooks/useVisits";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { Label } from "@/shared/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/components/ui/select";
import { useAdmitPatient } from "../hooks/useIpd";
import { createAdmissionSchema, type Bed, type CreateAdmissionInput } from "../schemas/ipdSchema";
import { FieldError, NullableTextarea } from "./FormFields";

const NONE = "none";
const defaults: CreateAdmissionInput = {
  patientId: 0,
  bedId: 0,
  doctorId: null,
  visitId: null,
  dailyRatePaise: null,
  notes: null,
};

export function AdmitDialog({ beds }: { beds: Bed[] }) {
  const [open, setOpen] = useState(false);
  const [patient, setPatient] = useState<Patient | null>(null);
  const doctors = useDoctors();
  const visits = useVisits();
  const admit = useAdmitPatient();
  const form = useForm<CreateAdmissionInput>({
    resolver: zodResolver(createAdmissionSchema),
    defaultValues: defaults,
  });
  const availableBeds = beds.filter((bed) => bed.status === "available");

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      form.reset(defaults);
      setPatient(null);
      admit.reset();
    }
  }

  const onSubmit = form.handleSubmit((values) => {
    admit.mutate({ ...values, patientId: patient?.id ?? 0 }, {
      onSuccess: () => {
        toast.success("Patient admitted");
        handleOpenChange(false);
      },
      onError: (error) => toast.error(error.message),
    });
  });

  const guard = useDirtyGuard(form, () => handleOpenChange(false));

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? handleOpenChange(true) : guard.requestClose())}>
        <DialogTrigger asChild>
          <Button size="sm" disabled={availableBeds.length === 0}><Plus /> Admit patient</Button>
        </DialogTrigger>
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Admit patient</DialogTitle>
            <DialogDescription>
              Assign an available bed. The bed's daily rate is fixed on the stay unless overridden.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={admit} />
              <div className="space-y-2">
                <Label>Patient</Label>
                <PatientPicker
                  value={patient}
                  onChange={(next) => {
                    setPatient(next);
                    form.setValue("patientId", next?.id ?? 0);
                    form.setValue("visitId", null);
                  }}
                />
                <FieldError message={form.formState.errors.patientId?.message} />
              </div>
              <div className="space-y-2">
                <Label htmlFor="admit-bed">Bed</Label>
                <Controller
                  control={form.control}
                  name="bedId"
                  render={({ field }) => (
                    <Select value={field.value ? String(field.value) : ""} onValueChange={(value) => field.onChange(Number(value))}>
                      <SelectTrigger id="admit-bed"><SelectValue placeholder="Select bed" /></SelectTrigger>
                      <SelectContent>
                        {availableBeds.map((bed) => (
                          <SelectItem key={bed.id} value={String(bed.id)}>
                            {bed.wardName} · {bed.bedNumber}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  )}
                />
                <FieldError message={form.formState.errors.bedId?.message} />
              </div>
              <div className="space-y-2">
                <Label htmlFor="admit-doctor">Admitting doctor (optional)</Label>
                <Controller
                  control={form.control}
                  name="doctorId"
                  render={({ field }) => (
                    <Select
                      value={field.value === null ? NONE : String(field.value)}
                      onValueChange={(value) => field.onChange(value === NONE ? null : Number(value))}
                    >
                      <SelectTrigger id="admit-doctor"><SelectValue /></SelectTrigger>
                      <SelectContent>
                        <SelectItem value={NONE}>None</SelectItem>
                        {doctors.data
                          ?.filter((doctor) => doctor.active)
                          .map((doctor) => (
                            <SelectItem key={doctor.id} value={String(doctor.id)}>{doctor.name}</SelectItem>
                          ))}
                      </SelectContent>
                    </Select>
                  )}
                />
              </div>
              <div className="space-y-2">
                <Label htmlFor="admit-visit">Linked visit (optional)</Label>
                <Controller
                  control={form.control}
                  name="visitId"
                  render={({ field }) => (
                    <Select
                      value={field.value === null ? NONE : String(field.value)}
                      onValueChange={(value) => field.onChange(value === NONE ? null : Number(value))}
                    >
                      <SelectTrigger id="admit-visit"><SelectValue /></SelectTrigger>
                      <SelectContent>
                        <SelectItem value={NONE}>None</SelectItem>
                        {visits.data
                          ?.filter((visit) => visit.patientId === patient?.id)
                          .map((visit) => (
                            <SelectItem key={visit.id} value={String(visit.id)}>
                              Visit #{visit.id} · {new Date(visit.createdAt).toLocaleDateString()}
                            </SelectItem>
                          ))}
                      </SelectContent>
                    </Select>
                  )}
                />
              </div>
              <NullableTextarea
                id="admit-notes"
                control={form.control}
                name="notes"
                label="Admission notes (optional)"
              />
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={admit.isPending}>{admit.isPending ? "Admitting…" : "Admit"}</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
