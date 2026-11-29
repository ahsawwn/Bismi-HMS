import { useState } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { useNavigate } from "react-router-dom";
import { toast } from "sonner";

import { ApiError } from "@/shared/lib/api";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { useCreatePatient, useSearchPatients } from "../hooks/usePatients";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";
import {
  BLOOD_GROUPS,
  createPatientSchema,
  GENDERS,
  WALK_IN_REASON,
  type CreatePatientInput,
} from "../schemas/patientSchema";

const defaults: CreatePatientInput = {
  name: "",
  phone: null,
  altPhone: null,
  cnic: null,
  cnicReason: null,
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
  return message ? <p role="alert" className="mt-1.5 text-sm text-destructive">{message}</p> : null;
}

const emptyToNull = (value: unknown) => (value === "" || value === null || value === undefined ? null : String(value));

export function AddPatientDialog() {
  const [open, setOpen] = useState(false);
  const [noCnic, setNoCnic] = useState(false);
  const [conflictIds, setConflictIds] = useState<number[]>([]);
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
      setNoCnic(false);
      setConflictIds([]);
      createPatient.reset();
    }
  }

  const onSubmit = form.handleSubmit((values) =>
    createPatient.mutate(values, {
      onSuccess: () => {
        toast.success("Patient registered");
        handleOpenChange(false);
      },
      onError: (error) => {
        toast.error(error.message);
        if (error instanceof ApiError && error.code === "PATIENT_CONFLICT") {
          setConflictIds(error.patientIds ?? []);
        }
      },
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
          <div className="space-y-2">
            <div className="flex items-center gap-2">
              <Checkbox
                id="patient-no-cnic"
                checked={noCnic}
                onCheckedChange={(checked) => {
                  const next = checked === true;
                  setNoCnic(next);
                  form.setValue("cnic", null, { shouldValidate: true });
                  form.setValue("cnicReason", next ? WALK_IN_REASON : null, {
                    shouldValidate: true,
                  });
                }}
              />
              <Label htmlFor="patient-no-cnic">No CNIC available (walk-in)</Label>
            </div>
            {noCnic ? (
              <div className="space-y-2">
                <Label htmlFor="patient-cnic-reason">Reason</Label>
                <Input
                  id="patient-cnic-reason"
                  placeholder="e.g. Citizen of another country"
                  {...form.register("cnicReason", { setValueAs: emptyToNull })}
                />
                <FieldError message={form.formState.errors.cnicReason?.message} />
              </div>
            ) : (
              <div className="space-y-2">
                <Label htmlFor="patient-cnic">CNIC</Label>
                <Input
                  id="patient-cnic"
                  inputMode="numeric"
                  placeholder="12345-1234567-1"
                  {...form.register("cnic", { setValueAs: emptyToNull })}
                />
                <FieldError message={form.formState.errors.cnic?.message} />
              </div>
            )}
          </div>
          {conflictIds.length > 0 && (
            <div className="rounded-md border border-destructive/40 bg-destructive/5 p-3 text-sm">
              <p className="font-medium">Two records match these identifiers</p>
              <p className="mb-2 text-xs text-muted-foreground">
                Choose the correct record. Records are never merged automatically.
              </p>
              <div className="flex flex-wrap gap-2">
                {conflictIds.map((id) => (
                  <Button
                    key={id}
                    type="button"
                    variant="outline"
                    size="sm"
                    onClick={() => {
                      handleOpenChange(false);
                      navigate(`/patients/${id}`);
                    }}
                  >
                    Open patient #{id}
                  </Button>
                ))}
              </div>
            </div>
          )}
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
              <ControlledDatePicker id="patient-dob" control={form.control} name="dateOfBirth" maxDate="today" yearDropdown clearable />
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
            <Button type="submit" loading={createPatient.isPending}>
              {createPatient.isPending ? "Saving…" : "Register patient"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
