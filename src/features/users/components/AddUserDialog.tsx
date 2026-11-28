import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import { useDoctors } from "@/features/doctors/hooks/useDoctors";
import { useStaff } from "@/features/staff/hooks/useStaff";
import { Button } from "@/shared/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/shared/components/ui/dialog";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { useCreateUser } from "../hooks/useUsers";
import { createUserFormSchema, type CreateUserFormValues } from "../schemas/userSchema";
import { LinkedSelect } from "./LinkedSelect";
import { RoleSelect } from "./RoleSelect";

const defaults: CreateUserFormValues = {
  username: "",
  fullName: "",
  password: "",
  confirmPassword: "",
  roleCode: "reception",
  roleProfile: "reception",
  doctorId: null,
  staffId: null,
};

export function AddUserDialog() {
  const [open, setOpen] = useState(false);
  const createUser = useCreateUser();
  const doctors = useDoctors();
  const staff = useStaff();
  const form = useForm<CreateUserFormValues>({
    resolver: zodResolver(createUserFormSchema),
    defaultValues: defaults,
  });
  const { register, control, formState, setValue, watch } = form;
  const roleProfile = watch("roleProfile");

  function handleOpenChange(next: boolean) {
    setOpen(next);
    if (!next) {
      form.reset(defaults);
      createUser.reset();
    }
  }

  const onSubmit = form.handleSubmit((values) =>
    createUser.mutate(
      {
        username: values.username,
        fullName: values.fullName,
        password: values.password,
        roleCode: values.roleCode,
        doctorId: values.doctorId ?? null,
        staffId: values.staffId ?? null,
      },
      {
        onSuccess: () => {
          toast.success("User created");
          handleOpenChange(false);
        },
        onError: (error) => toast.error(error.message),
      }
    )
  );

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogTrigger asChild>
        <Button size="sm"><Plus /> Add user</Button>
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Add staff user</DialogTitle>
          <DialogDescription>Choose the role that matches this person's responsibilities.</DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="space-y-4">
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="new-user-username">Username</Label>
              <Input id="new-user-username" autoComplete="off" {...register("username")} />
              {formState.errors.username && <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.username.message}</p>}
            </div>
            <div className="space-y-2">
              <Label htmlFor="new-user-name">Full name</Label>
              <Input id="new-user-name" {...register("fullName")} />
              {formState.errors.fullName && <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.fullName.message}</p>}
            </div>
          </div>
          <div className="space-y-2">
            <Label>Role</Label>
            <Controller
              control={control}
              name="roleCode"
              render={({ field }) => (
                <RoleSelect
                  value={field.value}
                  onChange={(role) => {
                    field.onChange(role.code);
                    setValue("roleProfile", role.profile);
                    if (role.profile !== "doctor") setValue("doctorId", null);
                  }}
                />
              )}
            />
          </div>
          {roleProfile === "doctor" && (
            <LinkedSelect
              label="Doctor account"
              placeholder="Choose doctor"
              value={watch("doctorId")}
              items={(doctors.data ?? []).filter((doctor) => doctor.active).map((doctor) => ({ id: doctor.id, label: doctor.name }))}
              onChange={(value) => setValue("doctorId", value, { shouldValidate: true })}
              error={formState.errors.doctorId?.message}
            />
          )}
          <LinkedSelect
            label="Linked staff (optional)"
            placeholder="No staff link"
            value={watch("staffId")}
            items={(staff.data ?? []).filter((member) => member.active).map((member) => ({ id: member.id, label: `${member.name} · ${member.role}` }))}
            onChange={(value) => setValue("staffId", value)}
            allowNone
          />
          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label htmlFor="new-user-password">Password (min. 8)</Label>
              <Input id="new-user-password" type="password" autoComplete="new-password" {...register("password")} />
              {formState.errors.password && <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.password.message}</p>}
            </div>
            <div className="space-y-2">
              <Label htmlFor="new-user-confirm">Confirm password</Label>
              <Input id="new-user-confirm" type="password" autoComplete="new-password" {...register("confirmPassword")} />
              {formState.errors.confirmPassword && <p role="alert" className="mt-1.5 text-sm text-destructive">{formState.errors.confirmPassword.message}</p>}
            </div>
          </div>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => handleOpenChange(false)}>Cancel</Button>
            <Button type="submit" loading={createUser.isPending}>{createUser.isPending ? "Creating…" : "Create user"}</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
