import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogClose, DialogContent, DialogFooter, DialogHeader, DialogTitle } from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useUpdatePatient } from "../hooks/usePatients";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";
import {
  BLOOD_GROUPS,
  GENDERS,
  WALK_IN_REASON,
  updatePatientSchema,
  type Patient,
  type UpdatePatientInput,
} from "../schemas/patientSchema";

const emptyToNull = (value: unknown) => (value === "" || value === null || value === undefined ? null : String(value));

function toValues(patient: Patient): UpdatePatientInput {
  return {
    name: patient.name,
    phone: patient.phone,
    altPhone: patient.altPhone,
    cnic: patient.cnic,
    cnicReason: patient.cnicReason,
    gender: patient.gender,
    dateOfBirth: patient.dateOfBirth,
    ageYears: patient.ageYears,
    address: patient.address,
    bloodGroup: patient.bloodGroup,
    allergies: patient.allergies,
    chronicConditions: patient.chronicConditions,
    notes: patient.notes,
  };
}

export function EditPatientDialog({
  patient,
  onOpenChange,
}: {
  patient: Patient;
  onOpenChange: () => void;
}) {
  const updatePatient = useUpdatePatient();
  const form = useForm<UpdatePatientInput>({
    resolver: zodResolver(updatePatientSchema),
    defaultValues: toValues(patient),
  });

  const onSubmit = form.handleSubmit((values) =>
    updatePatient.mutate(
      { id: patient.id, input: values },
      {
        onSuccess: () => {
          toast.success("Patient updated");
          onOpenChange();
        },
        onError: (error) => toast.error(error.message),
      }
    )
  );

  return (
    <Dialog open onOpenChange={onOpenChange}>
      <DialogContent className="max-h-[90vh] overflow-y-auto">
        <DialogHeader><DialogTitle>Edit patient</DialogTitle></DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="edit-patient-name">Name</Label>
            <Input id="edit-patient-name" {...form.register("name")} />
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="edit-patient-phone">Phone</Label>
              <Input id="edit-patient-phone" inputMode="tel" {...form.register("phone", { setValueAs: emptyToNull })} />
            </div>
            <div className="space-y-2">
              <Label htmlFor="edit-patient-alt-phone">Alternate phone</Label>
              <Input id="edit-patient-alt-phone" inputMode="tel" {...form.register("altPhone", { setValueAs: emptyToNull })} />
            </div>
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="edit-patient-cnic">CNIC</Label>
              <Input
                id="edit-patient-cnic"
                inputMode="numeric"
                placeholder="12345-1234567-1"
                {...form.register("cnic", { setValueAs: emptyToNull })}
              />
              {form.formState.errors.cnic && (
                <p role="alert" className="mt-1.5 text-sm text-destructive">
                  {form.formState.errors.cnic.message}
                </p>
              )}
            </div>
            <div className="space-y-2">
              <Label htmlFor="edit-patient-cnic-reason">Reason if no CNIC</Label>
              <Input
                id="edit-patient-cnic-reason"
                placeholder={WALK_IN_REASON}
                {...form.register("cnicReason", { setValueAs: emptyToNull })}
              />
            </div>
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="edit-patient-gender">Gender</Label>
              <Select
                value={form.watch("gender") ?? "none"}
                onValueChange={(value) =>
                  form.setValue("gender", value === "none" ? null : (value as (typeof GENDERS)[number]))
                }
              >
                <SelectTrigger id="edit-patient-gender"><SelectValue /></SelectTrigger>
                <SelectContent>
                  <SelectItem value="none">Not specified</SelectItem>
                  {GENDERS.map((gender) => (
                    <SelectItem key={gender} value={gender}>
                      {gender.charAt(0).toUpperCase() + gender.slice(1)}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
            <div className="space-y-2">
              <Label htmlFor="edit-patient-blood">Blood group</Label>
              <Select
                value={form.watch("bloodGroup") ?? "none"}
                onValueChange={(value) =>
                  form.setValue("bloodGroup", value === "none" ? null : (value as (typeof BLOOD_GROUPS)[number]))
                }
              >
                <SelectTrigger id="edit-patient-blood"><SelectValue /></SelectTrigger>
                <SelectContent>
                  <SelectItem value="none">Unknown</SelectItem>
                  {BLOOD_GROUPS.map((group) => (
                    <SelectItem key={group} value={group}>{group}</SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="edit-patient-dob">Date of birth</Label>
              <ControlledDatePicker id="edit-patient-dob" control={form.control} name="dateOfBirth" maxDate="today" yearDropdown clearable />
            </div>
            <div className="space-y-2">
              <Label htmlFor="edit-patient-age">Age (years)</Label>
              <Input
                id="edit-patient-age"
                type="number"
                min={0}
                max={150}
                {...form.register("ageYears", {
                  setValueAs: (value) => (value === "" ? null : Number(value)),
                })}
              />
            </div>
          </div>
          <div className="space-y-2">
            <Label htmlFor="edit-patient-address">Address</Label>
            <Input id="edit-patient-address" {...form.register("address", { setValueAs: emptyToNull })} />
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="edit-patient-allergies">Allergies</Label>
              <Input id="edit-patient-allergies" {...form.register("allergies", { setValueAs: emptyToNull })} />
            </div>
            <div className="space-y-2">
              <Label htmlFor="edit-patient-conditions">Chronic conditions</Label>
              <Input id="edit-patient-conditions" {...form.register("chronicConditions", { setValueAs: emptyToNull })} />
            </div>
          </div>
          <div className="space-y-2">
            <Label htmlFor="edit-patient-notes">Notes</Label>
            <Input id="edit-patient-notes" {...form.register("notes", { setValueAs: emptyToNull })} />
          </div>
          <DialogFooter>
            <DialogClose asChild><Button type="button" variant="outline">Cancel</Button></DialogClose>
            <Button type="submit" loading={updatePatient.isPending}>
              {updatePatient.isPending ? "Saving…" : "Save changes"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
