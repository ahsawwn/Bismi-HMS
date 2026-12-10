import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { DoctorCompensationFields } from "@/features/earnings/components/DoctorCompensationFields";
import { useUpdateDoctor } from "../hooks/useDoctors";
import { updateDoctorSchema, type Doctor, type UpdateDoctorInput } from "../schemas/doctorSchema";

function toValues(doctor: Doctor): UpdateDoctorInput {
  return {
    name: doctor.name,
    specialty: doctor.specialty,
    specialtyDetail: doctor.specialtyDetail ?? null,
    defaultFeePaise: doctor.defaultFeePaise,
    active: doctor.active,
    pmdcNumber: doctor.pmdcNumber,
  };
}

export function EditDoctorDialog({ doctor, onOpenChange }: { doctor: Doctor; onOpenChange: () => void }) {
  const updateDoctor = useUpdateDoctor();
  const form = useForm<UpdateDoctorInput>({
    resolver: zodResolver(updateDoctorSchema),
    defaultValues: toValues(doctor),
  });
  const { register } = form;

  const onSubmit = form.handleSubmit((values) =>
    updateDoctor.mutate(
      { id: doctor.id, input: values },
      {
        onSuccess: () => {
          toast.success("Doctor updated");
          onOpenChange();
        },
        onError: (error) => toast.error(error.message),
      }
    )
  );

  const guard = useDirtyGuard(form, onOpenChange);

  return (
    <>
      <Dialog open onOpenChange={(next) => !next && guard.requestClose()}>
        <DialogContent size="sm" {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>Edit doctor</DialogTitle>
            <DialogDescription>Changes apply to future charges, not past visits.</DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={updateDoctor} />
              <div className="space-y-2">
                <Label htmlFor="edit-doctor-name">Name</Label>
                <Input id="edit-doctor-name" {...register("name")} />
              </div>
              <div className="space-y-2">
                <Label htmlFor="edit-doctor-specialty">Specialty</Label>
                <Input id="edit-doctor-specialty" {...register("specialty")} />
                <p className="text-xs text-muted-foreground">Gynecology or Obstetrics turns on the obstetric consult workflow.</p>
              </div>
              <div className="space-y-2">
                <Label htmlFor="edit-doctor-specialty-detail">Specialty sub-category</Label>
                <Input id="edit-doctor-specialty-detail" placeholder="e.g. Gynecologist, Obstetrician, Both"
                  {...register("specialtyDetail", { setValueAs: (value: string | null) => value?.trim() || null })} />
              </div>
              <div className="space-y-2">
                <Label htmlFor="edit-doctor-pmdc">PMDC number</Label>
                <Input
                  id="edit-doctor-pmdc"
                  placeholder="Printed under the signature on prescriptions"
                  {...register("pmdcNumber", { setValueAs: (value: string | null) => value?.trim() || null })}
                />
              </div>
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="edit-doctor-fee">Default fee (PKR)</Label>
                  <Controller
                    control={form.control}
                    name="defaultFeePaise"
                    render={({ field }) => (
                      <ControlledMoneyInput
                        id="edit-doctor-fee"
                        value={field.value}
                        onChange={field.onChange}
                      />
                    )}
                  />
                </div>
                <div className="space-y-2">
                  <Label>Status</Label>
                  <Controller
                    control={form.control}
                    name="active"
                    render={({ field }) => (
                      <Select value={String(field.value)} onValueChange={(value) => field.onChange(value === "true")}>
                        <SelectTrigger><SelectValue /></SelectTrigger>
                        <SelectContent>
                          <SelectItem value="true">Active</SelectItem>
                          <SelectItem value="false">Inactive</SelectItem>
                        </SelectContent>
                      </Select>
                    )}
                  />
                </div>
              </div>
              <DoctorCompensationFields doctorId={doctor.id} />
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={updateDoctor.isPending}>Save changes</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
