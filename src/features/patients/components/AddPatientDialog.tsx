import { useState } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { useNavigate } from "react-router-dom";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useCreatePatient, useSearchPatients } from "../hooks/usePatients";
import {
  BLOOD_GROUPS,
  createPatientSchema,
  GENDERS,
  type CreatePatientInput,
} from "../schemas/patientSchema";

const defaults: CreatePatientInput = {
  name: "",
  phone: null,
  altPhone: null,
  gender: null,
  dateOfBirth: null,
  ageYears: null,
  address: null,
  bloodGroup: null,
  allergies: null,
  chronicConditions: null,
  notes: null,
};

function FieldError({ message }: { message?: string }) {
  return message ? <p role="alert" className="text-xs text-destructive">{message}</p> : null;
}

const emptyToNull = (value: unknown) => (value === "" ? null : String(value));

export function AddPatientDialog() {
  const [open, setOpen] = useState(false);
  const navigate = useNavigate();
  const createPatient = useCreatePatient();
  const form = useForm<CreatePatientInput>({
    resolver: zodResolver(createPatientSchema),
    defaultValues: defaults,
  });
  const phone = form.watch("phone");
  const matches = useSearchPatients(phone ?? "");

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      form.reset(defaults);
      createPatient.reset();
    }
  }

  const onSubmit = form.handleSubmit((values) =>
    createPatient.mutate(values, {
      onSuccess: () => {
        toast.success("Patient registered");
        handleOpenChange(false);
      },
      onError: (error) => toast.error(error.message),
    })
  );

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger asChild>
        <Button size="sm"><Plus /> New patient</Button>
      </DialogTrigger>
      <DialogContent className="max-h-[90vh] overflow-y-auto">
        <DialogHeader>
          <DialogTitle>Register patient</DialogTitle>
          <DialogDescription>
            Phone numbers are de-duplicated. If an existing patient matches, use their record instead.
          </DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="patient-name">Name</Label>
            <Input id="patient-name" placeholder="e.g. Ayesha Khan" {...form.register("name")} />
            <FieldError message={form.formState.errors.name?.message} />
          </div>
          <div className="space-y-2">
            <Label htmlFor="patient-phone">Phone</Label>
            <Input
              id="patient-phone"
              inputMode="tel"
              placeholder="0300-1234567"
              {...form.register("phone", { setValueAs: emptyToNull })}
            />
            <FieldError message={form.formState.errors.phone?.message} />
            {(matches.data?.length ?? 0) > 0 && (
              <div className="rounded-md border p-2 text-sm">
                <p className="mb-1 text-xs text-muted-foreground">Existing patients with this phone</p>
                {matches.data?.map((patient) => (
                  <div key={patient.id} className="flex items-center justify-between gap-2 py-1">
                    <span>{patient.name}</span>
                    <Button
                      type="button"
                      variant="outline"
                      size="sm"
                      onClick={() => {
                        handleOpenChange(false);
                        navigate(`/patients/${patient.id}`);
                      }}
                    >
                      Use this patient
                    </Button>
                  </div>
                ))}
              </div>
            )}
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="patient-alt-phone">Alternate phone</Label>
              <Input id="patient-alt-phone" inputMode="tel" {...form.register("altPhone", { setValueAs: emptyToNull })} />
              <FieldError message={form.formState.errors.altPhone?.message} />
            </div>
            <div className="space-y-2">
              <Label htmlFor="patient-gender">Gender</Label>
              <Select
                value={form.watch("gender") ?? ""}
                onValueChange={(value) =>
                  form.setValue("gender", value === "none" ? null : (value as (typeof GENDERS)[number]))
                }
              >
                <SelectTrigger id="patient-gender"><SelectValue placeholder="Select" /></SelectTrigger>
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
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="patient-dob">Date of birth</Label>
              <Input id="patient-dob" type="date" {...form.register("dateOfBirth", { setValueAs: emptyToNull })} />
              <FieldError message={form.formState.errors.dateOfBirth?.message} />
            </div>
            <div className="space-y-2">
              <Label htmlFor="patient-age">Age (years)</Label>
              <Input
                id="patient-age"
                type="number"
                min={0}
                max={150}
                {...form.register("ageYears", {
                  setValueAs: (value) => (value === "" ? null : Number(value)),
                })}
              />
              <FieldError message={form.formState.errors.ageYears?.message} />
            </div>
          </div>
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="patient-blood">Blood group</Label>
              <Select
                value={form.watch("bloodGroup") ?? ""}
                onValueChange={(value) =>
                  form.setValue("bloodGroup", value === "none" ? null : (value as (typeof BLOOD_GROUPS)[number]))
                }
              >
                <SelectTrigger id="patient-blood"><SelectValue placeholder="Select" /></SelectTrigger>
                <SelectContent>
                  <SelectItem value="none">Unknown</SelectItem>
                  {BLOOD_GROUPS.map((group) => (
                    <SelectItem key={group} value={group}>{group}</SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
            <div className="space-y-2">
              <Label htmlFor="patient-address">Address</Label>
              <Input id="patient-address" {...form.register("address", { setValueAs: emptyToNull })} />
              <FieldError message={form.formState.errors.address?.message} />
            </div>
          </div>
          <div className="space-y-2">
            <Label htmlFor="patient-allergies">Allergies</Label>
            <Input id="patient-allergies" {...form.register("allergies", { setValueAs: emptyToNull })} />
          </div>
          <div className="space-y-2">
            <Label htmlFor="patient-conditions">Chronic conditions</Label>
            <Input id="patient-conditions" {...form.register("chronicConditions", { setValueAs: emptyToNull })} />
          </div>
          <div className="space-y-2">
            <Label htmlFor="patient-notes">Notes</Label>
            <Input id="patient-notes" {...form.register("notes", { setValueAs: emptyToNull })} />
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => handleOpenChange(false)}>Cancel</Button>
            <Button type="submit" disabled={createPatient.isPending}>
              {createPatient.isPending ? "Saving…" : "Register patient"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
